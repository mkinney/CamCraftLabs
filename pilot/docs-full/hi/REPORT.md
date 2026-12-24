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

Third meaning read: no. Rule: when read 2 makes more than 1 class A correction in 100 warning segments, the pages with a warning word get a third read by another fresh Opus reader. Read 2: 10 class A in 5139 warning segments (0.19 in 100).

## Numbers

| Part | Segments planned | Accepted | Still refused (open) | Read 1: A / B (applied) | Read 2: A / B (applied) | Read 3: A / B (applied) | Glossary flags: fixed / kept |
|---|---:|---:|---:|---|---|---|---|
| docs/user-guide | 530 | 530 | 0 | 0 / 4 (4) | 3 / 0 (3) | not run | 1 / 2 |
| site/content | 4752 | 4723 | 29 | 29 / 74 (100) | 7 / 20 (26) | not run | 10 / 27 |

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

- `docs/user-guide`: 2 page errors, 0 segments missing; glossary: 33 uses, 31 ok, 2 other sense, 0 violations.
- `site/content`: 0 page errors, 0 segments missing; glossary: 668 uses, 632 ok, 35 other sense, 1 violations.

## Time and tokens

| Phase | Calls | Input | Cache write | Cache read | Output | List price USD | Agent minutes |
|---|---:|---:|---:|---:|---:|---:|---:|
| draft | 102 | 420 | 3148164 | 3205117 | 1014217 | 23.06 | 88 |
| glossary | 26 | 104 | 149282 | 349075 | 12355 | 1.51 | 2 |
| read1 | 102 | 408 | 2613240 | 3276095 | 148241 | 24.53 | 25 |
| read2 | 102 | 408 | 2552892 | 3249980 | 118629 | 23.45 | 19 |
| retry | 62 | 248 | 429980 | 930557 | 47539 | 2.29 | 6 |

Wall time: 2026-12-23 13:59 PST to 2026-12-23 18:11 PST. List price is what the tokens would cost on the API; the run used a subscription.
