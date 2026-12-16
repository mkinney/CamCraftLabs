## CamCraftLabs#552 - ncfacts export of knowledge-graph batches 27-35, batch 18

**Decided.** Export the new facts of the 8 controls that already had data and whose facts changed in batches 27 to 35. Six get new lines: `heidenhain-tnc7`, `hurco-winmax`, `mitsubishi-m800`, `mitsubishi-m800-lathe`, `richauto` and `yasnac-lx3`. All their earlier lines stay as they were. The rules are the ones of batches 1-15. Counts per control and per reason are in [`docs/ncfacts-audit/batch-18.md`](../ncfacts-audit/batch-18.md).

**No change.** `sinumerik-828d-mill` and `sinumerik-one` keep their data. Their new facts come from measuring-cycle manuals (see below). The setting-data numbers of the 828D that the review of batch 15 held stay held.

**Clean room.** Three manuals are about measuring cycles only and are dropped whole: TNC7 1358777-24, SINUMERIK 828D A5E52046203B and SINUMERIK ONE A5E48061510B. Also dropped: the measuring-cycle overviews of the other TNC7 manuals, and in the Hurco manual the probing subprograms `P1000` to `P6000`, `G165`, the probing part setup and the variables of the probing results. Kept as control behaviour: `G31`, the skip position variables, the probe select and on/off M codes, and automatic tool length measurement.

**Parameters.** Bare-number subjects that a manual documents as parameters or program numbers are exported: the Hurco macro program numbers 9000 to 9029 and the Mitsubishi lathe numbers 5020, 5040 and 5080. Alarm lists stay held.

**Lint rules.** `hurco-winmax` and `mitsubishi-m800-lathe` now have a second manual with its own modal group table. Without a change, the rules `HURCO-WINMAX-01` and `MITSUBISHI-M800-LATHE-01` would take members from it and still cite the first manual. Both specs now set `same_source = true`, as decided for the 828D in [`539-ncfacts-batch-15.md`](539-ncfacts-batch-15.md). So no rule file changes, and the rule copies in `crates/camcraft-nclint` need no change.

- Dropped: take the new members. The Hurco groups stay the same, so it would add references only. The Mitsubishi lathe group 13 would get `G61`, `G63` and `G64`, and group 01 `G02.6` and `G03.6`, but these come from the M800V manual and the rule cites the M800/M80 manual.
- Open: a rule of its own for the M800V lathe table, with its own page.

**Cost to change.** Each choice is one line in the private decision inputs or in a spec. A new run rewrites the data files and the pinned counts.
