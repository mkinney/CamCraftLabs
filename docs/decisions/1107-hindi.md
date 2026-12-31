---
issue: 1107
summary: "Hindi completes both Moldability catalogs; the shop words are the English ones in Devanagari (मोल्ड, गेट, ड्राफ्ट) as the glossary has them; one word per thing in senses/hi.json, no counted forms"
---

<!-- provenance: decision record for the Hindi Moldability catalogs (CamCraftLabs#1107); our own text. -->
## CamCraftLabs#1107 - Moldability in Hindi

The format, the checks and the review of a catalog are decided in [1107-moldability-locales.md](1107-moldability-locales.md).
This file records what the Hindi PR adds.

**Decided.**

- *Words* are in `scripts/plugin-text/senses/hi.json`, each with its gender, because verbs and adjectives follow it.
- *A word that both plugins use is Machinability's* (`scripts/plugin-text/words/hi.json`, [1106-hindi.md](1106-hindi.md)):
  *संकरा*, *अलॉय*, *एक्सपोर्ट*, *अधिकतम*, *पेज*, *हिस्सा* for a thick or thin section, *पतली विभाजक दीवार* for the wall
  between two holes, *ठीक करना* for to fix. `tests/hindi.rs` refuses most of the words that they replace.
- *The program ends a sentence with the danda*, also where it adds the end itself or takes the first sentence only.
- *Shop words are the English ones in Devanagari* (*मोल्ड*, *गेट*, *रनर*, *ड्राफ्ट*, *अंडरकट*), as `data/glossary` has them.
  Plain words are Hindi (*दीवार*, *छेद*, *कोना*, *सिकुड़न*).
- *To freeze is "जमना" and to cure "क्योर होना"*, because a text on silicone or epoxy means the second.
- *A stretch is "लंबाई में बढ़त"*, but for *टूटने तक खिंचाव* (elongation at break): *खिंचाव की दिशा* is the pull, and one
  word for both would mix them.
- *A void is "रिक्ति"*, never *छेद*, which is a hole that a tool or a pin makes.
- *No counted forms*: Hindi has two, one and other, like English, so `findings::plural` does not change.
- *Digits* are 0-9 and the decimal point stays, as in every other catalog. A sentence ends with the danda.
- *A letter with a dot is two signs* (Unicode NFC), so that a search finds each spelling; `tests/hindi.rs` holds it.
- *`tests/shop_words` gets two Hindi rows*: the plural *चूड़ियाँ* does not contain the glossary's *चूड़ी*, and its *समतल* is
  the CAD plane, where the plugin names the *पार्टिंग प्लेन*.

**Why.** Hindi is the next language of the issue after Bulgarian.

**Dropped.** *साँचा* for a mold: it is right Hindi, but the glossary has *मोल्ड*, and *साँचा* is also a die or a template.
Devanagari digits: a control does not read them.

**Cost to change.** A native speaker's correction edits the text and marks it `reviewed`, and the tool never replaces
such a text. Words that need a native eye first: *प्रवेश टेपर* (lead-in), *ढलाई का ठूँठ* (pouring stub), and
*कोर प्रिंट* and *चैपलेट* (core print, chaplet) in CAST-CORE-FLOAT.
