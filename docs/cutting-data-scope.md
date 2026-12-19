# Cutting data: implementation scope for CamCraftLabs#662, piece 6

Status: proposal for review. This is the scoping deliverable, not a cutting-data
calculator or approval to run a machine. No handbook range has been transcribed
or verified for this proposal. Implementation and source selection remain open.

## Existing building blocks

- [Formula records](../data/formulas/formulas.jsonl), record
  `spindle-speed-feed`, separate surface speed, diameter, spindle speed, tooth
  feed, flute count and table feed. Their citations are existing repository
  metadata; this proposal does not verify the cited pages.
- [The formula library](../crates/formulas/src/lib.rs) implements the relations.
- [Project input checks](../crates/camcraft-audit/src/speeds.rs) detect absent or
  invalid inputs. They do not compare a selected speed with a material table.
- [The earlier decision](decisions/19-audit-project-feeds-speeds.md) explicitly
  defers range checks until sourced tool/material data exists.

The missing product is a calculation with an applicable, traceable cutting-data
row. A formula citation alone does not justify the selected speed or chip load.

## First usable version

Provide a Labs CLI and a plain Rust library for peripheral milling with a
constant-diameter, fluted end mill. Accept a selected source row, cutter diameter,
flute count and the user's chosen speed and chip load within that row's ranges.
Return rpm and feed, the selected inputs, units, row identifier and source/page.
Do not choose a range midpoint silently. Return an explicit unsupported result
when no verified row applies.

The first release requires at least one fully verified handbook row and an
end-to-end documented invocation using it. The exact material, hardness, tool
substrate/coating and operation are selected from the available allowed source,
not invented here. Do not widen a narrow grade into a material family.

Initial exclusions: turning, drilling, ball/taper tools, interrupted cutting,
chip-thinning compensation, power/torque predictions and automatic edits to
CamCraft tool or operation data. A source row that needs one of those models is
unsupported in this version. Existing formula calculators continue to be useful
without implying a recommendation from a handbook.

## Source intake and proposed record contract

Before implementation, review this contract in the same PR as the first data.
No serialized format is established by this proposal.

Each row must carry:

| Field group | Required content |
|---|---|
| Identity | Stable row id and record-format version |
| Material | Exact source designation, condition and hardness bounds/unit where given |
| Tool | Substrate, coating, geometry and diameter interval; unknown is explicit |
| Operation | Milling mode, engagement/depth conditions and coolant conditions |
| Values | Surface-speed interval in m/min and tooth-feed interval in mm/tooth |
| Evidence | Title, author/publisher, edition/year, printed page and table/row locator; PDF page separately if relevant |
| Verification | Which values and applicability conditions were read and independently checked, and which repository revision was checked |
| Qualifications | Exceptions and limits rewritten in our own words; no copied prose |

Missing applicability information is not a wildcard. If the source has no
chip-load recommendation, do not combine its surface speed with a chip load
from a different condition unless the combination is independently supported
and reviewed. Store ranges as ranges. Do not interpolate across grades,
hardness bands or diameter bands without a separately reviewed method.

Read allowed handbooks directly. Record only required numeric facts and our
own explanations; commit no scans, manual text, private library paths or private
tool data. Check redistribution rights before publishing a table-sized extract;
clean-room permission to consult a book is not blanket permission to reproduce
its database. Block publication if that permission remains unresolved.

Unread leads stay in planning documentation, outside the runtime dataset. A
reviewer checks every released row against its cited page and confirms the
applicability, units and range endpoints. A GitHub account shared by agents is
not evidence of owner approval: any approval specifically reserved for the
owner must come from an explicit owner instruction, not an agent-authored
comment under that account.

## Calculation and machine limits

Use the existing relations `n = 1000 Vc / (pi D)` and `vf = fz z n` in canonical
metric units. Validate finite, positive values and an integral flute count of at
least one. Reject out-of-row inputs, missing conditions, overlapping ambiguous
rows, inverted intervals and nonfinite intermediate/results with clear errors.
Unit conversion must occur once at the input boundary and preserve units in
the output. No inference from a number's magnitude.

Machine limits are optional explicit inputs, not handbook facts. Show the
unconstrained calculation and flag an exceeded limit; do not silently clamp
rpm or feed. A user who changes rpm must receive a recomputed feed that retains
the chosen tooth feed. Rounding for a control is a separate reviewed step.
Do not emit G-code or treat a calculation as a collision, rigidity or workholding
check.

## Acceptance evidence

Implementation is ready for review when all of these are demonstrated:

1. One verified, redistributable source row can be selected in the CLI and its
   result shows both the formula citation and the row's page/conditions.
2. An independent hand calculation agrees with the CLI. Synthetic test inputs
   `Vc = pi * 10 m/min`, `D = 10 mm`, `fz = 0.05 mm/tooth`, `z = 4` give
   `n = 1000 rev/min`, `vf = 200 mm/min`. These are arithmetic test values,
   not a cutting recommendation.
3. Doubling diameter halves rpm at fixed surface speed; doubling flute count
   doubles feed at fixed rpm/tooth feed. Metric and explicitly converted inch
   inputs give the same physical result within documented tolerance.
4. Endpoint tests pin inclusive source bounds. NaN, infinity, zero/negative
   values, fractional flute counts, unsupported conditions, ambiguous matches
   and arithmetic overflow return errors. Missing/unverified source rows fail.
5. An rpm/feed limit breach remains visible. Changing rpm recomputes feed;
   no result quietly passes a machine limit by rounding or clamping.
6. Seeded wrong-unit, wrong-page/row, missing-condition and feed-factor faults
   are caught by validation or independent tests. Formula identity tests alone
   are insufficient evidence that the selected handbook values are correct.
7. Rust 2024/MSRV 1.95, formatting, Clippy with warnings denied and tests pass;
   every module has provenance and stays under 400 lines. Include a runnable
   command and its expected output in the user guide.

## Fold-in plan and draft CamCraft issue

Proposed target: CamCraft `crates/tools`, alongside the cutting calculations
named by the formula record. Confirm the current API and AGENTS.md at fold-in;
this proposal has not inspected CamCraft's current checkout. Keep Labs' CLI as
an adapter and the calculation/data validation independent of Labs reporting.

No new dependency is proposed. A first implementation may use the workspace's
existing `serde`, `serde_json` and `thiserror` for records and errors; name and
justify each in its PR. Port the small calculation using the target's existing
math/error conventions rather than requiring a dependency on all Labs formulas.
CamCraft's maintainer decides data placement, dependency acceptance and whether
any data-driven suggestion enters its UI after migration.

Draft issue title: **Sourced milling cutting-data calculation from CamCraftLabs#662**.

Draft body: Fold in the reviewed calculation and verified source rows from a
pinned Labs commit after the migration. Preserve applicability refusal, source
and formula citations, units, explicit machine-limit reporting and independent
acceptance cases above. Review CamCraft's integration API, storage format and
source redistribution evidence before copying. Link CamCraftLabs#662 and its
implementation PR; run CamCraft's own gates. Do not change existing saved tool
values or emit machine output as part of this fold-in.

Remaining on CamCraftLabs#662 piece 6: select/read/check the source, settle the
record contract, implement and demonstrate the usable CLI/library, then obtain
CamCraft maintainer acceptance. This proposal closes none of those steps.
