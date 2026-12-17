//! Cultural genealogy core: a kinship graph of traditions, movements and
//! genres linked by influence. Computes shortest kinship paths, common
//! ancestors, hubs, components, the longest lineage chain and curiosities.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub kind: String, // tradition | movement | genre | technology
    pub year: i32,
    pub region: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub relation: String, // influenced | fused_with | revived | sampled
    pub strength: f64,    // 0..=1
}

#[derive(Clone, Debug)]
pub struct Query {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug)]
pub struct NodeInfo {
    pub node: Node,
    pub degree: usize,
    pub ancestors: usize,
    pub descendants: usize,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug)]
pub struct Curiosity {
    pub code: String,
    pub a: String,
    pub b: String,
    pub value: f64,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub count: usize,
    pub link_count: usize,
    pub nodes: Vec<NodeInfo>,
    pub links: Vec<Link>,
    pub query: Query,
    pub path: Vec<String>,
    pub common_ancestors: Vec<String>,
    pub shared_tags: Vec<String>,
    pub curiosities: Vec<Curiosity>,
    pub oldest: String,
    pub newest: String,
    pub span_years: i32,
    pub hub: String,
    pub hub_degree: usize,
    pub components: usize,
    pub longest_chain: usize,
    pub mean_strength: f64,
}

pub fn demo_nodes() -> Vec<Node> {
    let n = |name: &str, kind: &str, year: i32, region: &str, tags: &str| Node {
        name: name.into(),
        kind: kind.into(),
        year,
        region: region.into(),
        tags: tags.split(',').map(|t| t.trim().to_string()).collect(),
    };
    vec![
        n("Gregorian chant", "tradition", 800, "Europe", "voice,ritual,melody"),
        n("Polyphony", "tradition", 1150, "Europe", "voice,harmony,ritual"),
        n("Baroque opera", "genre", 1600, "Italy", "voice,stage,harmony"),
        n("Blues", "genre", 1890, "United States", "voice,guitar,improvisation"),
        n("Jazz", "genre", 1900, "United States", "improvisation,harmony,rhythm"),
        n("Samba", "genre", 1917, "Brazil", "rhythm,percussion,dance"),
        n("Rock and roll", "genre", 1950, "United States", "guitar,rhythm,dance"),
        n("Bossa nova", "genre", 1958, "Brazil", "harmony,guitar,melody"),
        n("Funk", "genre", 1965, "United States", "rhythm,bass,dance"),
        n("Tropicalia", "movement", 1967, "Brazil", "guitar,stage,experiment"),
        n("Afrobeat", "genre", 1968, "Nigeria", "rhythm,percussion,horns"),
        n("Hip hop", "movement", 1973, "United States", "rhythm,voice,sampling"),
        n("Electronic dance", "genre", 1980, "Europe", "sampling,rhythm,dance"),
    ]
}

pub fn demo_links() -> Vec<Link> {
    let l = |from: &str, to: &str, relation: &str, strength: f64| Link {
        from: from.into(),
        to: to.into(),
        relation: relation.into(),
        strength,
    };
    vec![
        l("Gregorian chant", "Polyphony", "influenced", 0.9),
        l("Polyphony", "Baroque opera", "influenced", 0.8),
        l("Baroque opera", "Jazz", "influenced", 0.3),
        l("Blues", "Jazz", "influenced", 0.9),
        l("Blues", "Rock and roll", "influenced", 0.95),
        l("Jazz", "Bossa nova", "fused_with", 0.8),
        l("Samba", "Bossa nova", "fused_with", 0.9),
        l("Samba", "Tropicalia", "revived", 0.7),
        l("Rock and roll", "Tropicalia", "fused_with", 0.8),
        l("Jazz", "Funk", "influenced", 0.7),
        l("Funk", "Hip hop", "sampled", 0.95),
        l("Jazz", "Afrobeat", "fused_with", 0.7),
        l("Funk", "Afrobeat", "fused_with", 0.6),
        l("Hip hop", "Electronic dance", "sampled", 0.6),
        l("Funk", "Electronic dance", "sampled", 0.7),
    ]
}

pub fn demo_query() -> Query {
    Query { from: "Gregorian chant".into(), to: "Electronic dance".into() }
}

fn validate(nodes: &[Node], links: &[Link], q: &Query) -> Result<(), String> {
    if nodes.len() < 2 {
        return Err("at least two nodes are required".into());
    }
    let mut seen = HashSet::new();
    for n in nodes {
        if n.name.trim().is_empty() {
            return Err("node with empty name".into());
        }
        if !seen.insert(n.name.clone()) {
            return Err(format!("duplicate node {}", n.name));
        }
        if !(-3000..=2100).contains(&n.year) {
            return Err(format!("year out of range for {}", n.name));
        }
    }
    for l in links {
        if !seen.contains(&l.from) || !seen.contains(&l.to) {
            return Err(format!("link with unknown endpoint {} -> {}", l.from, l.to));
        }
        if l.from == l.to {
            return Err(format!("self link on {}", l.from));
        }
        if !(0.0..=1.0).contains(&l.strength) {
            return Err(format!("strength out of 0..=1 on {} -> {}", l.from, l.to));
        }
    }
    if !seen.contains(&q.from) || !seen.contains(&q.to) {
        return Err("query endpoints must be nodes".into());
    }
    Ok(())
}

fn adjacency(nodes: &[Node], links: &[Link], directed: bool, reverse: bool) -> HashMap<String, Vec<String>> {
    let mut adj: HashMap<String, Vec<String>> =
        nodes.iter().map(|n| (n.name.clone(), Vec::new())).collect();
    for l in links {
        let (a, b) = if reverse { (&l.to, &l.from) } else { (&l.from, &l.to) };
        adj.get_mut(a).unwrap().push(b.clone());
        if !directed {
            adj.get_mut(b).unwrap().push(a.clone());
        }
    }
    for v in adj.values_mut() {
        v.sort();
        v.dedup();
    }
    adj
}

/// Shortest kinship path over the undirected graph (BFS); empty if unrelated.
pub fn shortest_path(nodes: &[Node], links: &[Link], from: &str, to: &str) -> Vec<String> {
    if from == to {
        return vec![from.to_string()];
    }
    let adj = adjacency(nodes, links, false, false);
    let mut prev: HashMap<String, String> = HashMap::new();
    let mut queue = VecDeque::from([from.to_string()]);
    prev.insert(from.to_string(), String::new());
    while let Some(cur) = queue.pop_front() {
        for next in adj.get(&cur).cloned().unwrap_or_default() {
            if !prev.contains_key(&next) {
                prev.insert(next.clone(), cur.clone());
                if next == to {
                    let mut path = vec![to.to_string()];
                    let mut c = to.to_string();
                    while prev[&c] != "" {
                        c = prev[&c].clone();
                        path.push(c.clone());
                    }
                    path.reverse();
                    return path;
                }
                queue.push_back(next);
            }
        }
    }
    Vec::new()
}

/// All directed ancestors of a node (who influenced it, transitively).
pub fn ancestors_of(nodes: &[Node], links: &[Link], name: &str) -> BTreeSet<String> {
    let adj = adjacency(nodes, links, true, true);
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::from([name.to_string()]);
    while let Some(cur) = queue.pop_front() {
        for next in adj.get(&cur).cloned().unwrap_or_default() {
            if next != name && seen.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }
    seen
}

pub fn descendants_of(nodes: &[Node], links: &[Link], name: &str) -> BTreeSet<String> {
    let adj = adjacency(nodes, links, true, false);
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::from([name.to_string()]);
    while let Some(cur) = queue.pop_front() {
        for next in adj.get(&cur).cloned().unwrap_or_default() {
            if next != name && seen.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }
    seen
}

pub fn components(nodes: &[Node], links: &[Link]) -> usize {
    let adj = adjacency(nodes, links, false, false);
    let mut seen = HashSet::new();
    let mut count = 0;
    for n in nodes {
        if seen.insert(n.name.clone()) {
            count += 1;
            let mut queue = VecDeque::from([n.name.clone()]);
            while let Some(cur) = queue.pop_front() {
                for next in adj.get(&cur).cloned().unwrap_or_default() {
                    if seen.insert(next.clone()) {
                        queue.push_back(next);
                    }
                }
            }
        }
    }
    count
}

/// Longest directed lineage chain (in nodes); cycles are cut, not followed.
pub fn longest_chain(nodes: &[Node], links: &[Link]) -> usize {
    let adj = adjacency(nodes, links, true, false);
    fn dfs(
        cur: &str,
        adj: &HashMap<String, Vec<String>>,
        memo: &mut HashMap<String, usize>,
        visiting: &mut HashSet<String>,
    ) -> usize {
        if let Some(v) = memo.get(cur) {
            return *v;
        }
        if !visiting.insert(cur.to_string()) {
            return 0;
        }
        let best = adj
            .get(cur)
            .map(|ns| ns.iter().map(|n| dfs(n, adj, memo, visiting)).max().unwrap_or(0))
            .unwrap_or(0);
        visiting.remove(cur);
        let v = best + 1;
        memo.insert(cur.to_string(), v);
        v
    }
    let mut memo = HashMap::new();
    nodes
        .iter()
        .map(|n| dfs(&n.name, &adj, &mut memo, &mut HashSet::new()))
        .max()
        .unwrap_or(0)
}

pub fn explore(nodes: &[Node], links: &[Link], q: &Query) -> Result<Summary, String> {
    validate(nodes, links, q)?;
    let mut degree: BTreeMap<String, usize> = nodes.iter().map(|n| (n.name.clone(), 0)).collect();
    for l in links {
        *degree.get_mut(&l.from).unwrap() += 1;
        *degree.get_mut(&l.to).unwrap() += 1;
    }
    let total = nodes.len() as f64;
    let infos: Vec<NodeInfo> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let angle = std::f64::consts::TAU * i as f64 / total - std::f64::consts::FRAC_PI_2;
            NodeInfo {
                node: n.clone(),
                degree: degree[&n.name],
                ancestors: ancestors_of(nodes, links, &n.name).len(),
                descendants: descendants_of(nodes, links, &n.name).len(),
                x: 50.0 + 42.0 * angle.cos(),
                y: 50.0 + 42.0 * angle.sin(),
            }
        })
        .collect();
    let path = shortest_path(nodes, links, &q.from, &q.to);
    let anc_from = ancestors_of(nodes, links, &q.from);
    let anc_to = ancestors_of(nodes, links, &q.to);
    let common: Vec<String> = anc_from.intersection(&anc_to).cloned().collect();
    let tags_of = |name: &str| -> BTreeSet<String> {
        nodes.iter().find(|n| n.name == name).map(|n| n.tags.iter().cloned().collect()).unwrap_or_default()
    };
    let shared: Vec<String> = tags_of(&q.from).intersection(&tags_of(&q.to)).cloned().collect();
    let oldest = nodes.iter().min_by_key(|n| n.year).unwrap();
    let newest = nodes.iter().max_by_key(|n| n.year).unwrap();
    let (hub, hub_degree) = degree.iter().max_by_key(|(_, d)| **d).map(|(k, v)| (k.clone(), *v)).unwrap();
    let comps = components(nodes, links);
    let chain = longest_chain(nodes, links);
    let mean_strength = if links.is_empty() {
        0.0
    } else {
        links.iter().map(|l| l.strength).sum::<f64>() / links.len() as f64
    };
    let mut curiosities = vec![
        Curiosity { code: "oldest_root".into(), a: oldest.name.clone(), b: String::new(), value: oldest.year as f64 },
        Curiosity { code: "hub".into(), a: hub.clone(), b: String::new(), value: hub_degree as f64 },
        Curiosity { code: "span".into(), a: oldest.name.clone(), b: newest.name.clone(), value: (newest.year - oldest.year) as f64 },
        Curiosity { code: "longest_chain".into(), a: String::new(), b: String::new(), value: chain as f64 },
        Curiosity { code: "components".into(), a: String::new(), b: String::new(), value: comps as f64 },
    ];
    if path.len() > 1 {
        curiosities.push(Curiosity {
            code: "path_steps".into(),
            a: q.from.clone(),
            b: q.to.clone(),
            value: (path.len() - 1) as f64,
        });
    } else {
        curiosities.push(Curiosity { code: "unrelated".into(), a: q.from.clone(), b: q.to.clone(), value: 0.0 });
    }
    if !shared.is_empty() {
        curiosities.push(Curiosity {
            code: "shared_themes".into(),
            a: shared.join(", "),
            b: String::new(),
            value: shared.len() as f64,
        });
    }
    if !common.is_empty() {
        curiosities.push(Curiosity {
            code: "common_ancestors".into(),
            a: common.join(", "),
            b: String::new(),
            value: common.len() as f64,
        });
    }
    Ok(Summary {
        count: nodes.len(),
        link_count: links.len(),
        nodes: infos,
        links: links.to_vec(),
        query: q.clone(),
        path,
        common_ancestors: common,
        shared_tags: shared,
        curiosities,
        oldest: oldest.name.clone(),
        newest: newest.name.clone(),
        span_years: newest.year - oldest.year,
        hub,
        hub_degree,
        components: comps,
        longest_chain: chain,
        mean_strength,
    })
}

pub fn summary_json(s: &Summary) -> String {
    use crate::json::escape;
    let nodes: Vec<String> = s
        .nodes
        .iter()
        .map(|i| {
            format!(
                "{{\"name\":\"{}\",\"kind\":\"{}\",\"year\":{},\"region\":\"{}\",\"tags\":[{}],\"degree\":{},\"ancestors\":{},\"descendants\":{},\"x\":{:.2},\"y\":{:.2}}}",
                escape(&i.node.name),
                escape(&i.node.kind),
                i.node.year,
                escape(&i.node.region),
                i.node.tags.iter().map(|t| format!("\"{}\"", escape(t))).collect::<Vec<_>>().join(","),
                i.degree,
                i.ancestors,
                i.descendants,
                i.x,
                i.y
            )
        })
        .collect();
    let links: Vec<String> = s
        .links
        .iter()
        .map(|l| {
            format!(
                "{{\"from\":\"{}\",\"to\":\"{}\",\"relation\":\"{}\",\"strength\":{:.2}}}",
                escape(&l.from),
                escape(&l.to),
                escape(&l.relation),
                l.strength
            )
        })
        .collect();
    let strs = |v: &[String]| v.iter().map(|x| format!("\"{}\"", escape(x))).collect::<Vec<_>>().join(",");
    let curiosities: Vec<String> = s
        .curiosities
        .iter()
        .map(|c| {
            format!(
                "{{\"code\":\"{}\",\"a\":\"{}\",\"b\":\"{}\",\"value\":{:.2}}}",
                c.code,
                escape(&c.a),
                escape(&c.b),
                c.value
            )
        })
        .collect();
    format!(
        "{{\"count\":{},\"link_count\":{},\"nodes\":[{}],\"links\":[{}],\"query\":{{\"from\":\"{}\",\"to\":\"{}\"}},\"path\":[{}],\"common_ancestors\":[{}],\"shared_tags\":[{}],\"curiosities\":[{}],\"oldest\":\"{}\",\"newest\":\"{}\",\"span_years\":{},\"hub\":\"{}\",\"hub_degree\":{},\"components\":{},\"longest_chain\":{},\"mean_strength\":{:.3}}}",
        s.count,
        s.link_count,
        nodes.join(","),
        links.join(","),
        escape(&s.query.from),
        escape(&s.query.to),
        strs(&s.path),
        strs(&s.common_ancestors),
        strs(&s.shared_tags),
        curiosities.join(","),
        escape(&s.oldest),
        escape(&s.newest),
        s.span_years,
        escape(&s.hub),
        s.hub_degree,
        s.components,
        s.longest_chain,
        s.mean_strength
    )
}
