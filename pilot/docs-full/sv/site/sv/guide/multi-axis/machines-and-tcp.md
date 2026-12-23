+++
title = "Maskiner, kinematik och TCP"
description = "Maskiner med bord-bord, huvud-huvud och lutningsbart huvud, vilka axelgränser som gäller och vad varje postprocessor gör med lutade rörelser."
weight = 1
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## Vad en maskinfil talar om för CamCraft

Maskinfilens träd `parts` anger varje axel i den ordning den rör sig. En roterande del har en riktning `axis` (linjen den vrids kring), ett rörelseområde `travel` i grader och delarna under sig. Tre saker följer av det:

- **Lutar maskinen verktyget?** CamCraft besvarar detta geometriskt. En maskin kan luta om någon rotationsaxel anger en riktning som inte är Z-kolumnen. Ett C-bord (axel längs Z) lutar ingenting. En rotationsaxel utan angiven riktning räknas som att den inte lutar någonting: en förmåga måste anges, den förutsätts aldrig.
- **Vrider rotationsaxeln arbetsstycket eller verktyget?** En rotationsaxel som har huvudet under sig i trädet vrider verktyget; en utan vrider arbetsstycket. [Kontrollen av svängningen vid indexering](@/guide/multi-axis/checks.md) gäller endast rotationsaxlar som vrider arbetsstycket.
- **Vilka gränser gäller?** Varje rotationsaxels rörelseområde bedöms för varje rörelse, och linjäraxlarna bedöms mot sina egna slaglängder.

## Maskiner med bord, huvud och lutningsbart huvud

- **Bord-bord eller enbart bord (ett vaggbord eller ett bord för en 4:e axel).** Rotationsaxeln vrider arbetsstycket. De medföljande `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` och `haas-vf2-hrt210.mch` har vardera ett A-bord kring X. Exemplets vaggbord `ac-trunnion-mach4.mch` har A kring X som bär en C-skiva; dess värden är påhittade. Detaljen sitter på rundmatningsbordet, så arbetsoffsetet måste ligga på rotationsaxelns centrumlinje (se [Indexerad bearbetning](@/guide/multi-axis/indexed.md)).
- **Huvud-huvud eller lutningsbart huvud.** Rotationsaxlarna bär spindeln, så detaljen står stilla. `tilthead.mch` är en sådan: A kring X, därefter B kring Y och sedan huvudet, var och en begränsad till -120..120 grader.
- **Fräs-svarv (drivna verktyg).** `millturn.mch` har en C-axel kring Z. Det är en rotationsaxel på spindeln för arbete med drivna verktyg och rotationsbearbetning, inte en lutning.

Varför det spelar roll:

- **Räckvidd.** Maskinkontrollen bedömer de beräknade vinklarna för rotationsaxlarna mot deras rörelseområden och de linjära rörelserna mot deras slaglängder.
- **Vilka gränser gäller.** En maskin vars enda rotationsaxel går kring X bedöms via verktygsaxeln: en angiven ställning som A0 B180 läses som dess A180. För en kedja som stöds, med A kring X och B kring Y, löser CamCraft vinklarna för de rörliga lederna i den ordning som maskinfilen anger. Postprocessorn, kontrollen av rörelseområdet och uppspelningen använder samma lösning.
- **Singulariteter och grenbyten.** Den A/B-lösare som stöds behåller de rörliga ledernas föregående tillstånd och avvisar en skärande rörelse som kräver ett grenbyte. Detta är inte en modell av varje styrsystems dynamik för rotationsaxlarna. Provkör programmet i styrsystemets simulering och kontrollera maskinens verkliga gränser.

## TCP, RTCP och utan TCP

TCP (även kallat RTCP eller TCPM) är styrsystemets läge där den programmerade punkten är verktygsspetsen, och styrsystemet flyttar linjäraxlarna så att spetsen hålls kvar på banan medan rotationsaxlarna vrids. Utan det måste programmet innehålla de kompenserande linjära rörelserna. `tormach.cps` och `haas.cps` beräknar dem för ett A-bord kring X. `mach4.cps` stöder indexerad bearbetning med AC-vaggbord; den avvisar simultan rörelse i rotationsaxlarna.

Postprocessorn läser `machine.rtcp` från maskinfilen (sant när en rotationsaxel anger en riktning som avviker från Z) och gör följande:

| Postprocessa | Lutade rörelser |
|---|---|
| `fanuc.cps` | Med `machine.rtcp` sant aktiveras `G43.4 H<tool>` en gång per verktyg och rotationsaxelorden skrivs modalt. Avvisar (räknad varning, postprocessningen spärras) en lutning på en maskin utan lutningsbar rotationsaxel, en bokstav som maskinen inte anger någon rotationsaxel för, en lutning inom en grupp med fasta cykler och en ensam rotationsaxel som anges längs -X. |
| `doosan-dnm.cps` | Samma `G43.4`-förfarande när `machine.rtcp` är sant. När det är falskt indexerar ett förfarande utan TCP endast ett A-bord: det kräver koder för att ansätta och lossa rundmatningsbordets klämma, deklarerade av maskinen eller postprocessorns alternativ, och avvisar B- och C-ord. |
| `tormach.cps` | Ingen TCP. Ett A-bord kring X indexeras mellan operationerna; en A-axel som vrider sig inom en operation skrivs i `G93` med de X Y Z-rörelser som postprocessorn beräknar. Se [Indexerad bearbetning](@/guide/multi-axis/indexed.md) och [Kontinuerlig 4-axlig bearbetning](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Ingen TCP. Ett A-bord kring X indexeras mellan operationerna; en A-axel som vrider sig inom en operation skrivs i `G93` med de X Y Z-rörelser som postprocessorn beräknar; all annan lutning avvisas. Se [Indexerad bearbetning](@/guide/multi-axis/indexed.md) och [Kontinuerlig 4-axlig bearbetning](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Ingen TCP. Indexerar en AC-vagga av typen bord–bord med uppmätta vridcentrumdata. Avvisar simultana rörelser med rotationsaxlarna. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Avvisar alla lutade rörelser: dessa postprocessorer har ingen RTCP-utmatning. |
| `carvera.cps` | Avvisar alla lutade rörelser: postprocessorn är 3-axlig. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Postprocessorer för svarv; `fanuc-lathe.cps` hanterar avsnitt med drivna verktyg och C-axel och avvisar A/B-ord. |

En avvisad lutning är en räknad varning som spärrar postprocessningen, så den kan inte obemärkt slinka in i en fil.

### När ditt styrsystem saknar TCP

Använd en postprocessor som stöder maskinens faktiska konfiguration. Utan TCP stöder `tormach.cps` och `haas.cps` kontinuerlig bearbetning med A kring X, medan `mach4.cps` endast stöder indexerad AC-bearbetning. Utvidga inte dessa lägen till någon annan uppställning av rotationsaxlar.

I förfarandet utan TCP i `doosan-dnm.cps` skrivs den första indexeringen ut uttryckligen även när den är A0, också efter ett verktygsbyte. Postprocessorn behöver deklarerade koder för att ansätta och lossa rundmatningsbordets klämma. Kontrollera kraven för den valda postprocessorn innan du använder dess utdata.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
