# CamCraftLabs#98 - second measured-part report: owner results

The owner fills this in after cutting LABS-TP1 on a machine whose post is not Tormach PathPilot.
The row itself goes into `data/support/support.toml` through the intake (see
`docs/decisions/171-second-post-choice.md`, steps 1 to 7); this file only records the check.
Handle only: no name, e-mail, address or host name.

| Field | Value |
|---|---|
| Date | |
| Post (from `data/support/posts.toml`) | |
| Program cut (`support/testpart/reference/<post>/<post>.nc`, unedited) | |
| Instrument (calipers, depth gauge) | |
| Length X / width Y | |
| Bore diameter / bore depth | |
| Report issue (`support-report.yml`) | # |
| Row pull request (merged) | # |
| `post_hash` in the row equals the pinned `sha256` in `posts.toml` | yes / no |
| `python3 -I -m unittest discover -s support` passes | yes / no |
| `python3 -I support/build_page.py` lists two posts above Pending | yes / no |
| Notes | |
