<!-- provenance: result of the web check of the doubtful Italian words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Italian

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/it.md](questions/it.md)
(25 cards).

| Terms looked up | 108 |
|---|---|
| have a word from two publishers (`high`) | 29 |
| from one publisher (`medium`) | 19 |
| only a translated page, a near sense or a weak page (`low`) | 52 |
| nothing found | 8 |
| pages and documents cited | 115 |

## What changed in the older rows

No older row changed.

Every new word is in `it-web.tsv`.

## The hints of the second model

39 hints: 0 right, 22 partly right, 4 wrong, 13 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Wrong*: the pages use our word. *Open*: no usable page.
The verdict is that of the second reader; where the first one saw it in another way, the last column says so.

### Wrong: the hint, not our word

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| frame member | Membro strutturale | membro strutturale (high), elemento strutturale (low) | Two Italian CAD companies (Formame, Nuovamacut) use 'membri strutturali' in running text for exactly this. 'Elemento strutturale' is also right: it is the command name and is used on the same Nuovamacut page. 'Profilo strutturale' was not met. |
| rack | dentiera | dentiera (high), cremagliera (medium) | Elesa, an Italian maker, writes 'Una cremagliera (detta anche dentiera)' on p. 999 and 'coppie pignone / dentiera' on p. 997. It also means dentures (EU nomenclature), and cremagliera is the main word. |
| retract | ritiro | disimpegno (low), retrazione (low), ritiro (low) | HEIDENHAIN uses it for exactly this: 'Senza la funzione M140 il controllo numerico non esegue alcun ritiro' (English 'retraction'), with 'movimento di ritiro' and 'lunghezza di ritiro'. Disimpegno and retrazione are also used. |
| mirror | specularità | istanza specchiata (low), specchiatura (low) | HEIDENHAIN uses specularità for the mirroring function of the control (cycles manual PDF p. 244, English 'Mirroring'), so it is a CAM/CNC word and not only an optical one. It does not name a mirrored CAD copy; Onshape says specchia, specchiatura and istanza specchiata there. (First reader: partly.) |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| setup | IMPOSTAZIONE | piazzamento (high), attrezzaggio (low) | In the HEIDENHAIN setup manual impostazione means a setting, or the act of setting a datum ('Impostazione origine'); for one clamping it uses piazzamento ('in un unico piazzamento' = 'in a single setup'). So the word touches the zeroing only; piazzamento should lead. Attrezzaggio, offered as better, was seen only for preparing the machine. |
| feed | velocità di alimentazione | avanzamento (high), velocità di avanzamento (low) | All feed-rate pages I opened say avanzamento or velocità di avanzamento. In the machine manuals alimentazione was seen for supply voltage, coolant supply and power supply, and in the EU Machinery Regulation also for feeding material to the tool. The phrase velocità di alimentazione does not occur in any of the Italian manuals. |
| joint | cerniera | - | The only place seen is the EU Combined Nomenclature, PDF p. 560: 'Cerniere di ogni specie' = 'Hinges'. That fits a hinge-type joint at most, not the general CAD joint or a weld joint. No page I opened shows the CAD or weld sense, so nothing read confirms giunto for it either. (First reader: open.) |
| round | Arrotondato | arrotondamento (low) | In the manuals arrotondato is the adjective 'rounded' ('angoli arrotondati', 'raccordo fortemente arrotondato'). For the feature the pages use the noun arrotondamento (HEIDENHAIN RND, CAD3D.it). Tondo for 'circular' was not checked on any page. |
| home | casa-base | origine macchina (low), punto di riferimento (low), punto zero macchina (low) | nothing read proves casa-base wrong, but no page opened has it and a search of the Italian manuals found none. The HEIDENHAIN manual says punto di riferimento for the point the axes go to at start-up (PDF p. 178), punto zero macchina for the coordinate origin (PDF p. 218) and posizione base for the home position of the axes (PDF p. 150). The first better fits our meaning than zero macchina. |
| datum | linea di riferimento | elemento di riferimento (low), riferimento (low) | its better words hold, since Formlabs uses riferimento and elemento di riferimento for a GD&T datum and defines it as a point, a line or a plane. So linea di riferimento is at most the line kind and too narrow. No page opened shows the claimed sense 'leader line', and a search of the Italian manuals found no linea di riferimento. |
| wear | logoramento | correzione usura (low) | The pages opened use usura for tool wear and 'correzione usura' or 'offset di usura' for the correction. Logoramento was not met in the Italian manual texts searched, but nothing read says it is wrong. 'Correttore usura' was not met either. |
| part | pezzo di macchina | pezzo finito (high), parte finita (low), pezzo (low) | The pages use pezzo, pezzo finito and parte finita. 'Pezzo di macchina' was not met in the Italian manual texts searched, but nothing read shows it to be wrong; our other word pezzo is supported. |
| boundary | limitazione | limitazione (low), limite (low) | HEIDENHAIN uses limitazione for a geometric boundary frame (English edition: boundary), so it is not only an abstract restriction. It is a fixed frame in one control's cycle, not shown for a free CAM curve; confine and delimitazione were not met. (First reader: wrong.) |
| entry | inserimento | entrata (low), ingresso (low), inserimento (low) | HEIDENHAIN uses it for the drill moving into a pilot hole (PDF p. 219, English 'moving into'), so it can be a tool movement. That is a hole, not material; entrata and ingresso came closer on the pages read. |
| pattern | sagoma | ripetizione (low), sagoma (low) | HEIDENHAIN uses 'sagoma di punti' for a point pattern on a circle or on lines (PDF p. 135, 138), so the hint goes too far. This is one control's wording for positions; for CAD copies Onshape says ripetizione. |
| vise | morsa da macchina utensile | morsa (medium), morsa da macchina (low), morsa per macchine utensili (low) | Not met in this exact form, but Hoffmann has the near-identical 'Morsa per macchine utensili' as a product type. CNOS-FAP says just morsa, Röhm 'morse da macchina'. |
| drill | punta da trapano | foratura (medium), punta (medium), punta elicoidale (low) | Met only in the EU nomenclature, for masonry ('Punte da trapano per muratura'), which leans towards the hint but does not prove it wrong. CNOS-FAP says punta and punta elicoidale; it cannot name the operation, which is foratura. |
| exit | estrazione | estrazione (low), uscita (low) | HEIDENHAIN uses it for the drill coming back out of the hole (PDF p. 219, English 'retracting from the hole'), so it is not only mold ejection. It is not the cutter leaving the material; uscita is the closer word. |
| teeth | dentatura | denti (high), taglienti (medium), dentatura (low) | CNOS-FAP uses it for the toothing of a saw blade or file as a whole and HEIDENHAIN for that of a gear, while the single teeth are denti in both. Related, but not the plain plural 'teeth'. |
| peck | foratura profonda universale | scarico trucioli (low) | It is HEIDENHAIN's name for cycle 205, in English UNIVERSAL PECKING, so it does mean pecking. As the title of one cycle it is too narrow for the general term. |
| corner radius | raggio di arrotondamento sugli spigoli | raggio sullo spigolo (medium), raggio d'angolo (low), raggio dell'angolo (low), raggio di arrotondamento su spigolo di utensile (low) | HEIDENHAIN has nearly the same phrase for the tool: 'Raggio di arrotondamento su spigolo di utensile' (English 'Corner radius of the tool'). Our plural form was not met; for the part HEIDENHAIN says raggio dell'angolo. (First reader: wrong.) |
| snap arm | braccio a scatto | braccio a sbalzo (low) | Nothing read shows our word to be wrong, but neither page has it. Formlabs says braccio a sbalzo and Xometry trave, so braccio holds and the qualifier differs. Neither linguetta elastica nor braccio elastico was met. |
| vent land | labbro dello sfogo | sfiato (low) | Labbro and sfogo are on neither vent page; both say sfiato and describe the shallow length without a name of its own. That leans towards the hint, but it does not prove our word wrong, and tratto di sfiato was not met either. (First reader: open.) |
| feeder | alimentatore | materozza (high) | 'Never a casting feeder' goes too far: the foundry supplier JODOVIT uses alimentatori for feeder sleeves. But for the metal reservoir both foundry pages say materozza, and HEIDENHAIN's alimentatore is a power supply. Materozza should lead. |
| control dialect | dialetto del controllo | dialetto (low) | CalibroPro uses dialetto for exactly this ('Ogni controllo numerico … parla un dialetto diverso', 'dialetto Fanuc'), so the image is natural in Italian. The full phrase dialetto del controllo was not met, and the only source is a one-person site. (First reader: wrong.) |
| air cut | taglio in aria | a vuoto (low), prova a vuoto (low) | The word exists: HEIDENHAIN has 'tagli in aria', but for wasted moves without material, not a trial run. For the trial the pages say prova a vuoto or provare a vuoto. The offered passata a vuoto is wrong here: HEIDENHAIN uses it for a spring pass in threading. |

### Open

component (*organo di macchina*), collet (*bussola di chiusura*), plate (*lamiera grossa*), assembly (*complesso*), shaft (*albero di rotazione*), spot drill (*foratura a punti*), cut-off (*tranciare*), nose radius (*raggio di arrotondamento sugli spigoli*), roughness (*ruvidità*), unfold (*Spiega*), boring bar (*sbarra di alesaggio*), machining intent (*intento di lavorazione*), overburn (*sovracorsa di chiusura*).

## Texts of the guides to redo

None: no segment of the translated guides has a word that both readers call wrong and a better one with a source.

## Nothing found

joint, condition, roll, burn, skin, flush, machining intent, overburn.

These terms have no row: no usable page, or only a word that the page uses in another sense. A word can still exist.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- Rows that are `low` because the word is narrower than the term, or one spelling of it, and would be the only word that the
  check accepts: bore *alesatura* (the operation, not the hole),
  orbit *orbitazione* (EDM, not the view), reach *lunghezza utile* (the tool, not the axis), square *squadratura* (squaring a
  block, not "at 90 degrees"), true *centraggio*, *centrato* (centring, not running without wobble).
- No row rests on a site that refuses automated readers. The robots.txt files were compared after the reading: some pages of
  such sites had been opened by then. Their claims were removed, and the sites are named below.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second
  publisher beside a page written in the language. This holds for the free HEIDENHAIN and RÖHM manuals too, which were read
  beside their English editions.
- Claims of the first reader without a row, because the second one did not find the word there or could not open the page: 3.
- [rejected-senses.tsv](rejected-senses.tsv) refused *rampa* for ramp from HAAS-IT-MILL-2025 p. 329, where the word is the rise of the arc into a milled thread. The pages read do use it in the wanted sense (IT-HEIDENHAIN-TNC7-PROGRAMMING-AND-TESTING PDF p. 244; IT-CAM-PRO section Cicli di sgrossatura 2,5D), so the record was removed in CamCraftLabs#1310 and *rampa* has two `low` rows here: one page is a translation and the other may be one.
- Left out: `calibropro.com`, *Tornitura CNC: come funziona, operazioni, parametri e tolleranze*: a private page or blog with no company, school or publisher behind it; the page also shows signs of machine writing.
- Left out: `cncfacile.it`, *Velocità di Avanzamento in Fresatura*: the page shows signs of machine writing.
- Left out: `help.graphisoft.com`, *Orbita (Navigazione in 3D)*: robots.txt refuses automated reading.
- Left out: `mapal.com`, *Alesatura, barenatura*: robots.txt refuses automated reading.
- Left out: `patents.google.com`, *Utensile a troncare con inserto tagliente*: put online by a third party, or a site for anybody's posts.
- Left out: `www.cad3d.it`, *Raccordo vs smusso: una guida tecnica completa*: the page shows signs of machine writing.
- Left out: `www.paulettabruno.it`, *Tecniche di Elettroerosione: Processi, Applicazioni e Vantaggi*: the page shows signs of machine writing.
- Left out: `www.tecnoedm.com`, *Quando conviene l’elettroerosione a tuffo per stampi e particolari complessi*: the page shows signs of machine writing.
- Left out: `www.tecnoutensilidecca.it`, *HSM e fresatura trocoidale: quando usarle*: the page shows signs of machine writing.
- Left out: `www.tormeccanica.com`, *Elettroerosione a Tuffo: Precisione e Finitura Superficiale nella Realizzazione di Stampi *: the page shows signs of machine writing.
- The robots.txt files of `www.formame.it` and `www.panozzonline.it` did not answer on the day of the reading. They were read on
  2026-12-25, and they allow the cited pages.
