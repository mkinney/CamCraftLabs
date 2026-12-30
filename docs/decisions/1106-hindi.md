---
issue: 1106
summary: "Hindi completes both Machinability catalogs under the tag hi; findings::full_stop gives the danda, and the places that look for the end of a sentence know it; the words of the shop are the English loanwords in Devanagari, one word per thing in words/hi.json; digits stay 0 to 9, and the page offers हिन्दी"
---

<!-- provenance: decision record for the Hindi catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Hindi, after Bulgarian

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md).
This file records what the Hindi PR adds.

**Decided.**

- *A sentence ends with the danda `।`.* `findings::full_stop` gives it for `hi`, and the places of the two crates that look
  for the end of a sentence before they add one take it as an end too. Without it a line of the panel ends with `।.`, or
  has a Latin full stop between two Hindi sentences. The same two places in Moldability do not change: it has no Hindi.
- *The words of the shop are English loanwords in Devanagari* (पार्ट, फ़ेस, पॉकेट, सेटअप, टूल), and not rare Sanskrit words. Plain Hindi
  stays where a shop says it: छेद, दीवार, चूड़ी, कोना.
- *Digits are 0 to 9*, for a user copies the numbers. A test refuses the Devanagari digits.
- *A shorter hole is "कम गहरा".* The word for small, छोटा, says a small diameter of a hole, which makes a deep hole worse.
- *No ending on a filled value.* The postposition stands after it as its own word, so no text needs the few and many forms.
- *Words* are in `scripts/plugin-text/words/hi.json`: the word of `data/glossary/hi*.tsv` where it has one in this sense,
  else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Six agents translated. Three that did not translate read every text beside the
  English, and two more read the 722 texts that warn or limit a second time: 169 corrections to 146 texts. None of them
  found a reversed warning. The catalogs say "not natively reviewed" until a native speaker reads them.

**Why.** Hindi is a language of the issue with a glossary, and unlike Arabic it needs no page that runs from right to left.

**Dropped.** The word सपाट for "flat": the translators used it beside समतल, and one word for one thing is enough. Full sentences in the
`entry.*.text`: a Devanagari letter takes three bytes of the 160, so these texts say only what matters most.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
