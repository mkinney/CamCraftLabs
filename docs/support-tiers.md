# Support tiers (prototype)

The prototype for CamCraftLabs#39 of the support rating that NeoTech/Camcraft#5157 researches and #5162 specifies. If the CamCraft maintainer adopts the idea, the data file and the rules move into CamCraft's site (#5162) and app (#5163). Nothing here is published.

**A tier is not a safety certificate.** It says what people reported for one feature of one post. A golden test, nc-lint or a read-back with another interpreter is a software check, not a cut, and it never raises a tier.

## Files

| File | What it is |
|---|---|
| `data/support/support.toml` | The record: accepted report rows, with the fields of #5162. **No report rows yet**, so every shipped post is Pending. |
| `data/support/posts.toml` | Generated: the posts of `BUILTINS` in CamCraft (`crates/app/src/posting_files.rs`), each with its file, the SHA-256 of the `.cps`, and its golden count, plus the CamCraft commit it came from. |
| `data/support/software-checks.toml` | The results that Labs already has (nc-lint lane, rs274 read-back), by post. A post or a column that is not listed is "not checked". |
| `support/supportlib.py` | The rules and the tier computation. |
| `support/build_page.py` | Builds the static page, `site-out/support/index.html` (ignored by git). |
| `support/gen_posts.py` | Writes `posts.toml` from a CamCraft checkout, with `git show` only. |
| `support/intake.py` | Turns an accepted issue form into a row. |
| `.github/ISSUE_TEMPLATE/support-report.yml` | The report form. |
| `support/test_rules.py`, `support/test_intake.py` | The tests. CI runs them (job `support`). |

## The rules (tests)

From #5162, each with a test that breaks it:

- Platinum, Gold and Native need evidence `measured-part`. An air cut or a simulator supports Silver at most (one test: these name the same rows).
- Native also needs the note "maintainers cut a measured part".
- When two current rows for one post and feature disagree, the page shows the worse tier and both rows. The order, from worse to better: Borked, Bronze, Silver, Gold, Platinum, Native. A Pending row sets no tier.
- When the `.cps` bytes change, the test fails until a person marks each current row of that post `older_post = true`. The tests write no hash. An older row stays visible and does not set the tier.
- The tier is computed from report rows only. Software checks are another file and another column, and a software check with a `tier` key is refused.
- Added here: no e-mail address in `tester` or `notes`.

## Update the list of posts

```sh
python3 -I support/gen_posts.py <camcraft-checkout> --ref upstream/main
python3 -I -m unittest discover -s support -p 'test_*.py'   # fails for each current row of a post that changed
```

With `CAMCRAFT_CHECKOUT=<dir>` set, the tests also check that `posts.toml` equals what the generator makes from the stored commit.

## Report intake

1. A reporter opens an issue with the form "Support report". One report is for one feature. The form cannot ask for Native or Pending.
2. A person reads the report and accepts it, or asks for more.
3. The person runs `gh issue view <N> --json body -q .body | python3 -I support/intake.py --issue <N>` (prints the row), then again with `--write`. The script checks every rule before it writes. A report for an older post file needs `--older-post`: the person decides that.
4. The person opens a pull request with the row. A second person reviews it. The page changes only when the PR merges.

A reporter may use a handle. No e-mail address or street address is stored.

## Build the page

```sh
python3 -I support/build_page.py        # writes site-out/support/index.html
```

One HTML file: no external request, no cookie, no tracking. The filter by feature and tier needs a few lines of inline script; the page reads without it. Publishing on the owner's site needs the owner's OK and the CamCraft maintainer's OK, because the page names CamCraft posts.

## Not done: item 6 of CamCraftLabs#39

The first measured-part report comes from the owner of a real machine, through the form. The data file has none.
