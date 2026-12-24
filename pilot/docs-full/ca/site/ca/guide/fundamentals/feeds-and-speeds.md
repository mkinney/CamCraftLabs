+++
title = "Avanços i velocitats"
description = "Velocitat de tall, avanç per dent, contacte i aprimament de la ferritja, i on els desa i els limita CamCraft."
weight = 1
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

L'avanç i la velocitat són els dos valors que decideixen si un tall és ràpid, net i viable: a quina velocitat gira l'eina i a quina velocitat es mou.

## Els principis

**Surface speed** és la velocitat a què el fil de tall avança pel material al diàmetre exterior de l'eina. Depèn del material de la peça i del material de l'eina, no de la mida de l'eina. L'**avanç per dent** (`fz`) és la quantitat de material que arrenca cada llavi en cada volta. Si és massa petit, el fil frega en lloc de tallar i es desgasta; si és massa gran, el sobrecarrega.

Les dues fórmules que els converteixen en valors de màquina:

- velocitat de gir del capçal: `n = Vc x 1000 / (pi x D)`, amb `Vc` en m/min, `D` en mm i `n` en rpm (en unitats en polzades, `n = Vc x 12 / (pi x D)` amb `Vc` en peus per minut i `D` en polzades);
- velocitat d'avanç: `vf = fz x z x n`, amb `z` com a nombre de llavis.

**Contacte.** El contacte radial (`ae`, l'amplada de tall) és la part del diàmetre que treballa lateralment dins del tall; el contacte axial (`ap`, la profunditat de passada) és la fondària. Una gran profunditat axial amb poc contacte radial és la manera habitual d'aprofitar tota la longitud de la part tallant.

**Aprimament de la ferritja.** Quan el contacte radial és inferior a la meitat del diàmetre, cada llavi surt del tall abans d'haver arrencat una ferritja de gruix complet. La ferritja real és més prima que `fz`. En un tall a escaire, la relació és `2 x sqrt(r - r^2)`, amb `r = ae / D`. Per mantenir el gruix de ferritja previst amb amplades de tall petites, augmenteu l'avanç programat segons la inversa d'aquesta relació. La compensació té un límit: amb amplades de tall molt petites el factor es dispara, i per això es limita.

**Avanços de penetració i de rampa.** La penetració carrega l'eina axialment, on una fresa cilíndrica és més feble i les ferritges no poden sortir, i per això l'avanç de penetració és molt més baix que l'avanç de tall. Una entrada en rampa o en hèlix reparteix el descens al llarg d'una trajectòria més llarga.

**Interpretar el tall.** Un so constant i uniforme és correcte. Un xiscle o una vibració indiquen que la velocitat o el contacte són incorrectes. Les ferritges han de sortir en forma de rínxols nets i de color uniforme. Les ferritges blaves o fosques en l'acer, o les ferritges foses i soldades en l'alumini, indiquen massa calor per a l'avanç. Són indicis per als primers talls, no valors numèrics.

**Una màquina menys rígida** necessita menys contacte i un avanç més baix abans de necessitar una velocitat més baixa. Reduir el contacte radial sol ser el primer canvi.

## Què fa CamCraft

A la pestanya **Feeds** d'una operació:

- **Spindle speed** es mostra i es pot editar en rpm, o com a velocitat de tall segons el diàmetre de l'eina: m/min en un document en mil·límetres, peus de superfície per minut (SFM) en un document en polzades. La velocitat es desa a l'eina.
- **Feed** i **Plunge feed** són valors separats de l'operació.
- **Climb milling** és una casella de selecció (vegeu [Estratègia de la trajectòria de l'eina](@/guide/fundamentals/toolpath-strategy.md)).
- El grup **Cutting data** conté el material de la peça del document, el material del fil de l'eina (HSS o metall dur) i el nombre de llavis. Quan s'han indicat tots tres, **Suggested** mostra unes rpm i un avanç inicials calculats amb les fórmules anteriors. No canvia res fins que feu clic a **Apply suggestion**, i l'aplicació és un sol pas que es pot desfer.
- `camcraft-tools speeds` rebutja un diàmetre d'eina que sigui zero, negatiu, no finit o superior a 1000 mm, i també un diàmetre tan petit que la velocitat de gir del capçal o l'avanç es desbordin. En aquest cas no escriu cap xifra. El missatge de rebuig indica el material de l'eina i el diàmetre. L'ordre accepta un diàmetre superior a 0 i fins a 1000 mm. La funció **Suggest feeds and speeds** de la biblioteca d'eines també rebutja un diàmetre que no sigui superior a zero.
- Els valors del suggeriment surten d'una petita taula integrada de grups de material de peça, que inclou metalls, plàstics i materials derivats de la fusta per a fresadores CNC, amb valors inicials conservadors. Són un punt de partida, no un límit. El suggeriment respecta el límit del capçal de la màquina de l'estacada. Si no hi ha cap màquina muntada, respecta el límit del fitxer de descripció de la màquina per defecte, que és aquell amb què el postprocessador comprova l'estacada, de manera que les rpm suggerides es poden postprocessar. Les notes llavors ho indiquen ("no machine is mounted on this setup: the post checks it against the default machine file" (no hi ha cap màquina muntada en aquesta estacada: el postprocessador la comprova amb el fitxer de descripció de la màquina per defecte)). La taula no cobreix tots els tipus d'eina: quan no pot suggerir res, ho diu i n'indica el nom.
- La compensació de l'aprimament de la ferritja només s'aplica quan l'operació declara una càrrega de contacte òptima. El desbast adaptatiu (amb càrrega d'eina constant) ho fa.
- Les eines de torn poden declarar una velocitat de tall constant i un avanç per volta; llavors el postprocessador escriu velocitat de tall constant amb una limitació de rpm màximes.

**Límits que imposa CamCraft.** El suggeriment es limita a la gamma de velocitats del capçal i a l'avanç màxim que declara la màquina muntada, i cada limitació s'indica al suggeriment. A part, el control previ del programa es nega a postprocessar una operació si la seva eina va per sobre o per sota de les rpm declarades per la màquina, i una operació si la potència estimada del capçal supera la potència declarada per la màquina (només quan s'han declarat la màquina, el material, els llavis i el contacte; CamCraft no afirma res a partir d'un valor no declarat).

Una estacada que fa girar la peça també pot declarar un **límit de rpm de la subjecció de la peça** (el valor nominal del plat o de la pinça). Amb velocitat de tall constant, el màxim de rpm és el més baix entre el de la màquina, el de l'eina i el de la subjecció de la peça. Amb rpm constants, una operació que supera aquest límit es rebutja, amb un missatge que l'anomena, i no es retalla al límit, perquè el tall s'ha planificat a aquella velocitat. Això inclou el tornejat en una fresadora amb la peça muntada al capçal, que requereix el valor nominal de la pinça. El fresatge ordinari no fa girar la peça. Vegeu [Estacades](@/guide/set-up/setups.md) i [Subjecció de la peça](@/guide/set-up/workholding.md).

CamCraft no mesura el so ni el color de les ferritges, i no modela la rigidesa de la màquina. Amb el primer tall és quan sabreu si els valors són adequats.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
