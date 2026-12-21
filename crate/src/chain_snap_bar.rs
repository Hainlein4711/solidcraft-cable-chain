use serde_json::{Value, json};

use crate::common::{Block, PlanError, Step, block_step, integer, number, round};

#[derive(Debug, Clone)]
pub struct SnapBarRequest {
    pub inner_width: f64,
    pub wall_thickness: f64,
    pub clearance: f64,
    pub bar_width: f64,
    pub count: u32,
}

pub fn request(params: &Value) -> Result<SnapBarRequest, PlanError> {
    Ok(SnapBarRequest {
        inner_width: number(params, "inner_width", 15.0, (8.0, 40.0))?,
        wall_thickness: number(params, "wall_thickness", 2.0, (1.6, 3.0))?,
        clearance: number(params, "clearance", 0.2, (0.1, 0.4))?,
        bar_width: number(params, "bar_width", 8.0, (5.0, 12.0))?,
        count: integer(params, "count", 4, (1, 6))?,
    })
}

pub fn steps(r: &SnapBarRequest, origin_x: f64) -> Vec<Step> {
    let total_len = r.inner_width + 2.0 * r.wall_thickness;
    let bar_h = 2.0;
    let pitch_y = r.bar_width + 4.0;
    let mut out = Vec::new();

    for i in 0..r.count {
        let y0 = f64::from(i) * pitch_y;
        let name = format!("Snap Crossbar {}", i + 1);
        out.push(block_step(
            i as usize,
            true,
            &name,
            &Block::new(
                [origin_x, y0, 0.0],
                [origin_x + total_len, y0 + r.bar_width, bar_h],
            ),
            "new",
        ));
        // Inner snap nubs
        let inner_span = r.inner_width - 2.0 * r.clearance;
        out.push(block_step(
            i as usize,
            false,
            "",
            &Block::centred(
                origin_x + total_len / 2.0,
                y0 + r.bar_width / 2.0,
                inner_span,
                r.bar_width * 0.7,
                bar_h - 0.5,
                bar_h + 1.8,
            ),
            "join",
        ));
    }

    out
}

pub fn reply(r: &SnapBarRequest, bodies: &[String]) -> Value {
    json!({
        "bodies": bodies,
        "count": r.count,
        "total_width_mm": round(r.inner_width + 2.0 * r.wall_thickness)
    })
}
