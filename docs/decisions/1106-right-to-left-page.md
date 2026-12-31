---
issue: 1106
summary: "a value in a right-to-left text keeps its order: one Rust module marks it, in the pages with <bdi> and in the web answer with isolate characters"
---

## CamCraftLabs#1106 - The page that Arabic needs first

**Decided.** One module, `findings::bidi`, finds the parts of a right-to-left text that keep their own order: a signed number, a range, a value with its unit, a rule id, a source. The static pages (machinability report, worksheet, mold report, plugin panel) put `<bdi dir="ltr">` round each part and `dir="rtl"` beside the language. The JSON answer of the two web pages gets the isolate characters U+2066 and U+2069 instead, because the page writes its texts with `textContent` and takes no markup. The answer changes only in a right-to-left language, and only in texts with letters of such a script; the file's name, the STEP text and the pictures stay as they are. The styles of the results name start and end, not left and right.

**Why.** In a right-to-left text a browser draws `-0.375` as `0.375-`, `1-5` as `5-1` and `0.5 mm` as `mm 0.5` (Unicode Standard Annex #9). A shop would read another value than the check gave. A translator cannot repair that in each text of a catalog without a miss, so the output does it for all texts.

**Dropped.** Isolate characters in the catalogs: each translator must remember them, and the check of a translation against its English would have to allow them. The same rules a second time in JavaScript: two copies drift apart. `dir="rtl"` for the whole web page: its own words are English.

**Cost to change.** Low: the rules are in one module with its tests. A reader of the web answer that compares a translated Arabic text must know the isolate characters; ids, codes and numbers never have them.
