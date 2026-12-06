# Velocity council brief: an AI-agent-built open-source CAM project

You are one of several AI models asked this independently. You cannot browse; everything you need is here. Answer from this brief and your own engineering judgment. Be concrete, use the numbers, and disagree with the current process or the planned work wherever you think it is wrong. An honest "this will not help" is worth more than a polite list.

## 1. The project

The project is a public, open-source, clean-room CAM system written in Rust (ECS core, immediate-mode desktop UI). It turns 3D models into NC programs (G-code) for CNC mills, lathes, EDM, sheet cutters and multi-axis machines. About 14 crates (motion, pathkernel, sim, post, gcode, cl, ui, app, ...), about 30 post processors, a headless MCP server that agents drive, and a desktop UI. It is safety-relevant: a wrong toolpath or a wrong G-code word can break a tool, a part or a machine.

It is built by a swarm of AI coding agents (several vendors' models, on several accounts and machines) plus **one human maintainer**. A second trusted human may also merge certain outside PRs. Outside contributors (often also running agents) send PRs from forks. The agents coordinate through a small message broker: typed orders, issue leases, review slots, one merge lease and queues.

## 2. The process (summary of the project's rules)

Priority order when aims conflict: (1) safe and clean, (2) true records on GitHub, (3) steady flow, (4) few interruptions for the maintainer, (5) low cost.

- **Prime Directive: never crash, never gouge.** Output is correct or visibly refused with a diagnostic. No `unwrap/expect/panic` outside tests. An unsafe result from a collision check or simulation blocks the post.
- **Clean room.** Algorithms come from published literature only; nothing is copied from the commercial product it imitates.
- **No self-made rules.** Agents cannot change process files. Process changes are marked PRs reviewed by another agent; any loosened rule needs the maintainer's confirmation.
- **Flow of one issue:** claim (label + lease) → worktree from latest main → **repro first** (show the bug on main) → fix with a **pinning test** → **quick gate** (fast tests of touched crates) → **draft PR** with a record body (agent line, changelog line, gates table with the head sha, "not exercised" list, decision file for choices taken unattended) → ready → **independent counted review** by an agent that did not write it (one review; **two** for P1 and safety-path PRs) → label `merge-ready` → **merge by a merger agent** (one merge lease, batches of at most four, merge order planned by a tool to minimize refreshes) → **post-merge gate** on a self-hosted runner. A red main stops all merges except its fix.
- **A review counts only for the head it reviewed.** When main moves and the branch is refreshed (main merged in), the new head needs a delta review before it can merge.
- **The maintainer's word** (a `Maintainer:` line on the PR) is needed for: safety-floor PRs (a change to stock simulation, a collision or gouge check, or posted G-code), P1 PRs, breaking PRs, CI/scripts/new-dependency changes, most outside PRs, and any loosened rule. Agents ask once and continue other work; they never block on the maintainer. Ordinary outside PRs (fix/perf/refactor/feat/docs from non-collaborators) can only be merged by the two humans, by hand.

## 3. The data (last 200 merged PRs, a 70.8-hour window, measured read-only)

### 3.1 Throughput
Merged PRs per day over the last two weeks: 31*, 79, 62, 58, 105, 100, 44, 59, 119, 37, 66, 61, 66, 86, 27* (* partial days). **Median about 65/day, flat, no upward trend**, with spikes to 100–119 on days that clear a backlog. The goal of this council: **about 130/day without lowering safety.**

### 3.2 Time per stage (hours)

| Stage | n | median | p90 |
|---|---:|---:|---:|
| issue open → claim | 139 | 3.3 | 202 |
| claim → draft PR | 139 | 1.4 | 32.5 |
| draft PR → ready | 200 | 0.7 | 19.5 |
| ready → first review | 186 | 0.9 | 8.7 |
| first review → clean review | 87 | 0.4 | 13.8 |
| clean review → merge-ready | 61 | 0.0 | 2.9 |
| **merge-ready → merge** | 188 | **2.0** | **12.9** |
| merge → post-merge green | 200 | 0.4 | 0.65 |
| **draft PR → merge** | 200 | **9.1** | **48.7** |
| issue open → merge | 142 | 23.7 | 270 |

| Draft PR → merge, by group | n | median | p90 |
|---|---:|---:|---:|
| Collaborator (agent-fleet) PRs | 133 | 6.1 | 21.9 |
| Outside PRs | 67 | 26.4 | 77.1 |
| Normal level | 85 | 4.1 | 17.6 |
| Safety floor | 115 | 14.8 | 69.4 |
| No `Maintainer:` line | 92 | 5.8 | 26.9 |
| With a `Maintainer:` line | 108 | 14.4 | 58.0 |

Merge-ready → merge: outside PRs median 6.7 h (p90 21.2 h); collaborator PRs 1.0 h (p90 4.0 h).

### 3.3 Reviews and refreshes (per merged PR)

| Measure | mean | median | p90 | max |
|---|---:|---:|---:|---:|
| Counted reviews | 2.31 | 2 | 5 | 9 |
| Distinct heads reviewed | 1.52 | 1 | 3 | 6 |
| Re-reviews (reviews − 1) | 1.36 | 1 | 4 | 8 |
| Refresh merges of main into the branch | 0.98 | 0 | 3 | 12 |
| Reviews with findings | 0.10 | 0 | 0 | 3 |
| `needs-rework` sets | 0.30 | 0 | 1 | 3 |
| `conflicts` sets | 0.29 | 0 | 1 | 4 |

462 reviews for 200 merges; **only about 10% of reviews raise findings**. 196 refreshes in total. Most re-reviews check a moved head, not a defect; re-reviews of refreshed heads take roughly 40% of review effort.

### 3.4 Where the waiting goes (ready → merge: 2,537 PR-hours in total)

| Wait | Evidence | PR-hours | Share |
|---|---|---:|---:|
| Maintainer's word | 108 of 200 PRs (54%) needed a `Maintainer:` line. On 97 it came after the last merge-ready: **median 2.2 h, p90 14.3 h**. The merge follows the line within about 1 minute. | **518** | ~20% |
| needs-maintainer / held / ASK labels | 39 PRs, median 2.3 h (overlaps the row above) | 164 | 6.5% |
| Runners | gate queue median 0 min, p90 11 min; run median 22 min, p90 66 min | ~1 h per merge, mostly after merge | small |
| Agents (review, refresh, merger loop) | ready → first review, refresh/re-review loops, merge-ready → merge on PRs with no maintainer gate (median 1.1 h, p90 7.7 h) | ~1,850 | ~73% |

**Merge-ready backlog:** PRs holding `merge-ready` at any moment: median 26, p90 42, min 6, max 51. The merge stage never ran out of ready work. Median gap between merges 12 min (p90 47 min); only 3 idle gaps over 2 h (11 h of 70.8 h). Merges happen around the clock (every UTC hour has some).

### 3.5 Runners, red main, AI capacity
- Post-merge gate: 301 jobs over ~4 days on 10 self-hosted runners. Busiest runner 33% busy, next two 20–21%, the other seven 1–8%. A PR test runner workflow exists (10 runs, median 28 min) but is little used. **Runners are not a bottleneck.**
- **Red main** (failed post-merge run → next green): in the sample window 4.2 h of 72 h (6%). In the week before: 6.1, 10.3, 4.1, **18.1**, 7.0, 7.7 h per day, with up to 82 failed runs a day. In that bad week red main (all merges stop) was the main loss. Causes seen: semantic merge conflicts that no longer compile, clippy dead code, source-size budget, a crate build, a release-only wasm build.
- AI capacity: no rate-limit or usage-limit errors in the transcripts of one host over the window (other hosts not visible). Rough cost on that host: ~13 k output tokens and ~6.7 M cache-read tokens of a frontier model per merged PR, for that host's share only; fleet-wide likely 4–8× that. No evidence that AI capacity is the limit, but it is not fully measured.
- GitHub API quotas: far from limits. Actions minutes are on self-hosted runners.

### 3.6 Claims and the open queue
- 20% of ended claims (26 of 128) ended **without a PR** (median held 0.3 h, max 79 h; 99 claim-hours). 25 open claims have no PR at a median age of 74 h, hiding those issues from other workers.
- Open PRs (115):

| State | Collaborator: n (median age) | Outside: n (median age) |
|---|---|---|
| merge-ready | 20 (10 h) | **15 (39 h, max 166 h)** |
| conflicts | 4 (11 h) | **19 (38 h, max 244 h)** |
| needs-rework | 4 (15 h) | 14 (32 h) |
| needs-maintainer / held | 3 (3–55 h) | 5 (79 h) |
| draft | 16 (4 h) | 14 (14 h) |

### 3.7 The measured verdict on limits
1. **Primary limit: the maintainer's decision time.** 54% of merges need the maintainer's line; maintainer-gated PRs take 2.5× longer. Outside merge-ready PRs wait a median 39 h because only two people may merge them.
2. **Secondary limit, self-feeding: merge-stage serialization.** A backlog of ~26 ready PRs sits while main moves under it, which causes refreshes, conflicts and re-reviews that find little.
3. Not binding now: review capacity (first review within ~1 h), runners, GitHub quotas. Red main was the main loss a week earlier and is fixed for now.

## 4. An earlier council on defect discovery (short summary)

A previous council of 11 models answered "how do we shift defect discovery left". Their top ideas (n of 11):
1. A mechanical pre-review gate: fmt, clippy, deny `unwrap/expect`, PR-body and decision-file lint, so reviews stop spending rounds on mechanics (11). 27% of review findings were mechanically checkable; 28% of rounds with findings had only mechanical findings.
2. Run the post-merge step list on PR ⊕ main before `merge-ready` (11); 7 of 9 regressions were post-merge gate failures.
3. No deferral of review findings, and a sibling sweep with the code graph (10).
4. A dialect lint for posted G-code built from a verified knowledge graph of control-manual facts (11).
5. Bounded mutation testing on safety PRs; property and fuzz tests for command validation (11).
6. Affected example-catalog cases, NC diff and read-back on the PR, not at release (10).
7. **Gate on evidence, not on path, for the maintainer's word** (7 of 11): a safety-path PR whose catalog NC and simulation output is unchanged, which only adds refusals, and has clean reviews would merge without the maintainer's word or under a 24-hour veto; the maintainer's word stays for changed G-code semantics, loosened checks, P1, dependencies and process. Dissent: two models keep the maintainer's authority but ask earlier with an evidence card. Proposed as a 2-week shadow-mode trial first.
8. Two reviews of the same kind share blind spots; make the second safety review a different job (adversarial, through the MCP server) (8 of 11).
9. Auto-refresh should be just-in-time (at train entry or on a real conflict), not on every move of main, and a mechanical refresh should not buy another full review.

## 5. Already planned (critique or re-rank them; do not re-propose them as new)
- **Merge train** in the broker: queue merge-ready PRs, build the combined tree, merge a green batch, bisect a red one.
- **Maintainer digest**: one batched list of the decisions waiting for the maintainer, each with a recommendation and a **prefilled `Maintainer:` line** the maintainer can accept as is.
- **Auto-refresh**: a bot merges main into a PR branch when main moves, re-runs the gate, and classifies the head change (SAME / MECHANICAL / DELTA / NEW CODE) so only real changes get a delta review.
- **Auto-bisect** of a red post-merge gate to the culprit PR.

## 6. The question

**What would double merged PRs per day (from ~65 to ~130) without lowering safety?**

**Q1. Rank the 10 best changes.** For each give:
- **mechanism** (what exactly changes, where in the flow, who or what does it),
- **expected effect, using the data above** (which stage or wait it shrinks, by roughly how much, and what that does to merges/day; show the arithmetic briefly),
- **cost** (build effort, ongoing compute/tokens, maintainer minutes per day),
- **risk** (what could get worse, especially safety, false confidence, or more red main),
- **measure** (the number that tells us in two weeks whether it worked).

Say which are pure engineering, which tighten a rule, and which loosen a rule or change who decides (those need the maintainer's approval).

**Q2. What should we STOP doing (or do less)?** Include process steps whose cost exceeds the defects they catch, if you think there are any.

**Q3. Which resources should we buy or change?** Consider each: **compute** (runners, cores, caches), **AI capacity** (more or different model subscriptions or API spend, cheaper models for some roles), **GitHub** (plan features such as merge queue or rulesets, apps, bots), **people / maintainer time** (a second maintainer or delegate, office hours, a decision budget), and **tools** (anything else). For each: buy, change, or skip; the evidence in this brief for it; and the expected gain per cost. If the data says a resource is not the limit, say so plainly.

**Q4. Where do you honestly disagree** with the current process, with the framing of this question ("double merges per day" may be the wrong goal), or with the planned items and their order?

Constraints: safety rules (Prime Directive, clean room) are not negotiable, but how they are enforced is. Process changes need the maintainer's approval. Prefer specific, checkable proposals over general advice. Keep your answer under about 2,000 words. Use a ranked list for Q1.
