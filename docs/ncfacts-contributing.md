# Contributing facts: machine-confirmed results

How a machine owner adds a `machine-confirmed` fact to `data/ncfacts/` (CamCraftLabs#2, scope 5). A `machine-confirmed` claim is one a test program or a real cut on a named control and version confirmed. It is the strongest trust level; `page-checked` and `independent-extraction-agrees` come from reading manuals (the format is in [`ncfacts.md`](ncfacts.md)).

## What you need

- The control: its id in `data/ncfacts/` (for example `tormach-pathpilot`) and the software or firmware version you ran (for example `PathPilot 2.9.5`).
- The test program: small, self-contained and safe to publish. The longer it is, the better it belongs in your pull-request description; the fact line stays short.
- The observed result: what the machine did, in your own words. A measurement helps the review.

## Steps

1. Find the fact: its key is (control, subject, qualifier, predicate). A new claim adds a line to `data/ncfacts/<control>.jsonl`; the file stays sorted (the loader checks the order).
2. Write the claim as usual: `source` is the public manual that states the behaviour (title and part number) and its `pdf_page`; `object` is the value; `note` is one sentence **in your own words** (AGENTS.md: no text copied from a manual, no private data — no hostnames, paths or personal data).
3. Raise the trust: `"trust":"machine-confirmed"`, and say in the `note` which control and version you ran, on what date, and what you observed. `extractor` is you (the name or handle the maintainer knows); `extracted_at` is the date.
4. In the pull request, include the test program, the observed result, the control and version, and how to reproduce it. Someone who did not write it reviews the PR.
5. CI runs the loader over the data (`cargo test -p ncfacts`); a malformed line fails there.

## Example

An example line — replace it with your own machine, version and observation. The loader accepts it: `crates/ncfacts/tests/contributing.rs` loads this block.

```json
{"control":"tormach-pathpilot","subject":"G73","qualifier":"","predicate":"peck_retract","object":"retracts by a small clearance between pecks","note":"Example, replace with your own run: the owner ran a G73 pocket program on a Tormach 770MX, PathPilot 2.9.5, on 2026-12-01, and observed the tool retract clear of the hole between pecks.","source":"Tormach Knowledge Base: Supported CNC G-Codes Reference for PathPilot","pdf_page":4,"extractor":"owner-handle","trust":"machine-confirmed","extracted_at":"2026-12-01"}
```

## What machine-confirmed does not cover

- Claims about a value no public manual states (for example a machine's own travel): those are machine facts, not control facts; they belong in a machine file such as `machines/tormach-770mx.toml`, not in `data/ncfacts/`.
- Facts whose only source is probing-macro code, a measuring-cycle manual or another vendor's post or output: they are not exported at all (the clean-room rules of AGENTS.md; the CI denylist is `crates/ncfacts/tests/denylist.rs`).
