# Wire EDM machine limits

One file per machine model: the travel of X, Y, Z, U and V and the taper angles, each with the document and printed page it comes from (CamCraftLabs#590). Machine facts, not control facts: what the control accepts is in `data/ncfacts`, and it is often more than the machine can cut.

- Every axis is written: `value` (length of travel), `plus_minus` (travel each way) or `no_source` (what was searched).
- `taper.standard`: the machine as delivered, with the nozzles fitted on delivery, or `taper.standard_no_source`. `taper.other`: angles that need a named `setup` (kit, guides, or a nozzle, even one supplied with the machine). `taper.formula`: the limit by part thickness. `below = true` when the page gives an angle that is not reached ("taper < 10°").
- `taper_word`: how a program gives the taper angle (`robofil-t`, `robofil-a` or `sodick-a`). Left out when no source says it; the [taper check](../../docs/wire-taper-check.md) then says that it cannot check.
- `pdf_page`: the PDF page (from 1), needed when the printed page has no number.
- `[documents]`: title, edition and `kind` (`manual` or `maker-spec`) of each source. No file names or paths.

Reader and checks: `crates/nc-lint/src/wire_limits.rs`. Why here and not in `data/ncfacts`: [docs/decisions/590-wedm-limits-data.md](../../docs/decisions/590-wedm-limits-data.md).
