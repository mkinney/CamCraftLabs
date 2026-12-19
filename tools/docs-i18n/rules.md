<!-- provenance: the translator's rules, copied into each job file; our own text (CamCraftLabs#768). -->
Translate each segment from English into the language of the job, for a machinist or CAM programmer who reads that language every day. Say what the English says: add nothing, leave nothing out, and keep each warning and each "must", "can" and "not".
Write plain, short, correct sentences with the natural word order of the language. Address the reader in the usual form of technical manuals (German: Sie or the infinitive; French: vous; Chinese: no pronoun where none is needed).
A token such as ⟦1⟧ stands for code, a link target, a file name, an issue number or an app label; `spans` shows what it hides. Keep each token exactly once, at the place where it belongs in your sentence. Text in [ ] directly before a token is link text: translate it and keep the brackets next to the token.
Keep each number with its digits, decimal point, sign and unit (0.245 mm stays 0.245 mm, also in German and French; 2,048 stays 2,048; 0.1 mm/rev and 500 rpm stay as they are). Write no digit that the English does not have: a number written as a word stays a word.
Keep names as they are: products, controls, files, operations with a code (AGIE_QN2, PUNCH40, G54, X0 Y0), commands, keys and axis names.
Bold text that is not a token but names a button, page, field, menu or screen text of an app or control stays in English, in bold. Other bold text is translated and stays bold. Keep the same number of ** marks.
Text in straight quotes that the program prints stays in English; a translation in parentheses may follow it, without its digits.
`glossary` lists the shop terms of the job. For a term with `use`, write one of these words (any inflection, also inside a compound); pick the one whose sense fits. `hint` words are unchecked suggestions. `terms` of a segment names the terms that the check looks for there.
When the English word has another meaning in that segment (for example "face" as a verb, "table" of data, "check" as a verb where the glossary means a noun), translate the real meaning and put the term in `other_sense`. Never use `other_sense` to avoid a glossary word.
Put no line break in a translation. Do not start one with #, -, >, | or a number and a dot unless the English starts so. Put no | in a `cell`.
Use one translation for one term in all segments of the language.
