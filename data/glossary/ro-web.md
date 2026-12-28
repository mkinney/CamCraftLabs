<!-- provenance: result of the web check of the doubtful Romanian words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Romanian

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/ro.md](questions/ro.md).

| Terms looked up | 177 |
|---|---|
| have a word from two publishers (`high`) | 28 |
| from one publisher (`medium`) | 63 |
| only a translated page, a near sense or a weak page (`low`) | 43 |
| nothing found | 43 |
| pages and documents cited | 45 |

## What changed in the older rows

None: no single-source row was refuted by a word from two publishers.

Both readers think that these words are wrong too, but the rows stay as they are:

- datum, *punct de referință*: two sources of its own: HEIDENHAIN, RO-DICT-MECH-METAL

Every new word is in `ro-web.tsv`.

## The hints of the second model

48 hints: 20 right, 13 partly right, 0 wrong, 15 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Open*: no usable page. The verdict is that of the second reader.
In the last column "I" is the first reader, who may name a page that was dropped later (see the notes).

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| reach | capacitatea de a ajunge | lungime activă (low) | A tool data sheet calls the usable necked length lungime activă, not the proposed lungime utilă; the reach of an axis was not found. |
| condition | regim de așchiere | none | The Cluj course uses regim de așchiere for milling data, but no page with the EDM word was found. |
| lead | lead | intrare/ieșire (medium) | The Cluj guide says intrare/ieșire for the moves; the web pages read did not name the thread lead. |
| index | rotește obiectul | divizare (high) | The Cluj course has cap divizor and mișcarea de divizare; indexare was not seen. |
| spline | arbore canelat (toothed shaft only) | spline (medium) | The Cluj CAD course writes Spline for the free curve; no web page on the toothed shaft was read. |
| boss | boss | bosaj (high) | The Cluj guide has bosajul găurii, but the proposed proeminență was seen only for a spherical bulge. |
| chuck | platou cu bacuri | universal (high), mandrină (medium) | The Cluj course and Hoffmann call the lathe chuck universal; mandrină is the drill chuck. **Second reader:** Universal is right for the lathe chuck, but no opened page shows what platou cu bacuri means, so the claim about independent jaws is unproven. Mandrină is not only the drill chuck: the RADU course also writes 'mandrina universal' for work holding. |
| lead-out | îndepărtare | ieșire (medium), retragere (medium), îndepărtare de contur (low) | HEIDENHAIN does use îndepărtare de contur for the exit path, so the claim is too strong, but the Cluj guide says ieșire or retragere. |
| undercut | contraînclinare | subtăiere (high) | T&T, Meusburger and HEIDENHAIN use subtăiere; contrapantă was not seen. **Second reader:** Subtăiere is proved by T&T, Meusburger and HEIDENHAIN; that contraînclinare is not used in mould shops rests only on not having seen it. |
| peck | ciocănire | găurire pas cu pas (medium), ciocănire (low) | HEIDENHAIN does print Cicluri pentru ciocănire, but a Romanian programming book calls G83 găurire pas cu pas. |
| countersink | Frezare conică | adâncire (low), zencuire (low) | The Cluj guide has adâncire for a cylindrical or conical enlargement; HEIDENHAIN lists zencuire among the hole cycles; neither uses frezare conică. |
| gate | dig | dig (low), gură de alimentare (low), punct de injectare (low), punct de injecție (low) | A Chișinău master thesis has a chapter Proiectarea digurilor after the feed system, so dig is used, but only one publisher shows it and others say punct de injectare. **Second reader:** Same verdict, but the evidence for dig is only a contents heading without a definition. |
| assist gas | gaz de asistență | gaz asistant (medium), gaz de tăiere (medium), gaz de asistență (low), gaz de debitare (low) | Atlas Copco uses it in a heading, so it is not wrong, but TRUMPF says gaz de debitare and a Brașov thesis gaz de tăiere. |

### Right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| face | față a suprafeței | strunjire frontală (high), față (medium), frezare plană (medium) | The Cluj CAD course calls the face of a solid simply față; no page read had the longer phrase. |
| setup | amplasare | prindere (high) | A Bucharest paper, a Cluj CNC guide and a trade magazine all call a setup prindere; the guide uses amplasarea only for placing the origin. |
| stock | material de bază | semifabricat (high) | Two schools use semifabricat for the CAM stock; material de bază was not seen for it. |
| body | corpul obiectului | corp solid (medium) | The Cluj CAD course writes corp solid and corpuri for the bodies of a part (one publisher). |
| fit | toleranţă | ajustaj (high) | Courses from Iași and Cluj define ajustaj as the fit and keep toleranță as a separate notion. |
| feed | viteza de deplasare a sculei | avans (high), viteza de avans (medium) | The Bucharest paper, the Cluj guide and the programming book use avans and viteză de avans. |
| jaw | Gheară | bac (high) | A Cluj course and Hoffmann use bacuri for chuck jaws, and Hoffmann uses it for vise jaws as well. |
| clearance | înălțime de lucru sigură | plan de siguranță (medium), înălțime de degajare (low) | The Cluj CNC guide says planul de siguranță and the HEIDENHAIN manual says înălțimea de degajare. |
| wire | fir metalic pentru EDM or sârmă | fir (high), sârmă (high) | Pages use plain fir, and sârmă when they explain what the electrode is. |
| block | block | bloc (low) | The HEIDENHAIN manual writes bloc and blocuri NC throughout; frază was not seen on a web page. |
| work offset | work offset | decalare de origine (low), originea piesei (low) | Pages use originea piesei for the point and the HEIDENHAIN manual decalare de origine for the shift; none kept the English phrase. |
| bore | darea unei găuri | alezare (high), strunjire interioară (medium) | The Cluj guide and the programming book use alezare for finishing a hole with a boring bar. |
| rest | adaos de prelucrare | material rămas (medium), material rezidual (low) | The Bucharest paper uses it for a finishing allowance, while a trade article calls material left by a larger cutter materialul rămas. |
| travel | călătorie pe axe | cursă (low) | A KNUTH data sheet and T&T articles give axis travels as cursă, curse. |
| datum | punct de referință | bază de referință (high) | Courses from Iași and Cluj call the datum bază de referință, which can be a point, axis or plane. |
| cavity | matriță | cavitate (high), cuib (medium) | Several mould papers use matriță for the whole mould and cavitate or cuib for the cavity. |
| flush | lichid dielectric | spălare (low) | A trade article says spălare for the flushing, and the Cluj course uses lichidul dielectric for the fluid that does it. |
| flat pattern | lungime desfășurată | desfășurată (medium) | The Cluj CAD course calls the flat shape for laser cutting desfășurată (one publisher). |
| pattern | model | multiplicare (medium) | The Cluj CAD course explains Pattern as multiplicare after a tipar and uses model for the whole part (one publisher). |
| wire EDM | electroeroziune | electroeroziune cu fir (high) | Bucharest, Cluj and Meusburger pages all add cu fir, and Meusburger lists sinker EDM separately. |

### Open

chain (*chain*), roll (*rostogoli*), mesh (*caroiaj*), countersink (*zencuitor*), core pin (*știft de miez*), edge gate (*dig lateral*), fan gate (*dig în evantai*), tunnel gate (*dig tunel*), tab gate (*dig cu limbă*), pin gate (*dig punctiform*), floor edge (*muchia fundului*), overcut (*tăiere excesivă*), overburn (*depășirea punctului de pornire*), jet lag (*întârzierea jetului*), slug (*piesă căzută*).

## Texts of the guides to redo

Segments of the translated guides (`pilot/*/memory/ro`) whose English text has the term and whose translation still has the old
word. A list only, nothing in the guides was changed. The word can stand there in another sense: read each one.

| Term | Old word | New word | Segments | Pages |
|---|---|---|---|---|
| rest | adaos de prelucrare | material rămas | 1 | guide/operations/operations-edm |
| datum | punct de referință | bază de referință | 8 | guide/check-and-post/order-of-operations, guide/check-and-post/posting, guide/fundamentals/surface-finish, guide/multi-axis/operations-multiaxis, guide/operations/operations-edm, guide/reference/post-processors |
| pattern | model | multiplicare | 28 | guide/automate/mcp, guide/fundamentals/proving-out, guide/fundamentals/surface-finish, guide/getting-started/first-continuous-4axis-part, guide/getting-started/workflows, guide/multi-axis/continuous-4-axis, and 5 more |
| wire EDM | electroeroziune | electroeroziune cu fir | 12 | guide/check-and-post/machines, guide/check-and-post/posting, guide/model-to-machine, guide/operations/operations-2d, guide/operations/operations-edm, guide/set-up/setups |

## More sources, 2026-12-27 (CamCraftLabs#756)

A pass over the terms that had no good source, most of them the product terms and the ranks from 301. The two readers and the
rules are those above. Words of the first reader that the second one refused are in the table of rejected words or left out.

- Foundry and plastics have different words for one English term; both rows stay, and the note names the sense: *sprue* `picior de turnare` and `canal principal de injecție`.
- The Cluj CNC course has no diacritics, and other pages have ş and ţ with a cedilla; the rows have the correct letters.
- That course gives G70 and G71 for *inch* and *metric*, not G20 and G21.
- `Lungimea filetului` is `low` for *thread depth*: the page means the length of a thread, on screws too. `Deplasare cu avans` is not offered for *feed move*: the course uses it for the rapid move as well.
- Refused us: `dspace.upt.ro` (its robots.txt names our reader; one file was fetched before this was understood, it was not opened, and nothing comes from it) and `mec.gov.md`.
- Lowered in the review, because each would be the only word that the check accepts and make another right word an error: *start point* `punct de start` (the guides write `punct de pornire`), *runner* `canal de curgere` (plastics only), *injection molding* `injectare în matriță`, *full thread* `filet cu spire complete` (the shorter form is right too), *junction* `îmbinare` (any joint) and *punch* `poanson` (the bending tool only). The rows stay as `low`.
- *mold* (rank 399) has a second word now, for CamCraftLabs#1502: `formă de turnare` from RO-TUIASI-TURNARE PDF p. 29, the casting mold, beside `matriță` (sense: injection mold), so the word of an injection or pressing mold and the word of a casting mold are both accepted.

## Nothing found

chain, condition, tabs, roll, burn, skim, gouge, skin, spring pass, gauge length, containment, rest machining, setup sheet, mesh, edge gate, fan gate, tunnel gate, tab gate, pin gate, floor edge, overcut, overburn, jet lag, slug, slider, lifter, shut-off, living hinge, snap fit, rotational molding, silicone mold, sink mark, cut height, torch height control, wire guide, wire offset, taper tap, plug tap, bottoming tap, bend allowance, bend relief, canned cycle, feed move.

This says that the readers found no usable page, not that no word exists.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- PDF files over 10 MB, encrypted files, and sites that refuse automated readers or answered 403 were not read.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second publisher beside a page written in the language.
- No word that the native reader settled was changed. Where the pages have another word, the note of the row says so.
- *gate*: `dig` stands only in a contents heading of one thesis, so its sense is an inference.
- *datum*: `punct de referință` has two sources of its own, so it stays beside `bază de referință`.
