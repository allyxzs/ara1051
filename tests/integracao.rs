use ara1051::grafico::chart_svg;
use ara1051::json::parse_items;
use ara1051::nucleo::{decide, demo_items, guide, Item, CONDITIONS, MATERIALS};
use ara1051::web::PAGE;

fn item(material: &str, condition: &str, kg: f64) -> Item {
    Item { name: "x".into(), material: material.into(), condition: condition.into(), kg }
}

#[test]
fn hazardous_never_goes_to_landfill() {
    for m in ["battery", "electronics", "chemical"] {
        for c in CONDITIONS {
            assert_eq!(decide(m, c).unwrap().0, "hazardous", "{} {}", m, c);
        }
    }
}

#[test]
fn decision_tree_branches() {
    assert_eq!(decide("paper", "dirty").unwrap().0, "landfill");
    assert_eq!(decide("paper", "clean").unwrap().0, "recycling");
    assert_eq!(decide("organic", "dirty").unwrap().0, "compost");
    assert_eq!(decide("textile", "clean").unwrap().0, "donation");
    assert_eq!(decide("textile", "broken").unwrap().0, "textile");
    assert_eq!(decide("wood", "clean").unwrap().0, "reuse");
    assert_eq!(decide("wood", "broken").unwrap().0, "rubble");
    let (_, prep, alerts) = decide("glass", "broken").unwrap();
    assert!(prep.contains(&"wrap") && alerts.contains(&"sharp"));
}

#[test]
fn catalog_covers_every_combination() {
    for m in MATERIALS {
        for c in CONDITIONS {
            assert!(decide(m, c).is_ok(), "{} {}", m, c);
        }
    }
}

#[test]
fn diversion_share_by_weight() {
    let s = guide(&[item("plastic", "clean", 3.0), item("paper", "dirty", 1.0)]).unwrap();
    assert_eq!(s.count, 2);
    assert!((s.diversion_pct - 75.0).abs() < 1e-9);
    assert!((s.diverted_kg - 3.0).abs() < 1e-9);
}

#[test]
fn demo_is_deterministic_and_mostly_diverted() {
    let a = guide(&demo_items()).unwrap();
    let b = guide(&demo_items()).unwrap();
    assert_eq!(a.count, 9);
    assert!((a.diversion_pct - b.diversion_pct).abs() < 1e-9);
    assert!(a.diversion_pct > 90.0, "{}", a.diversion_pct);
}

#[test]
fn rejects_invalid_input() {
    assert!(guide(&[]).is_err());
    assert!(guide(&[item("unobtanium", "clean", 1.0)]).is_err());
    assert!(guide(&[item("plastic", "shiny", 1.0)]).is_err());
    assert!(guide(&[item("plastic", "clean", 0.0)]).is_err());
    assert!(guide(&[item("plastic", "clean", -1.0)]).is_err());
}

#[test]
fn parses_example_json() {
    let raw = std::fs::read_to_string("exemplo/itens.json").unwrap();
    let items = parse_items(&raw).unwrap();
    assert_eq!(items.len(), 4);
    assert!(guide(&items).is_ok());
    assert!(parse_items("{}").is_err());
}

#[test]
fn chart_is_deterministic_svg() {
    let a = chart_svg(&demo_items());
    assert_eq!(a, chart_svg(&demo_items()));
    assert!(a.starts_with("<svg") && a.contains("ARA 1051"));
}

fn keys_of(block: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let bytes: Vec<char> = block.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let start = i + 1;
            let mut j = start;
            while j < bytes.len() && bytes[j] != '"' { j += 1; }
            if j + 1 < bytes.len() && bytes[j + 1] == ':' {
                keys.push(bytes[start..j].iter().collect());
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    keys.sort();
    keys
}

#[test]
fn page_is_trilingual_with_same_keys() {
    assert!(PAGE.contains("localStorage.getItem(\"ara1051-lang\")"));
    assert!(PAGE.contains("data-lang=\"en\"") && PAGE.contains("data-lang=\"pt\"") && PAGE.contains("data-lang=\"es\""));
    let en = PAGE.split("\"en\":{").nth(1).unwrap().split("\"pt\":{").next().unwrap();
    let pt = PAGE.split("\"pt\":{").nth(1).unwrap().split("\"es\":{").next().unwrap();
    let es = PAGE.split("\"es\":{").nth(1).unwrap().split("};").next().unwrap();
    assert_eq!(keys_of(en), keys_of(pt));
    assert_eq!(keys_of(en), keys_of(es));
    assert!(keys_of(en).len() > 40);
}

#[test]
fn readmes_exist_and_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
        assert!(txt.contains("assets/demo.gif"), "{}", f);
    }
}
