use crate::nucleo::{guide, Item};
use std::collections::BTreeMap;

/// Kg per destination for the demo items, deterministic byte-for-byte.
pub fn chart_svg(items: &[Item]) -> String {
    let s = guide(items).expect("demo items are valid");
    let mut by_dest: BTreeMap<&str, f64> = BTreeMap::new();
    for d in &s.decisions {
        *by_dest.entry(d.destination).or_insert(0.0) += d.kg;
    }
    let mut rows: Vec<(&str, f64)> = by_dest.into_iter().collect();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(b.0)));
    let max = rows.iter().map(|r| r.1).fold(0.0f64, f64::max).max(0.1);
    let color = |dest: &str| match dest {
        "landfill" => "#ef4444",
        "hazardous" => "#f59e0b",
        "compost" => "#4ade80",
        _ => "#b6f34c",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Kg per destination\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#0b1206\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f2fbe4\">ARA 1051 — Demo kg per destination</text>\n");
    for (i, (dest, kg)) in rows.iter().enumerate() {
        let y = 86 + i * 58;
        let w = kg / max * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#d9edbe\">{}</text>",
            y + 22, dest
        ));
        out.push_str(&format!(
            "<rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, color(dest)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1} kg</text>\n",
            242.0 + w, y + 22, kg
        ));
    }
    out.push_str("</svg>\n");
    out
}
