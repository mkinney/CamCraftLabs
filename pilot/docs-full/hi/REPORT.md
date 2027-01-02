<!-- provenance: report of the full docs translation run (xlate-hi-job); made by the driver, our own text. -->
# CamCraft docs in Hindi: full run report

**Machine translation, not natively reviewed.** Made by Claude agents; a native reader comes after.

- Source: NeoTech/Camcraft `7b82217c0d`, `docs/user-guide` and `site/content`.
- Memory: `pilot/docs-full/memory/hi` (no pilot memory: it started empty).
- Pages: `pilot/docs-full/hi/user-guide` and `pilot/docs-full/hi/site` (`build --target labs`).

## Steps

1. Draft: one Claude Sonnet agent per job of about 1,500 words, with the translator rules, the glossary rows of the job, the errors that came back in earlier languages, and the English page text around the segments.
2. Refused answers went back to Sonnet once with the reason; what was still refused went to Claude Opus. What Opus could not fix stays open (counted below).
3. Full meaning read: a fresh Claude Opus reader per job read each segment beside the English for changed meaning only, and wrote corrections (class A: safety or instruction; B: other). They went through the tool's checks.
4. Pages with a warning word in English got a second read by another fresh Opus reader that saw only the final text and the English; its findings were applied the same way and are counted apart.
5. `build` and `check`. For each glossary violation that `check` reported, a fresh Opus agent either put in a glossary word that fits, or kept the text with a reason (another sense declared, or an inflection that the check does not see). Then `build` and `check` again.
6. Read 3: a third meaning read by fresh Opus readers, of the segments whose English holds an instruction (see "Read 3" below). Then `build` and `check` again.

The rule of the run did not ask for read 3 (read 2: 10 class A in 5139 warning segments, 0.19 in 100). It was done as an extra read.

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 0 / 4 (4) | 3 / 0 (3) | 0 / 1 (1) | 1 / 2 |
| site/content | 4752 | 4752 | 0 (29 after the first round) | 29 / 74 (100) | 7 / 20 (26) | 0 / 2 (2) | 10 / 27 |

The first version of this table had 4723 accepted and 29 still refused for `site/content`. At that commit `status` already
gave 0 segments to translate, so no segment was open before read 3. A script also looked for segments with little or no
Hindi: they are product names, lists of operations and quoted program messages, which stay in English.

## Read 3

A third meaning read (2026-12-23) by Claude Opus readers (subagents of one session) that had no part in the earlier steps.

- **What was read:** a script listed each segment whose English has a warning, a refusal or a prohibition; `only`, `not`,
  `never`, `must`, `no`, `without`, `unless`, `until`; an order word or a step; an axis; a direction or a side; a sign; a
  limit; a clamp, a jaw, a spindle, a rapid, a plunge, a retract, a clearance, a collision or a gouge. That is 3843 of the
  5253 segments with words (355 of the user guide, 3488 of the site), in 48 parts of at most 81, one reader for each part.
  Each reader had `rules.md`, the glossary words of the part and a list of 22 errors that came back in earlier languages,
  and logged for each segment the English words that carry the instruction and the Hindi words that carry the same. A
  script checked that no segment is missing from the logs.
- **Test of the readers:** parts 1 to 30 each had 4 planted errors (a side, a limit, an order, a "not" or an "only"), only
  in the reader's copy. The readers found 113 of 120. Of the 7 that they missed, 6 drop *केवल* (only) and one turns *above*
  into *below*. These errors are plainer than some real ones. The true text of the 120 segments was read in 2 more parts.
- **Changes on the way:** nearly all findings of the first parts were the planted errors, so the readers could have stopped
  at those. From part 21 the brief asks for a second look at the long segments, and parts 31 to 48 had no planted errors.
  Real findings: 1 in parts 1 to 30, 2 in parts 31 to 48. So parts 1 to 30 may hold a few more of class B.
- **Search after the read:** because *केवल* was missed most, a script compared all 5253 segments, listed or not, for a lost
  or added "only", "not", order, side and limit, and about 35 shop words for their usual Hindi word. The hits were looked
  through in short context, and the doubtful ones were read in full beside the English.

| | A | B | Applied |
|---|---:|---:|---:|
| Read 3, named by the readers | 0 | 3 | 3 |
| Found by the search after read 3 | 0 | 1 | 1 |
| Headings that did not agree with the references to them | - | - | 2 |

Each correction was compared with the English before it was applied. All went through `apply`; none was refused. Class A is
not above 10, so there was no read 4. The 6 changed segments were not read again by another reader.

- `4c01311647a07c2b` (Agie page): run the command so that its output goes "into a fresh `FINE20` directory"; the Hindi said
  to run it in that directory.
- `d869eda891d5bf28` (2D operations): a pick is refused, "not dropped"; the Hindi added "silently".
- `cabd2a78e848323d` (EDM operations): a segment has room for its corner joins; the Hindi had the segment fit into them.
- `3d05c6325b038b38` (milling machine simulator): "low feed and rapid override" could be read as a low feed and a rapid
  override. Now both overrides are set low.
- `6e541e7705d8f899`, `2c427be828a44350` (Agie page): the headings have the words of the references to them. This closes
  the 2 page errors of the user guide.

**For the native reader:** *tolerance* is *छूट* in almost all segments. It is the glossary word (`data/glossary/hi-books.tsv`),
but it also means an exemption or a concession, and some pages use it in that sense too.

Not read a third time: the 1410 segments that the script did not list. This is not a native review.

## Glossary flags kept, with the reason

- `docs/user-guide` 5afdb394c1d8057f: "bore" here is the hole itself (part geometry that narrows below), not the boring operation; the glossary word बोरिंग means only the operation, so बोर (छेद) is correct. (other sense: bore)
- `docs/user-guide` 8855d943241e38d5: Here 'bore' is the hole feature that the probe measures (paired with 'boss'), not the boring operation; the glossary word बोरिंग means the operation, so बोर is correct. (other sense: bore)
- `site/content` 50c16d152fd7da85: "cross bore" is a hole feature in the part, not the boring operation that बोरिंग names; आड़ा बोर is the right word for the hole. (other sense: bore)
- `site/content` 69f2a6299f5305d3: 'around a bore' names the hole itself, a round feature that the helix entry follows; the glossary word बोरिंग means the boring operation, so it would be wrong here. 'बोर (छेद)' is correct. (other sense: bore)
- `site/content` e3b15c30ac57f2d6: 'spiral groove' is the shape on the part (ग्रूव); the glossary word ग्रूविंग names the grooving operation, which is the wrong sense here (other sense: groove)
- `site/content` 0c359ef074ba9030: "bore" here is a round hole picked as datum geometry, not the boring operation; बोरिंग names the operation, so गोल होल is correct. (other sense: bore)
- `site/content` a7a226cffd7bb61a: 'bore' here is the hole itself (blind-bore rim, bore floor), a feature of the part; the glossary word बोरिंग is the boring operation, so it would be the wrong sense, and बोर is the correct word for the hole. (other sense: bore)
- `site/content` ae33d25f4597a74e: "bore" here is the hole feature that the contour runs inside, not the boring operation; the glossary word बोरिंग names the operation only, so "बोर, यानी छेद" is right. (other sense: bore)
- `site/content` f1d4cef1b91cab83: 'bore' here is the inner hole of a hollow boss (a feature), not the boring operation; the glossary word बोरिंग names the operation and would be wrong, बोर is right. (other sense: bore)
- `site/content` a218a15ff2eaa3d6: 'radius groove' is the shape of the slot; the glossary word ग्रूविंग names the grooving operation (its own note says so), so ग्रूव is the right word here. (other sense: groove)
- `site/content` f8fb0f8177816236: 'entry bore' is the hole the tool opens to enter the cut; the glossary word बोरिंग names the boring operation with a single-point tool, which does not happen here. (other sense: bore)
- `site/content` 8aa7afdb01530c2a: 'entry bore' is the entry hole from which the gap to the first loop is measured; the glossary word बोरिंग names the boring operation, a wrong sense here. (other sense: bore)
- `site/content` 59f4c74d03f99873: 'round undercut groove' is a slot shape in a list of shapes; the glossary word ग्रूविंग names the grooving operation, so ग्रूव is the right word here. (other sense: groove)
- `site/content` 5ba32f13db1fc554: 'grooves' are the features cut along the picked edges with a mill; the glossary word ग्रूविंग names the grooving operation, so ग्रूव is the right word here. (other sense: groove)
- `site/content` 99e2344c58fa34d3: "bore edges" are the inner wall edges of a hole in the profile; बोरिंग names the boring operation, which is the wrong sense here, so बोर stays. (other sense: bore)
- `site/content` b7407ec04bfa7f97: "Bore" is only the name of the app page here ("The Bore page"), so it stays in English; the segment has no other use of the term. (other sense: bore)
- `site/content` 32cd1f7b8ddecf1f: "pitch" stands only inside the quoted program message ("the helix pitch"), which stays in English; it is the depth per turn of the helical toolpath, not a thread or tooth pitch. (other sense: pitch)
- `site/content` 874b6c88353af466: "facing" occurs only inside straight-quoted messages that the program prints, which must stay in English; the sense is the glossary one, but there is no translated text where फेसिंग would belong.
- `site/content` 4bbc9bf2a18f2876: The bore is the receiving hole of the sleeve (its bore frame), not the boring operation that बोरिंग names; बोर is correct. (other sense: bore)
- `site/content` 7525b96d69997f78: The bore is the receiving hole of a sleeve or adapter that holds the bar, not the boring operation that बोरिंग names; बोर is correct. (other sense: bore)
- `site/content` b1935101b6e97401: The bore and bore stop belong to the receiving hole where the bar sits, not to the boring operation that बोरिंग names; बोर is correct. (other sense: bore)
- `site/content` 621fb3269d9d284a: The bore is the round or Weldon receiving hole that holds the shank, not the boring operation that बोरिंग names; बोर is correct. (other sense: bore)
- `site/content` 5654548c4b9b62f3: The bore stop is the depth stop in the receiving hole of the holder, not part of the boring operation that बोरिंग names; बोर स्टॉप is correct. (other sense: bore)
- `site/content` d440b64c08abcd5c: The bore is the receiving hole of the adapter that holds the bar, not the boring operation that बोरिंग names; बोर is correct. (other sense: bore)
- `site/content` 98a87bc4de1d7350: The bore frame is the coordinate frame of the adapter's receiving hole, not the boring operation that बोरिंग names; बोर फ़्रेम is correct. (other sense: bore)
- `site/content` 9eada0432b625455: The bore is the receiving hole that the bar is in, not the boring operation that बोरिंग names; बोर is correct. (other sense: bore)
- `site/content` 438ccd7f680ee75b: "bores of 6 to 32 mm" are the clamping bores of the chuck that take the shank; बोरिंग is the boring operation and would be wrong, बोर is the hole. (other sense: bore)
- `site/content` edc6084822f90412: "Weldon bore", "shrink-fit bore" and "the bore it clamps" are the clamping hole of the holder; बोरिंग is the boring operation and would be wrong, बोर is the hole. (other sense: bore)
- `site/content` c69254ba8b81b9fa: "bore" here is the existing hole in the work that the jaws grip, not the boring operation; the glossary word बोरिंग means the operation, so बोर is correct. (other sense: bore)

## Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 33 uses, 31 ok, 2 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 668 uses, 632 ok, 35 other sense, 1 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 420 | 3148164 | 3205117 | 1014217 | 23.06 | 88 |
| glossary | 26 | 104 | 149282 | 349075 | 12355 | 1.51 | 2 |
| read1 | 102 | 408 | 2613240 | 3276095 | 148241 | 24.53 | 25 |
| read2 | 102 | 408 | 2552892 | 3249980 | 118629 | 23.45 | 19 |
| retry | 62 | 248 | 429980 | 930557 | 47539 | 2.29 | 6 |

Read 3 is not in this table: its tokens were not recorded in the same form. Wall time of the first run, without read 3: 2026-12-23 13:59 PST to 2026-12-23 18:11 PST. List price is what the tokens would cost on the API; the run used a subscription.

## Second run (2026-12-28)

CamCraft's pages changed between `7b82217c0d` and `bd18d80c22`, the commit of the release v0.34.0. The run translated the 181 segments that were
new or changed (179 of `site/content`, 2 of `docs/user-guide`). Every other paragraph is as it was.

1. Draft by Claude Sonnet, with the rules of the language and the old translation of each paragraph.
2. Check of the meaning, numbers, code and links, then of the glossary and the terms that stay in English: all segments beside the English, by
   another model (Claude Opus).
3. One more full meaning read of the 37 paragraphs that warn, or say what a check does not prove, by a third fresh reader (Claude Opus).
4. Final pass by the agent of the run: the paragraphs that were wrong in several languages, compared across all languages, and searches for
   mechanical slips. It was not another full read.

A: a reader could do something wrong or unsafe. B: another meaning. G: glossary, or a term that stays in English. L: language. All were corrected.

| Step | A / B / G / L |
|---|---|
| 2, all 181 segments | 0 / 5 / 5 / 4 |
| 3, 37 safety paragraphs | 0 / 0 / 0 / 0 |
| 4, final pass | 0 / 0 / 0 / 7 |

Class B:

- `c2c8f0eb`: First sentence said the drill itself is cut; the drill cuts, with its point cone.
- `23b285a1`: "Part turned about Y" read as a part once re-oriented; it is a part that rotates about Y.
- `42780d53`: "Also stores its hand" read as "the cutter too stores"; hand unexplained; "left-hand" left in English in prose.
- `48cae51c`: "Or move it there" said to move the stock; "it" is the fixture.
- `afe5d654`: "Only hangs in the plate" read as "hangs only in the plate".

### Check

- `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 33 uses, 31 ok, 2 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 677 uses, 640 ok, 36 other sense, 1 violations.
- Violations in the segments of this run: 0.

Open for a native reader: "Move it there" was read as the fixture; the English leaves it open.

This is not a native review. Tokens and time were not recorded.

## Third run (2026-12-30)

CamCraft's pages changed between `bd18d80c22` (the commit of the release v0.34.0) and `d4955b89a2`. The run refreshed `docs/user-guide` only: the wire EDM page (`agie-wire-edm.md`) has one new paragraph (the round corners of a STEP solid are written as arcs) and one changed one (an opening of straight walls must be convex, and the facets of a mesh pass when they are long enough). `plan` gave the 2 segments of this page; every other paragraph is as it was. The pages are built from `d4955b89a2`, and the count after the run shows 0 pages behind for this language.

1. Draft by qwen4 (labs-q1610-qwen4), with the rules of the language and the old translation of each paragraph.
2. The tool's checks: `apply` (tokens, numbers, code, links, glossary), then `build` and `check`: 0 page errors, 0 segments missing.
3. Meaning read by the agent of the run, each translation beside the English. No correction came out of it.
4. No glossary flag in the segments of this run, and no new word decision, so `rules.d/hi.md` is unchanged.

This is not a native review. Tokens and time were not recorded.

## Meaning read of the wire EDM update (2027-01-01)

Checked `docs/user-guide/agie-wire-edm.md` against CamCraft `main` (`485ba2026f`, 2027-01-02): no upstream text change since `d4955b89a2`. Both changed paragraphs of the 2026-12-30 run (`6c595ab1` and `809aaedb`) were read beside the English for numbers, units, limits, glossary terms, kept English names and `rules.d/hi.md`, and the user-guide pages were rebuilt from `485ba2026f`.

No correction came out of the meaning read; pages were rebuilt at `485ba2026f` and checked.

Check of `docs/user-guide`: 0 page errors, 0 segments missing; glossary: 34 uses, 32 ok, 2 declared another sense, 0 violations.

This is not a native review. Tokens and time were not recorded.
