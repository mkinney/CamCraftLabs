---
issue: 174
summary: "settling the 770MX runs: a real record's `difference` must cite a printed page; the peck gap is compared through `RunRecord::measurement_differences` (`checks = \"cycles.peck_clearance\"`, from [99-run-record-prefix-and-gap.md](99-run-record-prefix-and-gap.md)), and a record of program 08 or 09 with no such measurement is open (pockets not compared); `nc-sim settle` lists each record as agrees, explained or open plus the programs with no real record, and exits 0 only when all are settled"
---

## CamCraftLabs#174 - settling the 770MX runs against nc-sim

Critical: it decides when a run that differs from the simulator counts as settled (a check
that could pass a bad comparison), and it changes the run record format of
[99-770mx-run-set.md](99-770mx-run-set.md), which other work reads.

**Decided.**

- A real record (`sample = false`) whose `difference` is not empty must name a printed
  page (`p. N` or `pp. N`); the record reader refuses it otherwise. CamCraftLabs#174 asks
  for a difference "explained with a cited fact", and AGENTS.md cites a fact with its
  manual and page. Sample records are exempt; they show the format only.
- The record format, `resolution` on each measurement, and the peck-gap comparison are
  those of [99-run-record-prefix-and-gap.md](99-run-record-prefix-and-gap.md) (on `main`
  first): a measurement with `checks = "cycles.peck_clearance"` is compared by
  `RunRecord::measurement_differences`, off by more than its own `resolution` is a
  difference, and the reader refuses a checked length in a unit other than `in` or `mm`.
  `settle` uses that comparison; it has no second one. (This PR first keyed the gap on
  the measurement names `G73 peck gap` / `G83 re-entry gap`; that was dropped when main
  merged in, so there is one convention.)
- What this PR adds on top: a record of program 08 or 09 with no measurement that checks
  `cycles.peck_clearance` is open. Without this rule, a run of 08 or 09 that leaves out the
  gap would agree, and the gap would never be compared.
- The pocket measurements of programs 10 and 11 are not compared: nc-sim does not model
  the cut part.
- `nc-sim settle` (module `settle`) shows every record as agrees, explained or open, and
  lists the programs with no real record. It exits 0 only when every program of the set
  has a real record and none is open. `tests/run_records.rs` fails on an open record on
  file.

**Why.** Before this, any text in `difference` passed, and the gap measurements of 08 and
09 were never compared with anything. With no way to see which programs still lacked a
real record, done-means 3 ("the run-record test passes on the real records") passed with no
real records.

**Dropped.**

- A fixed tolerance for the peck gap: no source gives one; the instrument's resolution
  does.
- A test that fails while any program lacks a real record: it would turn `main` red
  until the owner's runs. The `settle` command shows it instead, with exit 1.
- Matching a citation against the ncfacts or the manual values file: a difference may rest
  on a page that no file here holds yet. The reviewer checks the page.

**Cost to change.** To loosen the page rule, change `run_record::cites_a_page` and its
test. The programs that must carry a peck gap are `settle::GAP_PROGRAMS`.
