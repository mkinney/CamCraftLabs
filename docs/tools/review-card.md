# review-card and review-tui

[All tools](../../README.md#utilities)

`review-card` makes an evidence card for one CamCraft PR head: which machine outputs changed, a risk class, the checks and the reviews. `review-tui` is a terminal UI over the cards, for the maintainer's merge decisions. Sign, hold and ask are dry runs: nothing is sent. Toolpath view: before/after plots of the changed programs, as inline PNG images in kitty, WezTerm and iTerm2 (CamCraftLabs#182) and as block characters elsewhere; CamCraft's own render pairs are in the card (CamCraftLabs#183) and placed inline in the `v` view (CamCraftLabs#135). The queue reads the maintainer digest rules (CamCraftLabs#180) and the card runs cl-check (CamCraftLabs#181). The real-run set holds its first recorded card (CamCraftLabs#184). What remains is the look in kitty, WezTerm and iTerm2 by a person; the escape bytes are pinned by tests. Steps to build a card: [docs/review-tui.md](../review-tui.md).

```sh
cargo run --release -p review-card -- show <card dir>
cargo run --release -p review-tui -- cards      # cards/ holds the built cards
```
