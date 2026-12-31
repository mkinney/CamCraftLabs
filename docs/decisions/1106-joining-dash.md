---
issue: 1106
summary: "in a right-to-left text a dash that touches a word joins it and is no minus; a minus there needs a space, a maqaf, a second dash or the sign −"
---

## CamCraftLabs#1106 - A dash between a word and a value

**Decided.** `findings::bidi` leaves a dash outside the marked part when it touches a letter of the right-to-left script: `ב-3 mm` ("in 3 mm") marks `3 mm`, and `3-محاور` ("3-axis") marks nothing. One dash only: in `ב--3 mm` the second is the sign. After a space, a comma or a maqaf a dash is a sign, as before. The minus sign `−` (U+2212) and `+` are always signs. A quote that closes a name is no inch mark: `"קדח 3"` ("hole 3") does not mark `3"`; of two quotes in a row the first is the inch mark. `bidi::unmarked` names the texts of a page that get no marks because of an entity that is not ours, and the tests of the four pages ask for it.

**Why.** Hebrew and Arabic write a preposition joined to the number. With the dash in the marked part, a browser drew `-3 mm`, which a shop reads as a negative value.

**Dropped.** A list of the prepositions of each language: a noun before a dash (`3-axis`) has the same fault. A refusal of the joined form in the check of a translation: it is the normal way to write it.

**Cost to change.** Low: one function with its test rows. A catalog text that puts a value which can be negative directly after a word must write a space or a maqaf before the value: with a word directly before `-0.375` the two readings look the same, and the dash is taken as the joining one.
