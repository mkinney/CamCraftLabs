# offset-check

[All tools](../../README.md#utilities)

Offsets a region by the tool radius plus the stock to leave with two references, Clipper2 (`clipper2-rust`) and `i_overlay`, and compares the result with a candidate path: Hausdorff distance, missing or extra loops, wrong loop direction. Arcs are sampled on the true arc. It runs ten generated hard cases (thin slots, islands near walls, a self-touching loop, very small arcs, an offset larger than the feature), every operation of the seven `2d/*` catalog cases of CamCraft (read only), the two sketch fixtures `sketch_chamfer_c274_*`, and three seeded faults that must be caught. An operation that makes no offset path (a drill, a facing pass, a thread helix) is listed as "not an offset", with the reason. Each case is compared in one of four ways: closed loops per Z level, every cutting move on the reference (contour tabs), moves on the rings of an offset-ring finish, or every move inside the offset region (adaptive and trochoidal passes). A difference gets numbers and an SVG picture; it is a finding for review and is not filed on CamCraft without the owner's OK. The result is also written in the shared `findings` form (`findings.json`, `findings.md` in the output directory).

```sh
cargo run --release -p offset-check -- run --cases lane/offset-check.toml --catalog <camcraft>/examples/catalog --out offset-check-out
```

Nothing of CamCraftLabs#24 remains. Limits: a sketch is read for lines only (an arc is an error), and the rough passes of an adaptive pocket are checked to stay inside the offset region, not to touch it. The workflow is [`nightly.yml`](../../.github/workflows/nightly.yml) (the `offset_check` job; CamCraftLabs#860 folded it from `offset-check-lane.yml`). Decisions: [docs/decisions/24-offset-check.md](../decisions/24-offset-check.md), [docs/decisions/24-offset-check-pockets.md](../decisions/24-offset-check-pockets.md), [docs/decisions/24-offset-check-catalog.md](../decisions/24-offset-check-catalog.md).
