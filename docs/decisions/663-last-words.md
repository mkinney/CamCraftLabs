---
issue: 663
summary: "Post checker: ten O-word calls inside each other are an error on LinuxCNC and a warning on PathPilot; on LinuxCNC a G10 L10 or L11 with nothing to set is an error and a G10 L20 with no axis word a warning; on Haas a G74, G76, G77 or G150 with no Z, a G150 with no Q and a G174 or G184 with no axis word are warnings"
---

## CamCraftLabs#663 - Post checker: G10 axis words, words of the Haas cycles, how deep calls stand

**Decided.** Four rule files: `linuxcnc-g10-axis-word.json`, `haas-cycle-words.json`, `linuxcnc-call-depth.json` and `tormach-pathpilot-call-depth.json`. Guides: [postcheck-needed-words.md](../tools/postcheck-needed-words.md) and [postcheck-o-words.md](../tools/postcheck-o-words.md).

**Why.** These are the three parts that the pull request about needed words (CamCraftLabs#1483) named as left. The facts were in `data/ncfacts` and no rule used them.

**G10 L10, L11 and L20, on LinuxCNC only.** The page asks for "P and axis words" and names no alarm. `rs274` refuses an L10 or L11 with nothing to set ("without offsets has no effect") and takes one with only an R, so L10 and L11 are an error, but not with an R, I, J or Q. It takes an L20 with only a P, so that is a warning. It refuses an R in an L20 ("R not allowed in G10 L20"); no fact says so, and the block keeps the warning for its axis word. The pages of PathPilot ask only for the P.

**Haas: only words that must be in the block.** G74, G76 and G77 keep their Z while they are on. The walk does not follow these three, so the rule holds only where no canned cycle is, or may be, active (the new field `kept` of a word rule). It does not hold in G18 and G19, where the depth is a different word; a plane code in the block of the cycle counts for that block. The Z and the Q of a G150 are asked for in each block. A G174 or G184 can tap along one axis, so one axis word is enough, although the page lists X, Y and Z.

**Calls: only those that surely run.** The walk starts in the main program and leaves out each call in a branch or a loop, and each call below a line that may leave the body. So a subroutine that calls itself until a count is 0 has no finding, and one that always calls itself has one. The walk goes at most ten bodies down and reads each subroutine one time for each depth, so its time stays in proportion to the file.

**The depth of a rule is 1 to 100.** The walk calls itself for each call inside another one, so a binding with a very large depth could use up the stack. The check of a program refuses such a binding with an error, and also a `too_deep` rule with no depth, which would check nothing. No control here asks for more than 10.

**Ten is refused.** The pages give 10 as the most, and `rs274` refuses the tenth call. The checker follows `rs274` on both controls; PathPilot's page names no alarm, so there it is a warning.

**Dropped.**

- Haas F and D: they stay from earlier blocks. Z of G12 and G13: the tool can be at depth before the block. X and Y of G150: the tool can be at the start hole.
- How deep calls stand on Haas and FANUC. Haas has a limit for G65 and G66 only, and FANUC's number is from training material. Their calls lead to other files, which the checker does not read.
- An error for the Haas words: no fact says that the control stops.

**Cost to change.** A line in a rule file for each code. The fields `l` and `or_letters` of `axis-word-required`, `kept` of a word rule and `depth` of an O-word rule are additions; bindings that are there need no change.
