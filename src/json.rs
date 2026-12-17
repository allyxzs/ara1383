//! Minimal JSON helpers (no external crates): parse nodes/links/query.
use crate::nucleo::{Link, Node, Query};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => {
                if let Some(n) = chars.next() {
                    out.push(n);
                }
            }
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Objects nested one level inside the root object (array items).
fn inner_objects(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut prev = '\0';
    for (i, c) in input.char_indices() {
        if in_str {
            if c == '"' && prev != '\\' {
                in_str = false;
            }
            prev = c;
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        out.push(input[s..=i].to_string());
                    }
                }
            }
            _ => {}
        }
        prev = c;
    }
    out
}

/// Parse {"nodes":[{name,kind,year,region,tags}],"links":[{from,to,relation,strength}],
///        "query":{from,to}} — query optional (defaults to first/last node).
pub fn parse_network(input: &str) -> Result<(Vec<Node>, Vec<Link>, Query), String> {
    let (head, query_part) = match input.find("\"query\"") {
        Some(i) => (&input[..i], Some(&input[i..])),
        None => (input, None),
    };
    let mut nodes = Vec::new();
    let mut links = Vec::new();
    for obj in inner_objects(head) {
        if let Some(name) = field_str(&obj, "name") {
            nodes.push(Node {
                name,
                kind: field_str(&obj, "kind").unwrap_or_else(|| "tradition".into()),
                year: field_num(&obj, "year").ok_or("missing year")? as i32,
                region: field_str(&obj, "region").unwrap_or_default(),
                tags: field_str(&obj, "tags")
                    .unwrap_or_default()
                    .split(',')
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect(),
            });
        } else if let (Some(from), Some(to)) = (field_str(&obj, "from"), field_str(&obj, "to")) {
            links.push(Link {
                from,
                to,
                relation: field_str(&obj, "relation").unwrap_or_else(|| "influenced".into()),
                strength: field_num(&obj, "strength").unwrap_or(0.5),
            });
        }
    }
    if nodes.is_empty() {
        return Err("no nodes found".into());
    }
    let query = match query_part {
        Some(qp) => Query {
            from: field_str(qp, "from").ok_or("query.from missing")?,
            to: field_str(qp, "to").ok_or("query.to missing")?,
        },
        None => Query {
            from: nodes.first().unwrap().name.clone(),
            to: nodes.last().unwrap().name.clone(),
        },
    };
    Ok((nodes, links, query))
}
