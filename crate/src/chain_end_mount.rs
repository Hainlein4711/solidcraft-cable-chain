use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, boolean, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct ChainEndRequest {
    pub inner_width: f64,
    pub inner_height: f64,
    pub wall_thickness: f64,
    pub mount_type: String,
    pub zip_tie_slots: bool,
}

pub fn request(params: &Value) -> Result<ChainEndRequest, PlanError> {
    Ok(ChainEndRequest {
        inner_width: number(params, "inner_width", 15.0, (8.0, 40.0))?,
        inner_height: number(params, "inner_height", 15.0, (8.0, 30.0))?,
        wall_thickness: number(params, "wall_thickness", 2.0, (1.6, 3.0))?,
        mount_type: choice(
            params,
            "mount_type",
            "2020-flange",
            &["2020-flange", "4040-flange", "flat-m4"],
        )?,
        zip_tie_slots: boolean(params, "zip_tie_slots", true)?,
    })
}

pub fn steps(r: &ChainEndRequest, origin_x: f64) -> Vec<Step> {
    let w = r.wall_thickness;
    let outer_w = r.inner_width + 2.0 * w;
    let outer_h = r.inner_height + 2.0 * w;
    let flange_w = match r.mount_type.as_str() {
        "4040-flange" => outer_w.max(40.0),
        _ => outer_w.max(28.0),
    };
    let flange_l = 22.0;
    let link_l = 22.0;
    let flange_t = 4.5;
    let cx = origin_x + flange_w / 2.0;

    // The tongue is the inner end of a link: the outer walls of the first link straddle it, so the
    // flange must not stand out beside it.
    let reach = 5.0;
    let (x0, x1) = (cx - outer_w / 2.0, cx + outer_w / 2.0);
    let total_l = flange_l + link_l;
    let (pivot_y, pivot_z) = (total_l - reach, flange_t + outer_h / 2.0);
    let top = flange_t + outer_h;
    let x_axis = Some([1.0, 0.0, 0.0]);

    let mut out = vec![
        // Base flange on Z = 0..flange_t
        block_step(
            0,
            true,
            "Drag Chain End Mount",
            &Block::new([origin_x, 0.0, 0.0], [origin_x + flange_w, flange_l, flange_t]),
            "new",
        ),
        // Tongue at +Y with a rounded upper corner to let the link turn
        block_step(0, false, "", &Block::new([x0, flange_l - OVERRUN, 0.0], [x1, total_l, top]), "join"),
        block_step(
            0,
            false,
            "",
            &Block::new([x0 - OVERRUN, pivot_y, pivot_z], [x1 + OVERRUN, total_l + OVERRUN, top + OVERRUN]),
            "cut",
        ),
        cylinder_step(0, false, "", [x0, pivot_y, pivot_z], 2.0 * reach, outer_w, x_axis, "join"),
        // Cable channel and pivot hole
        block_step(
            0,
            false,
            "",
            &Block::new([x0 + w, flange_l - 2.0 * OVERRUN, flange_t + w], [x1 - w, total_l + OVERRUN, top + OVERRUN]),
            "cut",
        ),
        cylinder_step(0, false, "", [x0 - OVERRUN, pivot_y, pivot_z], 3.4, outer_w + 2.0 * OVERRUN, x_axis, "cut"),
    ];

    // Flange mounting holes
    let (hole_d, hole_span) = match r.mount_type.as_str() {
        "4040-flange" => (8.4, 22.0),
        "2020-flange" => (5.4, 16.0),
        _ => (4.4, 16.0),
    };
    for dx in [-hole_span / 2.0, hole_span / 2.0] {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx + dx, flange_l * 0.45, -OVERRUN],
            hole_d,
            flange_t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    if r.zip_tie_slots {
        for dx in [-r.inner_width * 0.3, r.inner_width * 0.3] {
            out.push(block_step(
                0,
                false,
                "",
                &Block::centred(cx + dx, flange_l * 0.85, 4.0, 2.2, -OVERRUN, flange_t + OVERRUN),
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &ChainEndRequest, body: &str) -> Value {
    json!({
        "body": body,
        "mount_type": r.mount_type,
        "channel_mm": [round(r.inner_width), round(r.inner_height)]
    })
}

#[cfg(test)]
mod function_tests {
    use super::*;
    use crate::chain_link;
    use crate::probe::Model;

    /// The first link of the chain hangs on the mount and turns up freely.
    #[test]
    fn a_link_fits_the_mount() {
        for size in [json!({}), json!({"inner_width": 8.0, "inner_height": 8.0, "wall_thickness": 1.6}), json!({"inner_width": 30.0, "inner_height": 23.0, "wall_thickness": 3.0})] {
            for mount in ["2020-flange", "4040-flange", "flat-m4"] {
                for pitch in [14.0, 20.0, 28.0] {
                    let mut p = size.clone();
                    p["pitch"] = json!(pitch);
                    p["mount_type"] = json!(mount);
                    let link = chain_link::request(&p).unwrap();
                    let g = chain_link::geometry(&link);
                    let l = Model::new(&chain_link::steps(&link, 0.0), 0);
                    let r = request(&p).unwrap();
                    let m = Model::new(&steps(&r, 0.0), 0);
                    let outer_w = r.inner_width + 2.0 * r.wall_thickness;
                    let cx = match mount { "4040-flange" => outer_w.max(40.0), _ => outer_w.max(28.0) } / 2.0;
                    let pivot = [39.0, 4.5 + g.pivot_z];
                    assert!(!m.solid([cx - outer_w / 2.0 + 0.6, pivot[0], pivot[1]]), "{p}: no pivot hole");
                    // The pin end of the link points to the mount: turned half round about Z.
                    let bend = chain_link::max_bend_deg(&link).min(45.0);
                    for angle in [0.0, bend / 2.0, bend] {
                        let (s, c) = f64::to_radians(angle).sin_cos();
                        for i in 0..50 {
                            for j in 0..80 {
                                for k in 0..40 {
                                    let q = [
                                        g.total_width * (f64::from(i) + 0.5) / 50.0,
                                        g.total_length * (f64::from(j) + 0.5) / 80.0,
                                        2.0 * g.pivot_z * (f64::from(k) + 0.5) / 40.0,
                                    ];
                                    if l.solid(q) {
                                        let (y, z) = (g.pin_y - q[1], q[2] - g.pivot_z);
                                        let w = [cx + g.total_width / 2.0 - q[0], pivot[0] + y * c - z * s, pivot[1] + y * s + z * c];
                                        assert!(!m.solid(w), "{p}: link meets the mount at {w:?}, bent {angle}");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
