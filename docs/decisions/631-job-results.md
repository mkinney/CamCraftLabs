---
issue: 631
summary: "structured public job-result comments in one pinned issue; fixed fields and repository-only links, completion workflow uses default-branch code"
---

## CamCraftLabs#631 - Public job result feed

**Decided.** Publish one structured comment per job to pinned issue 686. Fields
are a fixed job category, result, public Labs output links and optional fixed
`needs-owner` category. A non-private run key supports retries. No free text,
local logs, arbitrary event names, paths or diagnostics are published. Loop and one-off
jobs call the command; a completion workflow reports scheduled/release runs and main failures after
merge, including tag-triggered nc-lint releases. PR checks and routine successful pushes stay on their existing pages.
Local jobs identify their work with a required PR/issue link; workflow names
come from a fixed allowlist. Refuse new comments at 2,000, leaving headroom
for a maintainer-pinned successor feed before GitHub's comment limit.

**Why.** The owner asks for one place to see what finished and what needs a
person. An issue is readable without another service. Restricting the fields
makes accidental log and path publication less likely. This implements our own
report format from the issue, using Python's standard library and the existing
gh CLI; no dependency is added. The Actions completion event can carry untrusted
PR data, so only its numeric run identity, conclusion and allowlisted name are published; only
main's reporter code executes with write permission.

**Dropped.** Copying job stdout risks private data. Free-form summaries have the
same problem. Posting to every source issue scatters the results again. A new
site or service would add deployment and authentication. Local file uploads are
left to existing artifact/PR workflows, which decide what is public.

**Cost to change.** Update the reporter, documentation and workflow together.
Old comments remain readable. Moving the feed requires changing the issue
constant and repository links. Sequential retries are deduplicated by marker;
GitHub has no atomic comment insertion key, so concurrent callers of one local
run can duplicate a report. Callers must serialize those retries. Workflow
completion reporting is serialized. A crashed runner may never reach its final
step; absence of a report makes no claim about success.
