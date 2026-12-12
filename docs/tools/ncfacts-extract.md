# ncfacts-extract

[All tools](../../README.md#utilities)

`ncfacts-extract intake`, `extract`, `verify` and `audit` turn your own manual into `ncfacts`. The manual stays on your computer. You can use a hosted model API with your own key, or a local model server. Only facts are shared, never pages. It needs Python 3.10 and `pdftotext`. Run it from `tools/ncfacts-extract` with `python3 -m ncfacts_extract <command>`; usage is in [`tools/ncfacts-extract/README.md`](../../tools/ncfacts-extract/README.md). State: part 1 (the pipeline and the CLI) is merged; part 2 (CamCraftLabs#6) makes the output `ncfacts` v0, which `crates/ncfacts` loads and merges with `data/ncfacts`, and records a run on the public GRBL v1.1 wiki.
