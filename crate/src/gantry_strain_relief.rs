use serde_json::{Value, json};

use crate::common::{
    Block, OVERRUN, PlanError, Step, block_step, choice, cylinder_step, number, round,
};

#[derive(Debug, Clone)]
pub struct StrainReliefRequest {
    pub profile: String,
    pub bundle_diameter: f64,
    pub arm_length: f64,
}

pub fn request(params: &Value) -> Result<StrainReliefRequest, PlanError> {
    Ok(StrainReliefRequest {
        profile: choice(params, "profile", "2020", &["2020", "4040", "flat-m4"])?,
        bundle_diameter: number(params, "bundle_diameter", 14.0, (6.0, 25.0))?,
        arm_length: number(params, "arm_length", 35.0, (20.0, 60.0))?,
    })
}

pub fn steps(r: &StrainReliefRequest, origin_x: f64) -> Vec<Step> {
    let base_w = if r.profile == "4040" { 40.0 } else { 24.0 };
    let base_d = 22.0;
    let base_t = 5.0;
    let cx = origin_x + base_w / 2.0;
    let arm_w = (r.bundle_diameter + 6.0).max(16.0);
    let arm_h = 8.0;

    let mut out = Vec::new();
    // Base mounting plate
    out.push(block_step(
        0,
        true,
        "Gantry Strain Relief",
        &Block::new([origin_x, 0.0, 0.0], [origin_x + base_w, base_d, base_t]),
        "new",
    ));

    // Base bolt holes
    if r.profile == "2020" {
        out.push(cylinder_step(
            0,
            false,
            "",
            [cx, base_d / 2.0, -OVERRUN],
            5.4,
            base_t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    } else if r.profile == "4040" {
        for dx in [-10.0, 10.0] {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx + dx, base_d / 2.0, -OVERRUN],
                8.4,
                base_t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    } else {
        for dx in [-7.0, 7.0] {
            out.push(cylinder_step(
                0,
                false,
                "",
                [cx + dx, base_d / 2.0, -OVERRUN],
                4.4,
                base_t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    // Cantilever arm along +Y
    out.push(block_step(
        0,
        false,
        "",
        &Block::centred(
            cx,
            base_d + r.arm_length / 2.0 - 2.0,
            arm_w,
            r.arm_length + 2.0,
            0.0,
            arm_h,
        ),
        "join",
    ));

    // Curved saddle cradle along Y on top of arm
    out.push(cylinder_step(
        0,
        false,
        "",
        [cx, base_d - 2.0, arm_h + r.bundle_diameter * 0.25],
        r.bundle_diameter,
        r.arm_length + 2.0,
        Some([0.0, 1.0, 0.0]),
        "cut",
    ));

    // Zip-tie pass-through slots under the saddle
    for dy in [base_d + r.arm_length * 0.3, base_d + r.arm_length * 0.7] {
        out.push(block_step(
            0,
            false,
            "",
            &Block::centred(cx, dy, arm_w + 2.0 * OVERRUN, 4.5, 2.0, 4.5),
            "cut",
        ));
    }

    out
}

pub fn reply(r: &StrainReliefRequest, body: &str) -> Value {
    json!({
        "body": body,
        "profile": r.profile,
        "bundle_diameter_mm": round(r.bundle_diameter),
        "arm_length_mm": round(r.arm_length)
    })
}
