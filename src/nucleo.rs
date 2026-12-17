//! Waste Guide core: material x condition decision tree -> destination,
//! preparation steps, alerts and diverted-from-landfill share.

pub const MATERIALS: [&str; 10] = [
    "plastic", "paper", "glass", "metal", "organic",
    "electronics", "battery", "chemical", "textile", "wood",
];
pub const CONDITIONS: [&str; 3] = ["clean", "dirty", "broken"];

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub material: String,
    pub condition: String,
    pub kg: f64,
}

#[derive(Clone, Debug)]
pub struct Decision {
    pub name: String,
    pub material: String,
    pub condition: String,
    pub kg: f64,
    pub destination: &'static str,
    pub prep: Vec<&'static str>,
    pub alerts: Vec<&'static str>,
    pub diverted: bool,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub decisions: Vec<Decision>,
    pub count: usize,
    pub total_kg: f64,
    pub diverted_kg: f64,
    pub diversion_pct: f64,
}

/// The decision tree itself: (destination, prep codes, alert codes).
pub fn decide(material: &str, condition: &str) -> Result<(&'static str, Vec<&'static str>, Vec<&'static str>), String> {
    if !MATERIALS.contains(&material) {
        return Err(format!("unknown material: {}", material));
    }
    if !CONDITIONS.contains(&condition) {
        return Err(format!("unknown condition: {}", condition));
    }
    let broken = condition == "broken";
    let dirty = condition == "dirty";
    let out = match material {
        "battery" => ("hazardous", vec!["tape_terminals", "separate"], vec!["never_trash", "fire"]),
        "electronics" => ("hazardous", vec!["separate", "no_mix"], vec!["never_trash"]),
        "chemical" => ("hazardous", vec!["keep_label", "separate"], vec!["never_trash", "leak"]),
        "organic" => ("compost", vec!["bag", "no_mix"], vec!["none"]),
        "plastic" | "metal" => {
            if dirty {
                ("recycling", vec!["rinse", "flatten"], vec!["none"])
            } else {
                ("recycling", vec!["flatten"], vec!["none"])
            }
        }
        "paper" => {
            if dirty {
                ("landfill", vec!["bag"], vec!["food_contamination"])
            } else {
                ("recycling", vec!["flatten", "no_mix"], vec!["none"])
            }
        }
        "glass" => {
            if broken {
                ("recycling", vec!["wrap", "separate"], vec!["sharp"])
            } else if dirty {
                ("recycling", vec!["rinse"], vec!["none"])
            } else {
                ("recycling", vec!["no_mix"], vec!["none"])
            }
        }
        "textile" => {
            if condition == "clean" {
                ("donation", vec!["wash_dry"], vec!["none"])
            } else {
                ("textile", vec!["bag", "no_mix"], vec!["none"])
            }
        }
        "wood" => {
            if condition == "clean" {
                ("reuse", vec!["no_mix"], vec!["none"])
            } else {
                ("rubble", vec!["schedule", "separate"], vec!["sharp"])
            }
        }
        _ => unreachable!(),
    };
    let _ = broken;
    Ok(out)
}

pub fn guide(items: &[Item]) -> Result<Summary, String> {
    if items.is_empty() {
        return Err("no items".into());
    }
    let mut decisions = Vec::new();
    let (mut total, mut diverted) = (0.0f64, 0.0f64);
    for it in items {
        if it.name.trim().is_empty() {
            return Err("item name is empty".into());
        }
        if !(it.kg > 0.0) || it.kg > 10_000.0 {
            return Err(format!("kg out of range for {}", it.name));
        }
        let (destination, prep, alerts) = decide(&it.material, &it.condition)?;
        let is_diverted = destination != "landfill";
        total += it.kg;
        if is_diverted {
            diverted += it.kg;
        }
        decisions.push(Decision {
            name: it.name.clone(),
            material: it.material.clone(),
            condition: it.condition.clone(),
            kg: it.kg,
            destination,
            prep,
            alerts,
            diverted: is_diverted,
        });
    }
    Ok(Summary {
        count: decisions.len(),
        decisions,
        total_kg: total,
        diverted_kg: diverted,
        diversion_pct: if total > 0.0 { diverted / total * 100.0 } else { 0.0 },
    })
}

/// Full catalog: every material x condition combination, for the tree UI.
pub fn catalog_json() -> String {
    let mut parts = Vec::new();
    for m in MATERIALS {
        for c in CONDITIONS {
            let (dest, prep, alerts) = decide(m, c).unwrap();
            parts.push(format!(
                "{{\"material\":\"{}\",\"condition\":\"{}\",\"destination\":\"{}\",\"prep\":[{}],\"alerts\":[{}]}}",
                m, c, dest,
                prep.iter().map(|p| format!("\"{}\"", p)).collect::<Vec<_>>().join(","),
                alerts.iter().map(|p| format!("\"{}\"", p)).collect::<Vec<_>>().join(","),
            ));
        }
    }
    format!("[{}]", parts.join(","))
}

pub fn demo_items() -> Vec<Item> {
    let mk = |name: &str, material: &str, condition: &str, kg: f64| Item {
        name: name.into(), material: material.into(), condition: condition.into(), kg,
    };
    vec![
        mk("PET bottles", "plastic", "dirty", 1.2),
        mk("Cardboard boxes", "paper", "clean", 3.5),
        mk("Pizza box", "paper", "dirty", 0.4),
        mk("Broken jar", "glass", "broken", 0.8),
        mk("Food scraps", "organic", "dirty", 2.6),
        mk("AA batteries", "battery", "clean", 0.3),
        mk("Old phone", "electronics", "broken", 0.2),
        mk("Worn jeans", "textile", "dirty", 0.7),
        mk("Cooking oil", "chemical", "clean", 0.9),
    ]
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.decisions.iter().map(|d| format!(
        "{{\"name\":\"{}\",\"material\":\"{}\",\"condition\":\"{}\",\"kg\":{:.2},\"destination\":\"{}\",\"prep\":[{}],\"alerts\":[{}],\"diverted\":{}}}",
        esc(&d.name), d.material, d.condition, d.kg, d.destination,
        d.prep.iter().map(|p| format!("\"{}\"", p)).collect::<Vec<_>>().join(","),
        d.alerts.iter().map(|p| format!("\"{}\"", p)).collect::<Vec<_>>().join(","),
        d.diverted,
    )).collect();
    format!(
        "{{\"decisions\":[{}],\"count\":{},\"total_kg\":{:.2},\"diverted_kg\":{:.2},\"diversion_pct\":{:.2},\"catalog\":{}}}",
        rows.join(","), s.count, s.total_kg, s.diverted_kg, s.diversion_pct, catalog_json()
    )
}
