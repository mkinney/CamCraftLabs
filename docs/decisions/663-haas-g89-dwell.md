---
issue: 663
summary: "Post checker: warn when Haas G89 has no supplied or retained dwell P"
---

# Haas G89 dwell presence

Bind the existing cycle-words check to the page-checked G89 requires_word P
fact from Haas Mill Operator's Manual, Next Generation Control, 96-8210,
PDF p. 418. This is our own implementation and wording. Missing P produces a
warning: the fact requires the word but does not state a control alarm.

The existing cycle state supplies P from this block or retained cycle words.
Haas's separate page-checked modal-P fact (p. 463) already controls retention
across cycle changes and cancellation. A comment cannot supply P; zero counts
as supplied. This addition does not validate dwell magnitude or change the
engine, public format, dependencies, or bindings for other controls.

Regression programs exercise missing P, code spelling and comments, zero and
fractional dwell, continuation, retention from G82, cancellation by G80, and
an unaffected G81. Existing binding verification checks the citation.

Fold-in follows the test-tooling plan in 663-post-checker.md. Remaining work
on #663 includes external-interpreter and private-part comparisons, other
unbound facts, tool-table checks and CamCraft integration.
