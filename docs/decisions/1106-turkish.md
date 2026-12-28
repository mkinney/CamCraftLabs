---
issue: 1106
summary: "Turkish completes both Machinability catalogs under the tag tr; code that changes the first letter of a text asks findings::letters, for Turkish has two letters i; a face is yüz, which is also a hundred, so a count has adet between; a setup is bağlama, a tool takım, a machine tezgah; one word per thing in words/tr.json, and the page offers Türkçe"
---

<!-- provenance: decision record for the Turkish catalogs (CamCraftLabs#1106); our own text. -->
## CamCraftLabs#1106 - Turkish, after Portuguese

The format, the checks and the review of a catalog are decided in [1106-machinability-languages.md](1106-machinability-languages.md).
This file records what the Turkish PR adds.

**Decided.**

- *Two letters i.* Turkish writes `i` with the capital `İ`, and `ı` with the capital `I`. `findings::letters` changes the
  first letter, or all letters, of a text by the language, after the public Unicode rules for `tr` and `az`; every place
  of the two crates that did so with Rust's own functions now asks it, and `clean.js` gives the language to
  `toLocaleUpperCase`. Without it `iç köşe` starts a line as `Iç köşe`, and a small `İ` is an i with a second dot. A
  requirement (`no MACH-THIN-WALL`) finds its rule among the checks that ran by the title in small letters, so both sides
  of that comparison ask it. The search for a material takes `i`, `ı`, `İ` and `I` as one letter. The other languages do
  not change.
- *`yüz` is a face, and also the number one hundred.* "3 yüz" is three hundred. A count has "adet" between, and the number
  of a face stands before "numaralı". `tests/text_tr.rs` refuses a number right before the word.
- *No suffix on a filled value*, with or without an apostrophe: its vowel follows the word before it, which is not known.
  The text puts a noun after the value that carries the suffix, or a colon before it. A fixed unit has its suffix
  ("mm'den").
- *Two forms with one text.* A noun is singular after every number, so `.one` and `.other` are often the same, and
  `findings::plural` does not change.
- *A setup is "bağlama"*, the glossary's word from the shop books, and not "kurulum", which is an installation. The
  holding of a part is "parçayı tutma", so that the two stay apart.
- *Where the glossary has another word:* a tool is "takım" and not "alet", as in the glossary's own "takım tutucu"; a machine
  "tezgah", as in "tezgah tablası"; a slot "kanal", as in "T-kanal"; a wall "duvar"; a radius "yarıçap" in every use, the
  corner radius too.
- *Style.* The reader is addressed with "siz". Latin units and a decimal point, and a percent sign after its number, as in
  the other catalogs. A name the user types stays English, and so do the names of the drawn jaw bodies, by which a rating
  knows them.
- *Words* are in `scripts/plugin-text/words/tr.json`: the word of `data/glossary/tr*.tsv` where it has one in this sense,
  else an agent's choice, marked `(agent)`.
- *The reads of item 4 ran inside this PR.* Six agents translated. Four that did not translate read every text beside the
  English and corrected 90; two more read the 690 texts that warn, limit or tell what to do a second time and corrected 11.
  None of them found a reversed warning. The PR's author, who translated only the labels, then read the sentences that the
  stored parts give in Turkish, with their values filled in. The catalogs say "not natively reviewed" until a native
  speaker reads them.

**Why.** Turkish is the next language in the order of the issue after Portuguese, but for Arabic: that one first needs a
page that runs from right to left.

**Dropped.** The percent sign before the number (%70), as Turkish writes it: the check of the numbers would need a rule of
its own, and a user copies the numbers. Texts that never start with an i, to go round the capital: the titles of rules do.

**Cost to change.** A native speaker's correction edits the text and adds its id to `_reviewed`, and the tool never
replaces such a text.
