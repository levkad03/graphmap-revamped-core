# graphmap-core

Fast shortest-path routing on the Ukrainian road network, with threat zones that routes must avoid.

A Rust rewrite of the routing core of GraphMap (originally Python + networkx). On the same graph Rust is about 20× faster for plain Dijkstra and about 100× faster with ALT.

## Performance

Ukraine road graph: 57,121 nodes, 129,147 edges. Averages over 50 random pairs:

| | time per query | settled nodes |
|---|---|---|
| networkx Dijkstra (Python) | 42.3 ms | — |
| Dijkstra (Rust) | 2.1 ms | 30,989 |
| ALT, 8 landmarks (Rust) | 0.42 ms | 3,568 |

Other numbers:
- Graph load: ~370 ms (most of it is parsing edge geometry).
- Nearest-node lookup: ~0.5 µs.
- Landmark preprocessing: 67 ms.
- Blocking a Kyiv-sized threat zone (3,207 nodes): ~0.1 ms.

Kharkiv → Lviv detour around Kyiv: ALT 0.76 ms, Dijkstra 3.3 ms. The original Python service took 27 s (Dijkstra) and 44 s (A*) for the same kind of query.

Run the benchmarks yourself:

```sh
cargo run --release --example bench
cargo run --release --example threat_scenario
```

## How it works

- **Graph** (`src/graph.rs`): CSR layout (`first_out` / `head` / `weight`), edge lengths in integer centimetres. Road shapes are stored the same way: offsets per edge into one flat array of points.
- **Dijkstra** (`src/dijkstra.rs`): binary heap with lazy deletion and early exit at the target.
- **ALT** (`src/alt.rs`, `src/landmarks.rs`): A* whose lower bound comes from the triangle inequality on precomputed distances to and from landmarks. Landmarks are chosen with farthest selection.
- **Nearest node** (`src/spatial.rs`): k-d tree over unit-sphere xyz coordinates, so plain Euclidean distance matches great-circle order.
- **Threat zones** (`src/threats.rs`): R-tree over nodes. A bounding-box query comes first, then an exact point-in-polygon test. Blocked nodes go into a bitset that both algorithms skip.

## Layout

```
src/              core library (graphmap-core)
server/           HTTP service (graphmap-server, axum)
examples/         benchmarks
scripts/          graph export from OSM GraphML
tests/            tests; tests/fixtures/tiny is a 6-node graph used in CI
```

## Data

The graph is not in the repository. Export it from an OSMnx GraphML file:

```sh
uv venv
uv pip install osmnx
uv run python scripts/export_graph.py --graph path/to/ukraine_graph.graphml --out data
```

The script keeps the largest strongly connected component, renumbers nodes to `0..n-1` and writes four files:
- `data/nodes.csv`: `idx, osm_id, lat, lon`
- `data/edges.csv`: `u, v, length_cm`
- `data/geometry.csv`: `u, v, points`, the road shape of curved edges as `"lat lon;lat lon;..."` (inner points only). Optional: without it routes are straight lines between nodes.
- `data/cases.csv`: 50 reference routes with networkx distances and timings, used by the tests.

## HTTP service

```sh
cargo run --release -p graphmap-server
```

| variable | default | |
|---|---|---|
| `GRAPHMAP_DATA` | `data` | folder with `nodes.csv` and `edges.csv` |
| `GRAPHMAP_ADDR` | `127.0.0.1:3000` | listen address |
| `GRAPHMAP_CORS_ORIGINS` | `http://localhost:5173` | comma-separated allowed origins |

### Endpoints

- `GET /health` returns `ok`.
- `GET /info` returns `{ "nodes", "edges", "landmarks" }`.
- `POST /route` finds a route through the given points:

```json
{
  "points": [[49.99, 36.23], [49.84, 24.03]],
  "threats": [[[50.6, 30.2], [50.6, 30.8], [50.3, 30.8], [50.3, 30.2]]],
  "algorithm": "alt"
}
```

- `points`: `[lat, lon]` pairs, at least 2 (start, optional waypoints, end).
- `threats`: optional list of polygons, each a list of `[lat, lon]` vertices.
- `algorithm`: `alt` (default) or `dijkstra`.

Response:

```json
{
  "distance_km": 974.77,
  "geometry": { "type": "LineString", "coordinates": [[36.23, 49.99], "..."] },
  "stats": { "settled": 3568, "blocked_nodes": 0, "time_ms": 0.6 }
}
```

`geometry` is GeoJSON, so coordinates are `[lon, lat]`.

### Errors

Errors come back as `{ "error": "<code>", "message": "..." }`:

| code | status | when |
|---|---|---|
| `too_few_points` | 422 | fewer than 2 points |
| `point_off_graph` | 422 | a point is more than 5 km from the nearest road node |
| `point_in_threat` | 422 | a point snaps to a node inside a threat zone |
| `no_route` | 404 | no path between two consecutive points |

## Docker

```sh
docker build -t graphmap-server .
docker run --rm -p 3000:3000 -v "$PWD/data:/data:ro" graphmap-server
```

The graph data is mounted, not baked into the image. On Windows PowerShell use `-v "${PWD}\data:/data:ro"`.

## Tests

```sh
cargo test --workspace                 # unit and endpoint tests on the tiny fixture
cargo test --workspace -- --ignored    # checks against networkx on the real graph (needs data/)
```

CI runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test` on every push.

## Known limitations

- Only nodes inside a threat zone are blocked. An edge that crosses a zone with both ends outside it is still usable.
- Malformed JSON bodies get axum's plain-text error instead of the `{ error, message }` format.
