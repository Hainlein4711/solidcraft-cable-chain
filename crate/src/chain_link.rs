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

pub fn steps(r: &ChainLinkRequest, origin_x: f64) -> Vec<Step> {
    let w = r.wall_thickness;
    let outer_w = r.inner_width + 2.0 * w;
    let outer_h = r.inner_height + 2.0 * w;
    let total_len = r.pitch + outer_h * 0.85;
    let cx = origin_x + outer_w / 2.0;

    let mut out = Vec::new();
    // Main link body lying flat on Z = 0..outer_h
    out.push(block_step(
        0,
        true,
        "Drag Chain Link",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + outer_w, total_len, outer_h]),
        "new",
    ));

    // Inner cable channel
    let top_z = if r.style == "open-top" {
        outer_h + OVERRUN
    } else {
        outer_h - w
    };
    out.push(block_step(
        0,
        false,
        "",
        &Block::new(
            [origin_x + w, -OVERRUN, w],
            [origin_x + outer_w - w, total_len + OVERRUN, top_z],
        ),
        "cut",
    ));

    // Stepped female/male overlap pockets at ends
    let step_len = outer_h * 0.42;
    for side_x in [origin_x - OVERRUN, origin_x + outer_w - w - r.clearance] {
        out.push(block_step(
            0,
            false,
            "",
            &Block::new(
                [side_x, -OVERRUN, -OVERRUN],
                [
                    side_x + w + r.clearance + OVERRUN,
                    step_len,
                    outer_h + OVERRUN,
                ],
            ),
            "cut",
        ));
    }

    // Pivot bore at Y = step_len * 0.55 and pivot pins at Y = total_len - step_len * 0.55
    let pivot_y_a = step_len * 0.55;
    let pivot_y_b = total_len - step_len * 0.55;
    let pivot_z = outer_h / 2.0;

    out.push(cylinder_step(
        0,
        false,
        "",
        [origin_x - OVERRUN, pivot_y_a, pivot_z],
        3.2 + r.clearance,
        outer_w + 2.0 * OVERRUN,
        Some([1.0, 0.0, 0.0]),
        "cut",
    ));
    out.push(cylinder_step(
        0,
        false,
        "",
        [origin_x - w * 0.85, pivot_y_b, pivot_z],
        3.1,
        outer_w + 1.7 * w,
        Some([1.0, 0.0, 0.0]),
        "join",
    ));
    let _ = cx;

    out
}

pub fn reply(r: &ChainLinkRequest, body: &str) -> Value {
    json!({
        "body": body,
        "channel_mm": [round(r.inner_width), round(r.inner_height)],
        "pitch_mm": round(r.pitch),
        "style": r.style
    })
}
