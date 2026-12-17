use ara1383::grafico::chart_svg;
use ara1383::json::parse_network;
use ara1383::nucleo::{demo_links, demo_nodes, demo_query, explore, summary_json, Summary};
use ara1383::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1383 — Explorador de Genealogia Cultural (demo, 2026-12-17)",
        "es" => "ARA 1383 — Explorador de Genealogía Cultural (demo, 2026-12-17)",
        _ => "ARA 1383 — Cultural Genealogy Explorer (demo, 2026-12-17)",
    };
    println!("{}", title);
    let mut ranked: Vec<_> = s.nodes.iter().collect();
    ranked.sort_by(|a, b| b.degree.cmp(&a.degree).then(a.node.name.cmp(&b.node.name)));
    for n in ranked {
        println!(
            "- {:<18} {:<10} {:>5}  degree {}  ancestors {}  descendants {}  [{}]",
            n.node.name,
            n.node.kind,
            n.node.year,
            n.degree,
            n.ancestors,
            n.descendants,
            n.node.tags.join(",")
        );
    }
    println!("path {} -> {}: {}", s.query.from, s.query.to, s.path.join(" -> "));
    println!(
        "{} cultures · {} links · span {} years ({}..{}) · hub {} ({}) · longest chain {} · {} family/families · mean strength {:.2}",
        s.count, s.link_count, s.span_years, s.oldest, s.newest, s.hub, s.hub_degree,
        s.longest_chain, s.components, s.mean_strength
    );
    for c in &s.curiosities {
        println!("* {} {} {} {:.0}", c.code, c.a, c.b, c.value);
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13830").expect("bind 127.0.0.1:13830");
    println!("ARA 1383 Cultural Genealogy Explorer at http://127.0.0.1:13830");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1383\",\"porta\":13830}");
        } else if first.starts_with("GET /api/demo") {
            let s = explore(&demo_nodes(), &demo_links(), &demo_query()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/explore") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_network(body).and_then(|(n, l, q)| explore(&n, &l, &q)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1383 1.0.0"),
        "demo" => show(&explore(&demo_nodes(), &demo_links(), &demo_query()).unwrap(), lang),
        "explore" | "explorar" => {
            let path = args.get(1).expect("usage: ara1383 explore exemplo/rede.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let (nodes, links, q) = parse_network(&raw).expect("parse network");
            show(&explore(&nodes, &links, &q).expect("explore"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | explore <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
