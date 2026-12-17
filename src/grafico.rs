use crate::nucleo::{demo_links, demo_nodes, demo_query, explore};

/// Kinship-degree bars per node (lilac), deterministic byte-for-byte.
pub fn chart_svg() -> String {
    let s = explore(&demo_nodes(), &demo_links(), &demo_query()).expect("demo network is valid");
    let mut ranked: Vec<_> = s.nodes.iter().collect();
    ranked.sort_by(|a, b| b.degree.cmp(&a.degree).then(a.node.name.cmp(&b.node.name)));
    let max = ranked.first().map(|n| n.degree).unwrap_or(1) as f64;
    let height = 110 + ranked.len() * 34;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Cultural kinship degree by node\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#170d24\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#f3e8ff\">ARA 1383 — Cultural kinship degree (links per node)</text>\n",
        height
    ));
    for (i, n) in ranked.iter().enumerate() {
        let y = 76 + i * 34;
        let w = n.degree as f64 / max * 430.0;
        let color = if n.node.name == s.hub { "#e879f9" } else { "#a78bfa" };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#ddd6fe\">{}</text>",
            y + 17,
            n.node.name
        ));
        out.push_str(&format!(
            "<rect x=\"270\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"8\" fill=\"{}\"/>",
            y, w, color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} · {}</text>\n",
            282.0 + w,
            y + 17,
            n.degree,
            n.node.year
        ));
    }
    out.push_str("</svg>\n");
    out
}
