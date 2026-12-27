#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod cable_comb;
mod chain_end_mount;
mod chain_link;
mod chain_snap_bar;
#[allow(dead_code)]
mod common;
mod host;
#[cfg(test)]
mod probe;
mod gantry_strain_relief;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::host::commands;
    use crate::{
        cable_comb, chain_end_mount, chain_link, chain_snap_bar, gantry_strain_relief,
    };

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        common::object(&params).map_err(from_plan)?;
        let result = match entry {
            "chain-link" => run_link(&params),
            "chain-end-mount" => run_end(&params),
            "chain-snap-bar" => run_snap_bar(&params),
            "cable-comb" => run_comb(&params),
            "gantry-strain-relief" => run_relief(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if result.is_ok() {
            let _ = commands::run("view.fit", "{}");
        }
        result
    }

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_link(params: &Value) -> Result<String, PluginError> {
        let r = chain_link::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&chain_link::steps(&r, x), vec!["Drag Chain Link".into()])?;
        Ok(chain_link::reply(&r, first(&names)).to_string())
    }

    fn run_end(params: &Value) -> Result<String, PluginError> {
        let r = chain_end_mount::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&chain_end_mount::steps(&r, x), vec!["Drag Chain End Mount".into()])?;
        Ok(chain_end_mount::reply(&r, first(&names)).to_string())
    }

    fn run_snap_bar(params: &Value) -> Result<String, PluginError> {
        let r = chain_snap_bar::request(params).map_err(from_plan)?;
        let x = origin()?;
        let expected: Vec<String> = (1..=r.count).map(|i| format!("Snap Crossbar {i}")).collect();
        let names = run_steps(&chain_snap_bar::steps(&r, x), expected)?;
        Ok(chain_snap_bar::reply(&r, &names).to_string())
    }

    fn run_comb(params: &Value) -> Result<String, PluginError> {
        let r = cable_comb::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&cable_comb::steps(&r, x), vec!["Cable Comb".into()])?;
        Ok(cable_comb::reply(&r, first(&names)).to_string())
    }

    fn run_relief(params: &Value) -> Result<String, PluginError> {
        let r = gantry_strain_relief::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &gantry_strain_relief::steps(&r, x),
            vec!["Gantry Strain Relief".into()],
        )?;
        Ok(gantry_strain_relief::reply(&r, first(&names)).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::{
        cable_comb, chain_end_mount, chain_link, chain_snap_bar, gantry_strain_relief,
    };

    #[test]
    fn all_cable_chain_entries_plan_valid_steps() {
        let l = chain_link::request(&json!({})).unwrap();
        assert_eq!(chain_link::steps(&l, 0.0).len(), 17);

        let e = chain_end_mount::request(&json!({})).unwrap();
        assert_eq!(chain_end_mount::steps(&e, 0.0).len(), 10);

        let b = chain_snap_bar::request(&json!({})).unwrap();
        assert_eq!(chain_snap_bar::steps(&b, 0.0).len(), 8);

        let c = cable_comb::request(&json!({})).unwrap();
        assert!(cable_comb::steps(&c, 0.0).len() >= 10);

        let g = gantry_strain_relief::request(&json!({})).unwrap();
        assert_eq!(gantry_strain_relief::steps(&g, 0.0).len(), 6);
    }

    #[test]
    fn rejects_invalid_chain_link_wall() {
        assert!(
            chain_link::request(&json!({
                "inner_width": 8.0,
                "wall_thickness": 3.0
            }))
            .is_err()
        );
    }
}
