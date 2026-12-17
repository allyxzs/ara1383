use ara1383::grafico::chart_svg;
use ara1383::json::parse_network;
use ara1383::nucleo::{
    ancestors_of, components, demo_links, demo_nodes, demo_query, descendants_of, explore,
    longest_chain, shortest_path, summary_json, Link, Node, Query,
};
use ara1383::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_exploration() {
    let s = explore(&demo_nodes(), &demo_links(), &demo_query()).unwrap();
    assert_eq!(s.count, 13);
    assert_eq!(s.link_count, 15);
    assert_eq!(s.oldest, "Gregorian chant");
    assert_eq!(s.newest, "Electronic dance");
    assert_eq!(s.span_years, 1180);
    assert_eq!(s.hub, "Jazz");
    assert_eq!(s.hub_degree, 5);
    assert_eq!(s.components, 1);
    assert_eq!(s.longest_chain, 7);
    assert_eq!(
        s.path,
        vec!["Gregorian chant", "Polyphony", "Baroque opera", "Jazz", "Funk", "Electronic dance"]
    );
    assert!(s.curiosities.iter().any(|c| c.code == "path_steps" && c.value == 5.0));
}

#[test]
fn kinship_queries() {
    let (nodes, links) = (demo_nodes(), demo_links());
    let anc = ancestors_of(&nodes, &links, "Electronic dance");
    assert!(anc.contains("Gregorian chant") && anc.contains("Funk"));
    assert_eq!(anc.len(), 7);
    assert!(descendants_of(&nodes, &links, "Samba").contains("Tropicalia"));
    assert_eq!(shortest_path(&nodes, &links, "Samba", "Samba"), vec!["Samba"]);
    assert_eq!(components(&nodes, &links), 1);
    assert_eq!(longest_chain(&nodes, &links), 7);
}

#[test]
fn common_ancestors_and_shared_tags() {
    let q = Query { from: "Bossa nova".into(), to: "Tropicalia".into() };
    let s = explore(&demo_nodes(), &demo_links(), &q).unwrap();
    assert_eq!(s.common_ancestors, vec!["Blues", "Samba"]);
    assert_eq!(s.shared_tags, vec!["guitar"]);
}

#[test]
fn unrelated_and_errors() {
    let mk = |name: &str, year: i32| Node {
        name: name.into(),
        kind: "genre".into(),
        year,
        region: "X".into(),
        tags: vec![],
    };
    let nodes = vec![mk("A", 1900), mk("B", 1950), mk("C", 2000)];
    let q = Query { from: "A".into(), to: "C".into() };
    let s = explore(&nodes, &[], &q).unwrap();
    assert!(s.path.is_empty());
    assert_eq!(s.components, 3);
    assert!(s.curiosities.iter().any(|c| c.code == "unrelated"));
    // duplicate, unknown endpoint, self link, bad strength, bad query
    assert!(explore(&[mk("A", 1), mk("A", 2)], &[], &q).is_err());
    let bad = vec![Link { from: "A".into(), to: "Z".into(), relation: "influenced".into(), strength: 0.5 }];
    assert!(explore(&nodes, &bad, &q).is_err());
    let self_link = vec![Link { from: "A".into(), to: "A".into(), relation: "influenced".into(), strength: 0.5 }];
    assert!(explore(&nodes, &self_link, &q).is_err());
    let strong = vec![Link { from: "A".into(), to: "B".into(), relation: "influenced".into(), strength: 2.0 }];
    assert!(explore(&nodes, &strong, &q).is_err());
    assert!(parse_network("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/rede.json").unwrap();
    let (nodes, links, q) = parse_network(&raw).unwrap();
    assert_eq!(nodes.len(), 13);
    assert_eq!(links.len(), 15);
    assert_eq!(q.from, "Bossa nova");
    let s = explore(&nodes, &links, &q).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"hub\":\"Jazz\""));
    assert!(json.contains("\"common_ancestors\":[\"Blues\",\"Samba\"]"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Jazz"));
    assert!(chart_svg().contains("#a78bfa"));
}

fn dict_keys(segment: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = segment.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == '_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '_') {
                i += 1;
            }
            let word: String = bytes[start..i].iter().collect();
            if i + 1 < bytes.len() && bytes[i] == ':' && bytes[i + 1] == '"' {
                keys.insert(word);
            }
        } else {
            i += 1;
        }
    }
    keys
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1383-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = PAGE.split("\nen:{").nth(1).unwrap().split("\npt:{").next().unwrap();
    let pt = PAGE.split("\npt:{").nth(1).unwrap().split("\nes:{").next().unwrap();
    let es = PAGE.split("\nes:{").nth(1).unwrap().split("}};").next().unwrap();
    let (ken, kpt, kes) = (dict_keys(en), dict_keys(pt), dict_keys(es));
    assert!(ken.len() >= 40, "only {} en keys", ken.len());
    assert_eq!(ken, kpt, "en/pt dictionary keys differ");
    assert_eq!(ken, kes, "en/es dictionary keys differ");
    for key in ["title", "subtitle", "network", "curiosities", "explore", "limits"] {
        assert!(ken.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "13830"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
