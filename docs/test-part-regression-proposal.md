# Proposed 2D test-part regression suite

Proposal for CamCraftLabs#662, piece 1. Source: the owner's request in
CamCraftLabs#662 and our existing CamCraft golden-consumer test. No owner's
part, private project, posted program or other CAM product was read to write
this proposal. This document is ready for owner review; no fixture or golden
has been approved, and no regression suite is implemented by this change.

## Review the parts first

The owner selects which of their 2D test parts may be used and identifies
which operations each part is intended to exercise. Before copying anything,
record whether the part may be published under the repository licence. A
private-only part stays outside git and outside public CI artifacts. Its
absence cannot count as a passing regression.

For each approved public part, prepare a review PR containing a minimal
reproducible model or construction recipe, stock dimensions, units, work
origin, setup orientation, tool geometry and operation parameters. Use neutral
case identifiers. Remove personal metadata and machine connection details.
Do not derive fixtures or expectations from Autodesk/HSMWorks/Fusion posts
or their G-code. Use only CamCraft-generated output and independently worked
expectations from the approved geometry and public control facts.

The owner reviews the model and intended operations before any golden counts.
Do not infer ownership permission from the presence of a file on a host.

## Proposed coverage to approve

These are coverage categories, not claims about what the owner's parts contain.
Map the selected parts onto them during review; report gaps explicitly.

| Category | Independent expectation |
|---|---|
| Facing | Top depth, stock coverage and clearance |
| Outside contour | Finished bounds, cut depth, safe entry and exit |
| Pocket | Floor depth, wall position and corner allowance for tool radius |
| Drilling | Hole centres, depths, retract level and tool selection |
| Several operations | Work origin, tool changes and operation ordering |
| Inch and metric posting | Equivalent physical coordinates, feeds and tool sizes |
| Arcs, if used | Direction, plane, endpoints, centre/radius and control acceptance |

Start with the smallest approved subset that covers the actual parts. Missing
categories are visible coverage gaps; do not create a synthetic replacement
and label it an owner's part. Approve controls separately: a golden for one
control supplies no expectation for another.

## Three checks per approved case

1. **Generate:** construct or load the approved model and setup, then generate
   the toolpaths through CamCraft's supported interfaces. Verify operation and
   tool identity, finite coordinates, intended depths and bounds. Any failed
   stage stops the case; retain the failure rather than an old output.
2. **Verify:** compare the generated motion with the independently reviewed
   dimensions and clearance expectations. Set dimensional tolerances per case
   with their reason. Check deliberate faults too: change a depth, move the
   work origin and lower a retract so each applicable check is shown to fail.
   Toolpath self-consistency alone does not establish that the part is right.
3. **Post:** post with the selected CamCraft control configuration and compare
   against its approved text golden. Also check the output against applicable
   control facts. The checker from CamCraftLabs#663 can supplement this stage
   after review; it is not a prerequisite for the first proposal.

Every golden is reviewed by the owner, with a separate contributor reviewing
the implementation. Record the reviewed commit and the exact fixture and
golden content hashes so approval cannot drift to different content. Approval
records use public account identifiers only with permission; no private
contact information belongs in a fixture.

The implementation must define an owner-controlled approval mechanism before
any golden counts. Agents share the owner's GitHub account, so a comment,
review or commit under that account alone is not evidence of human approval.
The future approval-record PR must specify how approval is authenticated,
bound to these hashes and invalidated when content changes. Until that
mechanism is reviewed and established, approval remains absent.

Keep posted text exact by default. Any normalization must be enumerated and
reviewed: only nonsemantic metadata such as a build timestamp may be removed.
Never normalize numbers, tool identifiers, units, coordinate modes, feeds,
operation ordering or control codes. A changed golden is a reviewable diff,
never an automatic fix for a failing test. Compare two fresh generations to
detect nondeterminism before requesting approval.

## Results and failure handling

The runner must identify case, control, source commit and failing stage, with
expected and actual values and the relevant operation or program line. Public
CI may upload only approved public inputs and their outputs. A private local
run requires separate authorization before any artifact is published.

Required CI fails on a missing approved fixture, missing golden, absent
approval, generation error, unsupported required check, checker crash or
mismatch. Optional local runs may report a missing private case as skipped;
the report must distinguish skipped from passed and list executed cases.
An empty selection fails. A green result certifies only the enumerated
regressions, not machine safety or readiness to run a program on a machine.

The GPL/LGPL boundary stays external: any optional LinuxCNC rs274 or CAMotics
cross-check runs as a separate program inside its own container. Do not link
or vendor it into the CamCraft test crates. A required external check that
cannot run fails its lane; it cannot silently disappear from coverage.

## Fold-in plan

Proposed target: CamCraft app integration tests alongside its existing
`crates/app/tests/golden/nc` goldens, subject to the maintainer confirming the
layout after migration. Reuse its generation and posting entry points rather
than introducing a second CAM engine. The Labs consumer at
`crates/camcraft-nclint/tests/goldens.rs` demonstrates required-fixture failure
and a seeded post fault; it does not generate or verify these proposed parts.

No new dependency is proposed. Prefer CamCraft's existing test utilities.
The implementation PR must name and justify any dependency it actually needs.
Run CamCraft's own AGENTS.md gates, Rust 2024/MSRV 1.95 checks, formatting,
clippy with warnings denied, and tests. Keep modules below 400 lines and give
each a provenance line. Pin the Labs source commit in the fold-in PR and
rename its critical decision record to the CamCraft issue number.

Draft CamCraft issue (not filed while work is held):

> **Add approved 2D test-part generate/verify/post regressions**
>
> Fold in piece 1 of mkinney/CamCraftLabs#662 after the migration. Use the
> owner-approved public parts and goldens; preserve the approval hashes and
> independent dimensional expectations. Add generation, verification and
> per-control posting checks to app integration tests. Required CI must fail
> on missing cases and mismatches. Show that seeded depth, origin and retract
> faults fail, and that two fresh generations agree. Each golden needs owner
> review before it counts. Name dependencies for maintainer approval.

## What remains on CamCraftLabs#662

Owner selection and publication approval of the parts, review of independent
expectations and each golden, implementation and demonstrated fault detection,
and the normal CamCraft issue/PR after the migration. The post-checker,
translation and handbook pieces remain tracked by CamCraftLabs#662. This
proposal closes none of those obligations.
