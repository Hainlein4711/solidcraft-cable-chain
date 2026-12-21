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

    let mut out = vec![
        // Base flange on Z = 0..flange_t
        block_step(
            0,
            true,
            "Drag Chain End Mount",
            &Block::new(
                [origin_x, 0.0, 0.0],
                [origin_x + flange_w, flange_l + link_l, flange_t],
            ),
            "new",
        ),
        // Chain receiver walls at +Y
        block_step(
            0,
            false,
            "",
            &Block::centred(
                cx,
                flange_l + link_l / 2.0,
                outer_w,
                link_l,
                flange_t - 0.5,
                flange_t + outer_h,
            ),
            "join",
        ),
        block_step(
            0,
            false,
            "",
            &Block::centred(
                cx,
                flange_l + link_l / 2.0,
                r.inner_width,
                link_l + OVERRUN,
                flange_t + w,
                flange_t + outer_h + OVERRUN,
            ),
            "cut",
        ),
        // Pivot bore
        cylinder_step(
            0,
            false,
            "",
            [cx - outer_w / 2.0 - OVERRUN, flange_l + link_l - 6.0, flange_t + outer_h / 2.0],
            3.4,
            outer_w + 2.0 * OVERRUN,
            Some([1.0, 0.0, 0.0]),
            "cut",
        ),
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
