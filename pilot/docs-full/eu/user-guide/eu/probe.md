> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/probe.md>.

# Zunda-eragiketa: non gordetzen duen emaitza postprozesatzaile bakoitzak

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

Zunda-eragiketak pieza ukitze-zunda batekin ukitzen eta neurtzen du. **Bore** eta **Boss** moduetan elementuaren zentroa neurtzen du X eta Y ardatzetan, baita X eta Y diametro-errorea ere: neurtutako zabalera ken diametro nominala, programaren unitatean (mm edo inch). Errore positiboak esan nahi du elementua nominala baino handiagoa dela, eta errore negatiboak txikiagoa dela.

Programak balio bakoitza kontrolaren parametro batean gordetzen du. Taulak postprozesatzaile bakoitzaren parametroak zerrendatzen ditu. Zulo batean edo abatz batean, zentroaren desbideratzeak lehen bi parametroak dira (X, gero Y), eta diametro-erroreak hurrengo biak.

| Postprozesatu | Zentroaren desbideratzea X, Y | Diametro-errorea X, Y | Non irakurtzen dituzun balioak |
|---|---|---|---|
| Tormach PathPilot | `#190`, `#191` | `#192`, `#193` | `DEBUG` lerro bat balio bakoitzeko, geldialdirik gabe |
| LinuxCNC | `#190`, `#191` | `#192`, `#193` | `DEBUG` lerro bat balio bakoitzeko, geldialdirik gabe |
| Fanuc | `#190`, `#191` | `#192`, `#193` | Neurketa soilik: `#3006` geldialdiak izendatzen ditu |
| Haas | `#190`, `#191` | `#192`, `#193` | Neurketa soilik: `#3006` geldialdiak izendatzen ditu |
| Doosan DNM | `#190`, `#191` | `#192`, `#193` | Neurketa soilik: `#3006` geldialdiak izendatzen ditu |
| Mach4 | `#190`, `#191` | `#192`, `#193` | Neurketa soilik: `#3006` geldialdiak izendatzen ditu |
| Mazak | `#190`, `#191` | `#192`, `#193` | Neurketa soilik: `M00` aurreko geldialdi-iruzkinak izendatzen ditu |
| Siemens 840D | `R90`, `R91` | `R92`, `R93` | Neurketa soilik: `M0` aurreko `MSG` mezuak izendatzen ditu |

- Haas postprozesatzailean, lehen parametroa postprozesatzailearen `probeResultVar` aukera da (190, ezartzen ez denean). Diametro-erroreak desbideratzeen ondoren datoz: `probeResultVar` 500 denean, `#502` eta `#503` dira. Aldagai komunetatik (`#100`-`#199`, `#500`-`#999`) kanpo edo ukipen-seinalearen (trip) aldagai batean eroriko litzatekeen balioa errefusatu egiten da postprozesatzen duzunean.
- Fanuc estiloko kontrolek (Fanuc, Haas, Doosan DNM, Mach4, Mazak) eta Siemens 840D kontrolak geldialdi batekin soilik erakusten dute mezu bat. Eragiketak piezaren zero-puntu bat ezartzen duenean, programa ez da gelditzen balioak erakusteko: irakurri parametroak kontrolaren aldagaien orrian.
- Diametro-errorearen berri ematen da, besterik ez. Ez du tolerantzia-probarik, eta ez du aldatzen ez piezaren zero-puntu bat ez erreminta-konpentsazio bat.
- Ardatz bakarrean neurtzen den arteka edo laukizuzen batek desbideratze bakarra eta diametro-errore bakarra ditu: Y ardatzeko arteka batean `#190` eta `#191` dira.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20probe.md%20%28eu%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20probe.md%20%28eu%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fprobe.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
