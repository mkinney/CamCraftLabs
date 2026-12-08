## CamCraftLabs#111 - A tier counts only for the machine the report names

**Decided.** In the Machines section of the support page, a machine's tiers, materials, capability cells and "not tested in" list come only from report rows whose `machine` equals the machine's model or "vendor model". Owner decision, 2026-12-07 (mkinney, repo owner, after showing the page to the CamCraft maintainer). A machine with no report of its own stays Pending even if it shares a post with a reported machine. A simulator run of another machine does not count without that machine's own accepted report. The post table is unchanged: a post's tier still comes from its rows. The page notice now says that a tier counts only for the machine it was reported on.

**Why.** The first version gave every machine on a post the post's tiers, so one report (Tormach 770MX, Silver) showed Silver on every Tormach. A report is evidence for the machine that was cut, not for its siblings.

**Dropped.**

- Post-wide machine tiers: every machine on the post shows the post's tiers. It claims more than one report shows.
- Counting a simulator or air-cut report of another machine toward a machine without its own accepted report.

**Cost to change.** One filter at the top of `machine_row` in `support/page_status.py`, its test (`MachineTierIsPerMachine` in `support/test_status.py`) and one rule line in `docs/support-tiers.md`.
