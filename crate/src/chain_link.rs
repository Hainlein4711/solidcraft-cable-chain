use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, field, number, round,
};

#[derive(Debug, Clone)]
pub struct ChainLinkRequest {
    pub inner_width: f64,
    pub inner_height: f64,
    pub pitch: f64,
    pub wall_thickness: f64,
    pub clearance: f64,
    pub style: String,
}

pub fn request(params: &Value) -> Result<ChainLinkRequest, PlanError> {
    let inner_width = number(params, "inner_width", 15.0, (8.0, 40.0))?;
    let inner_height = number(params, "inner_height", 15.0, (8.0, 30.0))?;
    let pitch = number(params, "pitch", 20.0, (14.0, 28.0))?;
    let wall_thickness = number(params, "wall_thickness", 2.0, (1.6, 3.0))?;
    let clearance = number(params, "clearance", 0.25, (0.15, 0.4))?;
    let style = choice(params, "style", "open-top", &["open-top", "closed"])?;

    if pitch < inner_height * 0.6 {
        return Err(field(
            "pitch",
            "pitch must be at least 60% of inner_height for pivot articulation",
        ));
    }
    if wall_thickness > inner_width * 0.35 {
        return Err(field(
            "wall_thickness",
            "wall_thickness exceeds 35% of inner_width",
        ));
    }

    Ok(ChainLinkRequest {
        inner_width,
        inner_height,
        pitch,
        wall_thickness,
        clearance,
        style,
    })
}

/// Sizes shared by the link, its neighbours and the tests.
///
/// The cable channel lies between two inner walls. Beyond the web they step out by wall and
/// clearance, so that the outer walls of one link straddle the inner walls of the next one. Pins on
/// the outer walls turn in holes of the inner walls and end inside them, clear of the cables.
#[derive(Debug, Clone, Copy)]
pub struct Geometry {
    pub total_width: f64,
    pub total_length: f64,
    /// How far each wall reaches beyond its pivot; also the radius of its upper corner.
    pub reach: f64,
    pub hole_y: f64,
    pub pin_y: f64,
    pub pivot_z: f64,
    /// Where the outer walls start and the web, the inner walls and the floor end.
    pub web: [f64; 2],
}

const GAP: f64 = 0.5;
const PIN_DIAMETER: f64 = 3.1;
const PIN_ENGAGEMENT: f64 = 1.0;

pub fn geometry(r: &ChainLinkRequest) -> Geometry {
    let w = r.wall_thickness;
    let pivot_z = r.inner_height / 2.0 + w;
    // Between two pivots there is room for the ends of both neighbours, two gaps and the web.
    let reach = ((r.pitch - w.max(2.4) - 2.0 * GAP) / 2.0).min(pivot_z);
    Geometry {
        total_width: r.inner_width + 4.0 * w + 2.0 * r.clearance,
        total_length: r.pitch + 2.0 * reach,
        reach,
        hole_y: reach,
        pin_y: reach + r.pitch,
        pivot_z,
        web: [2.0 * reach + GAP, r.pitch - GAP],
    }
}

/// How far a link can turn towards the open side before it meets its neighbour, in whole degrees.
pub fn max_bend_deg(r: &ChainLinkRequest) -> f64 {
    let g = geometry(r);
    ((g.reach + GAP) / g.pivot_z).min(1.0).asin().to_degrees().floor()
}

pub fn steps(r: &ChainLinkRequest, origin_x: f64) -> Vec<Step> {
    let w = r.wall_thickness;
    let g = geometry(r);
    let outer_h = 2.0 * g.pivot_z;
    let x_axis = Some([1.0, 0.0, 0.0]);
    // Outer faces of the inner walls, and the cable channel between them.
    let (x0, x1) = (origin_x + w + r.clearance, origin_x + g.total_width - w - r.clearance);
    let (c0, c1) = (x0 + w, x1 - w);
    let block = |op: &str, min: [f64; 3], max: [f64; 3]| block_step(0, false, "", &Block::new(min, max), op);
    let rod = |op: &str, x: [f64; 2], y: f64, d: f64| {
        cylinder_step(0, false, "", [x[0], y, g.pivot_z], d, x[1] - x[0], x_axis, op)
    };

    let mut out = vec![
        // Inner walls and floor, flat on Z = 0. The upper corner in front of the hole is rounded so
        // that the link can turn inside its neighbour.
        block_step(
            0,
            true,
            "Drag Chain Link",
            &Block::new([x0, 0.0, 0.0], [x1, g.web[1], outer_h]),
            "new",
        ),
        block("cut", [x0 - OVERRUN, -OVERRUN, g.pivot_z], [x1 + OVERRUN, g.hole_y, outer_h + OVERRUN]),
        rod("join", [x0, x1], g.hole_y, 2.0 * g.reach),
        // The web that carries the outer walls.
        block(
            "join",
            [origin_x, g.web[0], 0.0],
            [origin_x + g.total_width, g.web[1], outer_h],
        ),
        // Cable channel; a closed link keeps its bridge behind the pivot.
        block("cut", [c0, -OVERRUN, w], [c1, g.hole_y, outer_h + OVERRUN]),
        block(
            "cut",
            [c0, g.hole_y - OVERRUN, w],
            [c1, g.web[1] + OVERRUN, if r.style == "open-top" { outer_h + OVERRUN } else { outer_h - w }],
        ),
        rod("cut", [x0 - OVERRUN, x1 + OVERRUN], g.hole_y, 3.2 + r.clearance),
    ];

    // Outer walls with the pins, stepped down at the tip to lead them into the holes.
    for (wall, inward) in [([origin_x, origin_x + w], 1.0), ([origin_x + g.total_width - w, origin_x + g.total_width], -1.0)] {
        out.push(block("join", [wall[0], g.web[0], 0.0], [wall[1], g.pin_y, outer_h]));
        out.push(block("join", [wall[0], g.pin_y - OVERRUN, 0.0], [wall[1], g.total_length, g.pivot_z]));
        out.push(rod("join", wall, g.pin_y, 2.0 * g.reach));
        let face = if inward > 0.0 { wall[1] } else { wall[0] };
        for (length, d) in [(r.clearance + PIN_ENGAGEMENT / 2.0, PIN_DIAMETER), (r.clearance + PIN_ENGAGEMENT, PIN_DIAMETER - 0.8)] {
            let (a, b) = (face - inward * OVERRUN, face + inward * length);
            out.push(rod("join", [a.min(b), a.max(b)], g.pin_y, d));
        }
    }

    out
}

pub fn reply(r: &ChainLinkRequest, body: &str) -> Value {
    json!({
        "body": body,
        "channel_mm": [round(r.inner_width), round(r.inner_height)],
        "pitch_mm": round(r.pitch),
        "outer_width_mm": round(geometry(r).total_width),
        "max_bend_deg": max_bend_deg(r),
        "style": r.style
    })
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::probe::{Model, Y};

    fn cases() -> Vec<Value> {
        let mut out = Vec::new();
        for style in ["open-top", "closed"] {
            out.push(json!({"style": style}));
            out.push(json!({"style": style, "inner_width": 40.0, "inner_height": 30.0, "pitch": 28.0, "wall_thickness": 3.0}));
            out.push(json!({"style": style, "inner_width": 10.0, "inner_height": 8.0, "pitch": 28.0}));
            out.push(json!({"style": style, "inner_height": 23.0, "pitch": 14.0, "wall_thickness": 3.0, "clearance": 0.4}));
        }
        out
    }

    /// Nothing crosses the space the cables run in.
    #[test]
    fn cable_channel_is_clear() {
        for p in cases() {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let (x0, x1) = channel(&m, &r);
            for i in 1..20 {
                let x = x0 + (x1 - x0) * f64::from(i) / 20.0;
                for j in 1..20 {
                    let z = r.wall_thickness + r.inner_height * f64::from(j) / 20.0;
                    assert!(m.clear([x, -1.0, z], Y, 90.0), "{p}: material at x {x}, z {z}");
                }
            }
        }
    }

    /// Inner faces of the walls, halfway up the middle of the link.
    fn channel(m: &Model, r: &ChainLinkRequest) -> (f64, f64) {
        let gaps = m.gaps([-1.0, r.pitch - 2.0, r.wall_thickness + 1.0], crate::probe::X, 90.0);
        assert_eq!(gaps.len(), 1);
        assert!((gaps[0].1 - gaps[0].0 - r.inner_width).abs() < 0.06);
        (gaps[0].0 - 1.0, gaps[0].1 - 1.0)
    }

    /// The hole for the neighbour's pin is a real hole: material before and behind it.
    #[test]
    fn walls_have_a_pivot_hole() {
        for p in cases() {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let (x0, x1) = channel(&m, &r);
            for x in [x0 - r.wall_thickness / 2.0, x1 + r.wall_thickness / 2.0] {
                let holes = m.gaps([x, -1.0, r.inner_height / 2.0 + r.wall_thickness], Y, 60.0);
                let want = 3.2 + r.clearance;
                assert!(holes.iter().any(|(a, b)| (b - a - want).abs() < 0.06), "{p}: {holes:?}");
            }
        }
    }

    fn turned(p: [f64; 3], about: [f64; 2], deg: f64) -> [f64; 3] {
        let (s, c) = deg.to_radians().sin_cos();
        let (y, z) = (p[1] - about[0], p[2] - about[1]);
        [p[0], about[0] + y * c - z * s, about[1] + y * s + z * c]
    }

    /// Two links joined at the pivot never share space, straight or bent as far as the reply says.
    #[test]
    fn neighbouring_links_fit_and_turn() {
        for p in cases() {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let g = geometry(&r);
            let bend = max_bend_deg(&r);
            assert!(bend >= 20.0, "{p}: bends only {bend} degrees");
            for angle in [0.0, bend / 2.0, bend] {
                let about = [g.pin_y, g.pivot_z];
                for i in 0..60 {
                    for j in 0..90 {
                        for k in 0..40 {
                            let q = [
                                g.total_width * (f64::from(i) + 0.5) / 60.0,
                                g.total_length * 2.0 * (f64::from(j) + 0.5) / 90.0,
                                3.0 * g.pivot_z * (f64::from(k) + 0.5) / 40.0 - g.pivot_z / 2.0,
                            ];
                            if m.solid(q) {
                                let mut n = turned(q, about, -angle);
                                n[1] -= r.pitch;
                                assert!(!m.solid(n), "{p}: links collide at {q:?}, bent {angle}");
                            }
                        }
                    }
                }
            }
        }
    }

    /// The pins reach into the neighbour's walls but not into the cable channel.
    #[test]
    fn pins_engage_the_neighbour() {
        for p in cases() {
            let r = request(&p).unwrap();
            let m = Model::new(&steps(&r, 0.0), 0);
            let g = geometry(&r);
            let inner = r.wall_thickness + r.clearance;
            for x in [inner + 0.9, g.total_width - inner - 0.9] {
                assert!(m.solid([x, g.pin_y, g.pivot_z]), "{p}: no pin at {x}");
                assert!(!m.solid([x, g.hole_y, g.pivot_z]) && m.solid([x, g.hole_y + 2.3, g.pivot_z]), "{p}: no hole at {x}");
            }
        }
    }
}
