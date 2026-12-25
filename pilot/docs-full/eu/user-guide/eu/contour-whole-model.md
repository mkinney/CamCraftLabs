> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour modelo oso batean

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Aurpegirik edo ertzik hautatu gabeko **2D Contour** eragiketak pieza osoaren inguruan egiten du ebaketa. Pieza Top Z azpitik kanporantz hazten denean (sorbalda bat, maila bat, alaka bat), profilaketak beheragoko eta zabalagoko ingerada bakoitzari jarraitzen dio Bottom Z-raino.

## Ingerada berri bat Top Z-tik behera mekanizatzen da, mailaka

Profilaketak ez du pieza gordinaren ingerada ezagutzen. Piezaz kanpoko materiala Top Z-raino iristen dela jotzen du, edo pieza gordinaren goialderaino, pieza gordina Top Z-ren gainetik dagoenean. Aurretik ebakitako iraganaldi guztietatik kanpora iristen den ingerada Top Z-tik behera ebakitzen da, aldiko iraganaldi-sakonera bat jaitsiz. Ingerada berriaren lehen iraganaldia ez da inoiz materialean lurperatuta geratzen ingerada hori agertzen den mailan.

## Ia bertikala den alaka baten zerrenda mehea

Aurretik ebakitako iraganaldietatik kanpora 0.05 mm baino gutxiago iristen den ingerada ez da Top Z-tik behera mailaka mekanizatzen. Bere mailan bakarrik egiten zaio ebaketa. Iraganaldi horrek aurreko iraganaldietatik kanpoko zerrenda mehea ere ebakitzen du, Top Z-tik iraganaldiraino doan altuera osoan, ebaketa bakarrean.

Hori ia bertikala den alaka batean edo moldetik ateratzeko inklinazio txiki batean gertatzen da: orduan sakonera-tarte bakoitza 0.05 mm baino gutxiago hazten da. Neurtutako kasu bat: sakonerako mm bakoitzeko 0.02 mm hazten den alaka biribil batek, 2 mm-ko iraganaldi-sakonerarekin, 0.04 mm zabaleko zerrendak uzten ditu. Azken tarteak 20 mm-ko altuera duen zerrenda bat ebakitzen du, Top Z-tik Bottom Z-raino.

Ebaketa horren murgilketa erradiala 0.05 mm baino txikiagoa da, akabera-iraganaldi arin batean bezala, baina ebaketan dagoen ebaketa-zatiaren luzera osoan. Zure erremintak edo materialak hori jasan ezin badu, erabili iraganaldi-sakonera txikiagoa, edo egin alakaren ebaketa berezko eragiketa batekin.

## Profilaketak ematen dituen oharrak

- "the outline changes between Z a and Z b but has no floor level there" (ingerada Z a eta Z b artean aldatzen da, baina han ez du hondo-mailarik): bi sakonera-tarteren arteko horma batek ez du erreminta pieza ukitu gabe egon daitekeen mailarik. Horma horren ebaketa ez da egiten. Erabili iraganaldi-sakonera txikiagoa.
- "the ring at (x, y) has no floor level between Z a and Z b" (x, y puntuko eraztunak ez du hondo-mailarik Z a eta Z b artean): gauza bera, beste ingerada batzuen ebaketa egiten duen tarte bateko ingerada baterako.
- "stock stays near (x, y) between the sweeps of two outlines" (materiala geratzen da x, y inguruan, bi ingeradaren ekortzeen artean): profilaketak ez du kentzen bi ingeradaren inguruko iraganaldien arteko materiala.
- "levels below skipped" (beheko mailak saltatu dira): ingerada bat piezaren material solidoaren gainean amaitzen da, eta ondorengo tarte batek ere ez du haren azpiko mailen ebaketarik egiten. Pieza sekzionatu ezin den lekuan, ordea, profilaketa han gelditzen da eta arazoa berariaz izendatzen du. Beherantz estutzen den zulo batek ez du horrelako oharrik ematen: zulo estuagoaren ebaketa hurrengo tartean egiten da.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
