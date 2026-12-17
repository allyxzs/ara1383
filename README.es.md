# ARA 1383 — Explorador de Genealogía Cultural

[English](README.md) · [Português](README.pt-BR.md) · [**Español**](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo de ARA 1383">

> *Toda cultura tiene primos. Encuentra el hilo de la familia.*

Explorador local y privado de **genealogía cultural**: tradiciones,
movimientos y géneros como nodos en una red lila de parentesco, unidos por
influencia, fusión, revival y sampling. Descubre conexiones y curiosidades:
el camino de parentesco más corto entre dos culturas, ancestros comunes,
temas compartidos, el centro de la familia, la cadena de linaje más larga y
la raíz más antigua. Rust puro, solo biblioteca estándar, cero dependencias,
sin nube, sin telemetría.

## Qué hace

- Construye un grafo de parentesco desde tus nodos (`name, kind, year,
  region, tags`) y vínculos (`from, to, relation, strength` 0–1), con
  validación (duplicados, extremos desconocidos, autovínculos y fuerzas no
  válidas se rechazan).
- Calcula por cultura: grado de parentesco, ancestros y descendientes
  dirigidos.
- Responde a un par consultado: camino de parentesco más corto (BFS),
  ancestros comunes y temas compartidos.
- Revela curiosidades: raíz más antigua, centro de la familia, arco de años,
  cadena de linaje más larga, familias separadas, distancia de primos.
- Sirve una UI web oscura premium lila: red de parentesco clicable con el
  camino consultado brillando, números grandes y tarjetas de curiosidades,
  totalmente trilingüe (EN por defecto, PT, ES; selector + preferencia
  guardada).

## Demo (determinista, sin conexión)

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

## Cómo ejecutarlo

```sh
make build          # cargo build --release (sin crates externos)
./bin/ara1383 demo
./bin/ara1383 explore exemplo/rede.json
./bin/ara1383 grafico assets/grafico.svg
./bin/ara1383 serve            # http://127.0.0.1:13830
./bin/ara1383 --version        # ara1383 1.0.0
./bin/ara1383 demo --lang es   # o --lang pt
```

Formato de entrada (`exemplo/rede.json`): `{"nodes":[...], "links":[...],
"query":{"from":"Bossa nova","to":"Tropicalia"}}` — en el ejemplo, Bossa nova
y Tropicalia comparten los ancestros comunes Blues y Samba, y el tema
`guitar`.

## API (solo local, 127.0.0.1:13830)

- `GET /api/health` → `{"ok":true,"agente":"ara1383","porta":13830}`
- `GET /api/demo` → JSON completo de la exploración de la red demo
- `POST /api/explore` → el mismo JSON para tu red enviada

## Pruebas

```sh
make check   # cargo test + diff byte a byte del gráfico + demo + ejemplo + --version
```

Las pruebas cubren la exploración demo, consultas de parentesco, ancestros
comunes, casos de error, lectura del ejemplo, determinismo del gráfico y la
regla trilingüe (diccionarios EN/PT/ES con conjuntos de claves idénticos; los
tres README existen y se enlazan).

## Privacidad

Todo corre en tu máquina: el servidor escucha solo en `127.0.0.1:13830`, no
hay peticiones externas, CDN ni telemetría. Tu red nunca sale del dispositivo.

## Límites honestos

Explorador local y lúdico sobre vínculos que aportas. La influencia cultural
se debate, se entrelaza y aquí se simplifica en un grafo; fechas y vínculos
de la demo son trazos gruesos, no erudición. No sustituye a historiadores ni
a la investigación cultural.

## Licencia

MIT © 2026 allyxzs — ver [LICENSE](LICENSE).
