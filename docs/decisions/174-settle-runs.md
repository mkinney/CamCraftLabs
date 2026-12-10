## CamCraftLabs#174 - settling the 770MX runs against nc-sim

Critical: it decides when a run that differs from the simulator counts as settled (a check
that could pass a bad comparison), and it changes the run record format of
[99-770mx-run-set.md](99-770mx-run-set.md), which other work reads.

**Decided.**

- A real record (`sample = false`) whose `difference` is not empty must name a printed
  page (`p. N` or `pp. N`); the record reader refuses it otherwise. CamCraftLabs#174 asks
  for a difference "explained with a cited fact", and AGENTS.md cites a fact with its
  manual and page. Sample records are exempt; they show the format only.
- Each `[[measurement]]` needs `resolution`, the smallest step the instrument reads, above
  zero. CamCraftLabs#173 step 7 asks for the instrument and its resolution.
- The measured peck gap (`G73 peck gap` of program 08, `G83 re-entry gap` of program 09)
  is compared with `cycles.peck_clearance` of the machine file. It differs when it is off
  by more than its own `resolution`. `in` and `mm` are read (25.4 mm to the inch); any
  other unit is open. The record supplies the tolerance, so no number is chosen here.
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

**Cost to change.** `resolution` is a required field. A record written before this needs
the one line, and only the sample record exists today. To loosen the page rule, change
`run_record::cites_a_page` and its test.
