---
issue: 663
summary: "Post checker: ten O-word calls inside each other are an error on LinuxCNC and a warning on PathPilot; a G10 L10, L11 or L20 with nothing to set is a warning on LinuxCNC; on Haas a G74, G76, G77 or G150 with no Z, a G150 with no Q and a G174 or G184 with no axis word are warnings"
---

## CamCraftLabs#663 - Post checker: G10 axis words, words of the Haas cycles, how deep calls stand

**Decided.** Four rule files: `linuxcnc-g10-axis-word.json`, `haas-cycle-words.json`, `linuxcnc-call-depth.json` and `tormach-pathpilot-call-depth.json`. Guides: [postcheck-needed-words.md](../tools/postcheck-needed-words.md) and [postcheck-o-words.md](../tools/postcheck-o-words.md).

**Why.** These are the three parts that the pull request about needed words (CamCraftLabs#1483) named as left. The facts were in `data/ncfacts` and no rule used them.

**G10 L10, L11 and L20: a warning, on LinuxCNC only.** The page asks for "P and axis words" and names no alarm. A block with an R, I, J or Q (L10 and L11) or an R (L20) has something to set, so it is not reported. The pages of PathPilot ask only for the P.

**Haas: only words that must be in the block.** G74, G76 and G77 keep their Z while they are on. The walk does not follow these three, so the rule holds only where no canned cycle is, or may be, active (the new field `kept` of a word rule). The Z and the Q of a G150 are asked for in each block. A G174 or G184 can tap along one axis, so one axis word is enough, although the page lists X, Y and Z.

**Calls: only those that surely run.** The walk starts in the main program and leaves out each call in a branch or a loop, and each call below a line that may leave the body. So a subroutine that calls itself until a count is 0 has no finding, and one that always calls itself has one. The walk goes at most ten bodies down and reads each subroutine one time for each depth, so its time stays in proportion to the file.

**Ten is refused.** The pages give 10 as the most, and `rs274` refuses the tenth call. The checker follows `rs274` on both controls; PathPilot's page names no alarm, so there it is a warning.

**Dropped.**

- Haas F and D: they stay from earlier blocks. Z of G12 and G13: the tool can be at depth before the block. X and Y of G150: the tool can be at the start hole.
- How deep calls stand on Haas and FANUC. Haas has a limit for G65 and G66 only, and FANUC's number is from training material. Their calls lead to other files, which the checker does not read.
- An error for G10 or for the Haas words: no fact says that the control stops.

**Cost to change.** A line in a rule file for each code. The fields `l` and `or_letters` of `axis-word-required`, `kept` of a word rule and `depth` of an O-word rule are additions; bindings that are there need no change.
