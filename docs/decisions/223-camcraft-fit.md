---
issue: 223
summary: "machinability into CamCraft: recommendation is the outside program first - CamCraft runs it as an external MCP server (`externalMcpServers`, NeoTech/Camcraft#3812), an advisory check at import or setup, never a gate before toolpaths; a fold-in as a CamCraft crate on the existing fold-in pattern is the later native option; a published-crate dependency is dropped (unpublishable as it stands); the material vocabulary and the fold-in questions are the CamCraft maintainer's"
---

## CamCraftLabs#223 - incorporating the machinability checks into CamCraft

Evaluation only (CamCraftLabs#223): no CamCraft pull request comes from this issue. Facts
about CamCraft were read on its `main` at `e53f0e647` (2026-12-10), through
`git show upstream/main:<path>`; its rules are its own `AGENTS.md` and `docs/process/code.md`.

**Decided.** Recommended: go ahead through option (c), the outside program. CamCraft already
runs opt-in external stdio MCP servers (`externalMcpServers` in its prefs; the client is on
its main, merged through [NeoTech/Camcraft#5164](https://github.com/NeoTech/Camcraft/pull/5164),
for the open issue NeoTech/Camcraft#3812), and machinability ships a tested MCP server
(`machinability mcp`: `analyze_part`, `render_findings`, `apply_fix`, `list_machines`).
Starting that way needs no CamCraft code change - one settings entry - but it first needs a
Labs change, which this decision carries: CamCraft's external client asks protocol revision
2025-06-18 and closes a server that answers any other (`crates/app/src/mcp/external_client.rs`
at `e53f0e647`), while the machinability server answered the constant 2024-11-05. The server
now answers the revision the client asks for when it speaks it, and 2025-06-18 otherwise; a
test pins that handshake (`crates/machinability/tests/mcp.rs`). The checks are design advice,
so they belong where the designer is - a check when a model is imported or a setup is made,
or an MCP tool an agent calls - and never as a gate before toolpaths. Option (c) delivers the
tool half of that now, and only in CamCraft's AI chat, and only when the person enables and
trusts the entry (`enabled` is off until set; CamCraft stores a `trusted_hash`): the import
or setup time check would need CamCraft code and is a later step (question 4), not part of
(c). If the maintainer later wants the checks native, option (b), folding the code into a
CamCraft crate on the existing fold-in pattern, is the way; option (a), a crate dependency,
is dropped. The proposal issue [NeoTech/Camcraft#6513](https://github.com/NeoTech/Camcraft/issues/6513)
carries this recommendation.

**Why.**

- *What machinability is today.* The `machinability` crate (about 5,500 lines) depends only
  on the Labs `findings` crate, `serde` and `serde_json`; the geometry queries are our own
  ray casting, with no third-party geometry dependency. The rule data is embedded with
  `include_str!` from `data/machinability/` (rules, materials, machines, threads); every rule
  cites a public source. STEP goes through the OpenCascade (LGPL) reader container and
  SolidCraft designs through `solidcraft-cli`, both run as outside programs, never linked.
  Front ends: the CLI, the MCP server, the web page (`machinability-web`) and the SolidCraft
  plugin (`machinability-plugin`, released from `mkinney/solidcraft-machinability` under
  CamCraftLabs#222).
- *Where it fits (question 1).* Machinability rates a part before CAM starts (CamCraftLabs#33:
  the designer, not the CAM operator, is the user). CamCraft's own checks act after toolpaths
  exist. So the fit is an advisory check at import or setup time, shown as findings, and an
  MCP tool for agents - which also matches CamCraft's rule that a command ships with an MCP
  tool. It is not a step before toolpaths: its findings are advice about the design
  (impossible / hard / costly / note), while CamCraft's gate before output is its own
  collision and gouge checking (Prime Directive).
- *The three ways in (question 2).*

  | | (a) crate dependency | (b) code moves into a CamCraft crate | (c) outside program (CLI or MCP) |
  |---|---|---|---|
  | Work | High: the crate is not published; `include_str!` reaches outside the crate root, so `cargo package` refuses it; the path dependency on `findings` (also unpublished) does not resolve from a git dependency. Data must move inside the crate and `findings` be published or inlined first | Medium: the fold-in pattern exists (`camcraft-ncfacts`, `camcraft-nclint`, `camcraft-clcheck`, `docs/fold-in.md`, a nightly job against CamCraft `main`). Needs the crate copy, a `findings` decision, the data moved into the crate, input adapted to CamCraft's own model data, and a dependency decision entry | None in CamCraft: register the server under `externalMcpServers` (NeoTech/Camcraft#3812), or run the CLI as an outside program. Labs: the server must answer the protocol revision CamCraft's client accepts, 2025-06-18 - fixed with this decision and pinned by a test |
  | Risk | CamCraft's build couples to Labs' release pace; two sources of truth for the rules while the transition runs | Rules and data could diverge after the move; CamCraftLabs#224 retires machinability from Labs in the same move (its **Cost to change.** in [224-machinability-home.md](224-machinability-home.md)), which bounds the divergence | Users must install a Labs build; STEP input needs the OpenCascade container, as it does in Labs today |
  | Licence | Apache-2.0 on both sides: fine | Apache-2.0: fine; the LGPL reader stays an outside container either way | No mixing at all |
  | Build time | Negligible (serde only) | Negligible (serde only) | None |
  | Maintains | Labs; CamCraft pins versions | CamCraft owns it from the fold-in | Labs ships; CamCraft is unaffected |

- *Fit with CamCraft's rules (question 3).* Clean room: every rule in `data/machinability/rules.json`
  cites a public source with a page (for example Bralla, *Design for Manufacturability
  Handbook*), the material ratings come from Bralla's Table 1.4.14 and the cited web sources,
  and every module carries its one-line provenance comment - the Clean-Room Protocol's own
  requirements. Panic paths: Labs forbids `unwrap`, `expect` and `panic!` outside tests and
  returns errors with clear messages, the same law as CamCraft's Prime Directive coding
  rules. The Prime Directive itself: nothing here changes a toolpath or an output; a finding
  is advice, and `apply_fix` edits the *design* only as an explicit, undoable, read-back-
  checked step (CamCraftLabs#264), which in CamCraft would have to stay an explicit undoable
  command, never automatic. Dependency rules: no new third-party dependency (`serde` and
  `serde_json` are already CamCraft workspace dependencies); a new `camcraft-*` crate edge
  needs a decision entry in CamCraft's rules, which applies only to (b). Edition 2024 and
  MSRV 1.95 already match.
- *Overlap with what CamCraft has (question 4).* Hole detection: CamCraft's
  `operation::detect_holes` (the Detect holes rule, over MCP since NeoTech/Camcraft#312) lists holes to build
  Drill, Bore and Thread operations; it does not judge them, while machinability judges them
  (depth/diameter, flat bottoms, holes starting on a slanted face) - complementary, they
  cannot disagree. Stock and travel: CamCraft checks stock fit and the machine's stated
  travel (`machine::AxisLimits`, the fixture travel box); machinability's stock and travel
  findings read settings, not a machine file, so they are a pre-CAM estimate and CamCraft
  stays the authority once a machine is chosen. Tool reach: CamCraft's collision and gouge
  checks run on toolpaths after CAM; machinability's reachability runs on the design before
  CAM; no shared mechanism, no duplicate verdict.
- *Material (question 5).* CamCraft's `WorkMaterial` (camcraft-tools) is a closed enum with
  an ISO group letter and cutting data (kc11, mc). Machinability's `materials.json` is open
  data: an id, the ISO group (P, M, N, S, plastic), a machinability rating in percent of
  B1112 steel, and wall and hole factors. The mapping is a CamCraft variant to a material
  id, and the ISO groups do not line up row for row: CamCraft's table carries K
  (`GreyCastIron`) and O (`Plastics`, Acrylic, Hdpe and the four wood rows), while
  machinability's 19 materials carry only P, M, N, S and `plastic` - so K has no counterpart
  (the data has no cast iron), CamCraft has no S row (machinability's S materials are
  titanium and nickel alloys), and CamCraft's O rows map to `plastic` at best, its wood
  rows to nothing. Keeping the check outside means its material data stays its own and
  CamCraft's tools crate is untouched; a fold-in would have to settle who owns that
  vocabulary (a maintainer decision below).

**Dropped.**

- (a) a published-crate dependency: packaging is blocked as the crate stands (data included
  from outside the crate root; the unpublished `findings` path dependency), and a git
  dependency would pull the Labs workspace layout into CamCraft's build for no gain over (b).
- A native UI panel or an import-time check as the first step: that needs CamCraft code and
  the material and machine mapping settled before a single finding is proven; the MCP route
  gives the same findings with no CamCraft change beyond that one settings entry, and
  CamCraft's own rule is that commands ship with MCP tools.
- A gate before toolpaths: machinability scores design easiness, not output safety; gating
  toolpaths on it would mix the two and overstep the Prime Directive's scope (correct
  output, or a visible refusal).

**What the CamCraft maintainer must decide.**

1. Whether the external MCP server is the accepted first integration (one `externalMcpServers`
   entry), or the fold-in (b) must land first.
2. If the fold-in comes: whether `findings` moves with the crate or findings map to
   CamCraft's own form, and where the rule data lives (inside the crate, or assets with a
   user path).
3. Who owns the material vocabulary: CamCraft's `WorkMaterial` enum extended with the
   machinability data, or the material data kept with the check.
4. Whether a CamCraft command and panel that show the findings (advisory, undoable, never a
   silent change) should follow - a later step, not a precondition.

**Cost to change.** The recommendation is reversible at no cost on the CamCraft side: the
external server needs no CamCraft change, so stepping away from it is removing one settings
entry; the handshake fix stays with the Labs server and serves any MCP client, CamCraft or
not. Choosing (b) later uses the existing fold-in pattern and its CI job; the cost is the
crate copy plus the `findings` decision. Choosing (a) later would first need the data
inside the crate and `findings` published or inlined.
