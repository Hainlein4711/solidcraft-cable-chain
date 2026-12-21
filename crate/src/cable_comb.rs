use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, integer, number, round,
};

#[derive(Debug, Clone)]
pub struct CableCombRequest {
    pub cable_count: u32,
    pub cable_diameter: f64,
    pub mount_type: String,
    pub thickness: f64,
}

pub fn request(params: &Value) -> Result<CableCombRequest, PlanError> {
    Ok(CableCombRequest {
        cable_count: integer(params, "cable_count", 6, (2, 10))?,
        cable_diameter: number(params, "cable_diameter", 4.5, (2.5, 10.0))?,
        mount_type: choice(
            params,
            "mount_type",
            "screw-flange",
            &["screw-flange", "2020-slot", "adhesive"],
        )?,
        thickness: number(params, "thickness", 10.0, (6.0, 16.0))?,
    })
}

pub fn steps(r: &CableCombRequest, origin_x: f64) -> Vec<Step> {
    let tooth_w = 2.6;
    let pitch = r.cable_diameter + tooth_w;
    let body_w = f64::from(r.cable_count) * pitch + tooth_w;
    let ear_w = if r.mount_type == "screw-flange" {
        11.0
    } else {
        0.0
    };
    let total_w = body_w + 2.0 * ear_w;
    let base_h = 4.0;
    let tooth_h = r.cable_diameter + 3.0;
    let total_h = base_h + tooth_h;
    let cx = origin_x + total_w / 2.0;

    let mut out = Vec::new();
    out.push(block_step(
        0,
        true,
        "Cable Comb",
        &Block::new(
            [origin_x + ear_w, 0.0, 0.0],
            [origin_x + ear_w + body_w, r.thickness, total_h],
        ),
        "new",
    ));

    // Cut individual cable slots from top (+Z)
    for i in 0..r.cable_count {
        let sx = origin_x + ear_w + tooth_w + f64::from(i) * pitch + r.cable_diameter / 2.0;
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(
                sx,
                r.thickness / 2.0,
                r.cable_diameter,
                r.thickness + 2.0 * OVERRUN,
                base_h,
                total_h + OVERRUN,
            ),
            "cut",
        ));
    }

    if r.mount_type == "screw-flange" {
        for ex in [origin_x, origin_x + ear_w + body_w] {
            out.push(block_step(
                0,
                false,
                "",
                &Block::new([ex, 0.0, 0.0], [ex + ear_w + 0.5, r.thickness, base_h]),
                "join",
            ));
            out.push(cylinder_step(
                0,
                false,
                "",
                [ex + ear_w / 2.0, r.thickness / 2.0, -OVERRUN],
                4.3,
                base_h + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    } else if r.mount_type == "2020-slot" {
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, r.thickness / 2.0, 5.7, r.thickness, -3.0, 0.5),
            "join",
        ));
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, r.thickness / 2.0, -3.5],
            5.3,
            base_h + 4.0,
            None,
            "cut",
        ));
    }

    out
}

pub fn reply(r: &CableCombRequest, body: &str) -> Value {
    json!({
        "body": body,
        "cable_count": r.cable_count,
        "cable_diameter_mm": round(r.cable_diameter),
        "mount_type": r.mount_type
    })
}
