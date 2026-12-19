---
issue: 648
summary: "Resin and surface limits for rib/boss walls; cited paired material values and 0.6 fallback"
---

# #648: resin and finish determine rib and boss wall limits

## Decision

Add optional paired `rib_minimal` and `rib_slight` values to each plastic's
existing values map, in unit `ratio`, with the existing checked source/page
metadata. Old tables omit both and keep the rule's fallback. Reject missing
partners, nonnumeric values and ratios outside 0 < minimal <= slight <= 1.
No new dependency. The shared injection check supplies these limits to CLI,
MCP, browser and plugin findings. The plugin now adds a persisted optional
`cosmetic_faces` string field (F0,F7, empty = none) to its check dialog; the
browser adds the same optional JSON field and a form input. Older settings
omit it and retain hidden-face limits. Invalid face-list syntax is refused.
The CLI and MCP already accept cosmetic face ids. The browser texture input
applies to every face; the plugin also supports a local texture face list.

Use the supporting wall and the faces reached by its inward sample rays to
associate a rib with a show face. For a boss use its perpendicular, concave
support edges. This is our geometry interpretation; arbitrary unconnected
cosmetic faces do not affect the limit. Texture relaxes only the textured
cosmetic face. If any relevant cosmetic face is untextured, use minimal.
Treat PC cosmetic faces as high gloss (0.4 rather than 0.5); there is no separate
gloss setting. Unlisted resins, including PP and PE, retain 0.6 with explicit
fallback wording. Do not infer a number for a resin absent from the table.
Skip rib thickness and boss wall checks at nominal T <= 1 mm, as the issue
requests; retain height, spacing and joined-boss section checks. This exemption
is our implementation choice, not permission to make arbitrarily thick ribs.

## Evidence and provenance

Read Bayer, *Part and Mold Design: Thermoplastics*, November 2005 public PDF,
printed p. 25 (Table 2-1 and thin-wall discussion) and p. 28 (boss wall follows
rib table), on 2026-12-18:
https://kompozit.org.tr/wp-content/uploads/2021/11/A_Design_Guide_Part_and_Mold_Design_Engi.pdf

Only numeric facts and our own explanations are stored, no manual text or PDF.
The ABS, PC and unfilled/filled polyamide rows map to existing material ids;
no PBT or PC/ABS material is invented merely to expose another table row.
Between 1 and 1.5 mm retain the conservative table rather than inventing an
interpolation. No Tres value was used. Generic fixes refer to the measured
limit so they cannot recommend a thicker rib than the selected resin permits.

## Alternatives and cost to change

Keeping 0.6 everywhere misses cosmetic ABS and nylon sink risks. Applying the
strictest ratio to all faces would penalize hidden surfaces. A separate gloss
setting could recover PC's 0.5 case later but would require UI/schema work.
The finish association remains an approximation of sampled geometry; it is
not a fill or sink simulation. Changes to these ratios alter findings and
scores, so fixture review is required. Table fields are optional; removing
them restores the previous fallback without migrating saved settings.

## Validation

Regression tests exercise opposite show faces, local texture, nylon, fallback,
thin walls with retained height checks, boss wall limits and malformed tables.

User-settings regressions cover the ABS fixture through plugin and browser
parsers, plus plugin persistence, schema visibility and invalid face lists.
