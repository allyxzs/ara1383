# ARA 1383 — Cultural Genealogy Explorer

[**English**](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="ARA 1383 logo">

> *Every culture has cousins. Find the family thread.*

A local, private explorer of **cultural genealogy**: traditions, movements and
genres as nodes in a lilac kinship web, linked by influence, fusion, revival
and sampling. It discovers connections and curiosities — the shortest kinship
path between two cultures, their common ancestors, shared themes, the family
hub, the longest lineage chain and the oldest root. Pure Rust, standard
library only, zero dependencies, no cloud, no telemetry.

## What it does

- Builds a kinship graph from your nodes (`name, kind, year, region, tags`)
  and links (`from, to, relation, strength` 0–1), with validation
  (duplicates, unknown endpoints, self-links and bad strengths are rejected).
- Computes per culture: kinship degree, directed ancestors and descendants.
- Answers a query pair: shortest kinship path (BFS), common ancestors and
  shared themes.
- Surfaces curiosities: oldest root, family hub, year span, longest lineage
  chain, separate families, cousin distance.
- Serves a dark premium lilac web UI: clickable kinship network with the
  query path glowing, big-number stats and curiosity cards — fully
  trilingual (EN default, PT, ES; selector + saved preference).

## Demo (deterministic, offline)

```text
$ ./bin/ara1383 demo
ARA 1383 — Cultural Genealogy Explorer (demo, 2026-12-17)
- Jazz               genre       1900  degree 5  ancestors 4  descendants 5  [improvisation,harmony,rhythm]
- Funk               genre       1965  degree 4  ancestors 5  descendants 3  [rhythm,bass,dance]
...
path Gregorian chant -> Electronic dance: Gregorian chant -> Polyphony -> Baroque opera -> Jazz -> Funk -> Electronic dance
13 cultures · 15 links · span 1180 years (Gregorian chant..Electronic dance) · hub Jazz (5) · longest chain 7 · 1 family/families · mean strength 0.75
```

![print](assets/print.png)

![chart](assets/grafico.svg)

## Run it

```sh
make build          # cargo build --release (no external crates)
./bin/ara1383 demo
./bin/ara1383 explore exemplo/rede.json
./bin/ara1383 grafico assets/grafico.svg
./bin/ara1383 serve            # http://127.0.0.1:13830
./bin/ara1383 --version        # ara1383 1.0.0
./bin/ara1383 demo --lang pt   # or --lang es
```

Input format (`exemplo/rede.json`): `{"nodes":[...], "links":[...],
"query":{"from":"Bossa nova","to":"Tropicalia"}}` — in the example, Bossa nova
and Tropicalia share the common ancestors Blues and Samba, and the theme
`guitar`.

## API (local only, 127.0.0.1:13830)

- `GET /api/health` → `{"ok":true,"agente":"ara1383","porta":13830}`
- `GET /api/demo` → full exploration JSON for the demo network
- `POST /api/explore` → same JSON for your posted network

## Tests

```sh
make check   # cargo test + chart byte-diff + demo + example + --version
```

Tests cover the demo exploration, kinship queries, common ancestors, error
cases, example parsing, chart determinism, and the trilingual rule (EN/PT/ES
dictionaries with identical key sets; the three READMEs exist and cross-link).

## Privacy

Everything runs on your machine: the server binds only `127.0.0.1:13830`,
there are no external requests, no CDN and no telemetry. Your network never
leaves the device.

## Honest limits

A playful local explorer over links you provide. Cultural influence is
debated, tangled and simplified here into a graph; dates and links in the
demo are broad strokes, not scholarship. It does not replace historians or
cultural research.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
