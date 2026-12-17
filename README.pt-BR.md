# ARA 1383 — Explorador de Genealogia Cultural

[English](README.md) · [**Português**](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo do ARA 1383">

> *Toda cultura tem primos. Encontre o fio da família.*

Explorador local e privado de **genealogia cultural**: tradições, movimentos
e gêneros como nós numa rede lilás de parentesco, ligados por influência,
fusão, revival e sampling. Descobre conexões e curiosidades — o caminho de
parentesco mais curto entre duas culturas, ancestrais comuns, temas
compartilhados, o centro da família, a maior cadeia de linhagem e a raiz mais
antiga. Rust puro, só biblioteca padrão, zero dependências, sem nuvem, sem
telemetria.

## O que faz

- Monta um grafo de parentesco a partir dos seus nós (`name, kind, year,
  region, tags`) e elos (`from, to, relation, strength` 0–1), com validação
  (duplicados, pontas desconhecidas, auto-elos e forças inválidas são
  rejeitados).
- Calcula por cultura: grau de parentesco, ancestrais e descendentes
  direcionados.
- Responde a um par consultado: caminho de parentesco mais curto (BFS),
  ancestrais comuns e temas compartilhados.
- Revela curiosidades: raiz mais antiga, centro da família, arco de anos,
  maior cadeia de linhagem, famílias separadas, distância de primos.
- Serve uma UI web escura premium lilás: rede de parentesco clicável com o
  caminho consultado brilhando, números grandes e cartões de curiosidades —
  totalmente trilíngue (EN padrão, PT, ES; seletor + preferência salva).

## Demo (determinística, offline)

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

![grafico](assets/grafico.svg)

## Como rodar

```sh
make build          # cargo build --release (sem crates externas)
./bin/ara1383 demo
./bin/ara1383 explore exemplo/rede.json
./bin/ara1383 grafico assets/grafico.svg
./bin/ara1383 serve            # http://127.0.0.1:13830
./bin/ara1383 --version        # ara1383 1.0.0
./bin/ara1383 demo --lang pt   # ou --lang es
```

Formato de entrada (`exemplo/rede.json`): `{"nodes":[...], "links":[...],
"query":{"from":"Bossa nova","to":"Tropicalia"}}` — no exemplo, Bossa nova e
Tropicalia compartilham os ancestrais comuns Blues e Samba, e o tema
`guitar`.

## API (só local, 127.0.0.1:13830)

- `GET /api/health` → `{"ok":true,"agente":"ara1383","porta":13830}`
- `GET /api/demo` → JSON completo da exploração da rede demo
- `POST /api/explore` → mesmo JSON para a sua rede enviada

## Testes

```sh
make check   # cargo test + diff byte a byte do gráfico + demo + exemplo + --version
```

Os testes cobrem a exploração demo, consultas de parentesco, ancestrais
comuns, casos de erro, leitura do exemplo, determinismo do gráfico e a regra
trilíngue (dicionários EN/PT/ES com conjuntos de chaves idênticos; os três
READMEs existem e se linkam).

## Privacidade

Tudo roda na sua máquina: o servidor escuta só em `127.0.0.1:13830`, não há
requisições externas, CDN nem telemetria. Sua rede nunca sai do aparelho.

## Limites honestos

Explorador local e lúdico sobre elos que você fornece. Influência cultural é
debatida, emaranhada e aqui simplificada num grafo; datas e elos da demo são
traços largos, não erudição. Não substitui historiadores nem pesquisa
cultural.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
