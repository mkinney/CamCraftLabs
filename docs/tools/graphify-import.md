# graphify-import

[All tools](../../README.md#utilities)

Reads the `graph.json` of a local `graphify-out/` folder (refuses a bad one with a clear error) and links ncfacts to code nodes that name the same G or M code. The graph is local input only and is never committed. Usage and limits are in `docs/graphify-import.md`.

```sh
cargo run -p graphify-import -- check <graphify-out>
cargo run -p graphify-import -- link --graph <graphify-out> --facts data/ncfacts [--control haas-ngc-mill]
cargo run -p graphify-import -- emits G83 --graph <graphify-out> --facts data/ncfacts   # which code names this fact
cargo run -p graphify-import -- touches <node-id|label> --graph <graphify-out> --facts data/ncfacts   # which facts this node names
cargo run -p graphify-import -- kb --graph <graphify-out> --kb <kb-dir>   # which code nodes the documents of a local kb name
```
