> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/brother-hs70a-first-test.md>.

# Prova del postprocessador per a Brother HS-70A

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

El postprocessador `brother-hs-wire.cps` ("Brother HS Wire EDM") i el fitxer de descripció de la màquina `brother-hs70a.mch` ("Brother HS-70A") s'han escrit a partir dels manuals de Brother, no a partir d'un control en funcionament (#7518). Encara ningú no ha executat el programa que generen en una HS-70A. Aquesta pàgina explica al primer provador com comprovar el programa amb seguretat, pas a pas, i què cal comunicar.

Les fonts i la pàgina de cada dada són a `docs/decisions/7518-brother-hs-wire-post.md`.

## Què escriu el postprocessador

Un punxó quadrat de 20 x 20 mm, postprocessat amb les opcions per defecte, dona aquest programa (el fitxer de referència `crates/app/tests/golden/nc/brother-hs-wire/punch.nc`):

```
%
O0001
(BROTHER HS-70A)
(BROTHER HS WIRE POST - NOT VERIFIED ON A CONTROL - CHECK BEFORE CUTTING)
(WIRE NOT THREADED AT START)
G21 G90
(PUNCH1 - WIRE CONTOUR)
(SIDE PUNCH - KERF IN THE PATH, NO CONTROL OFFSET)
(BEFORE START PUT THE WIRE ON X-20. Y0. - WIRE VERTICAL)
G92 X-20. Y0.
(THREAD THE WIRE AT THE START HOLE)
(LOAD CONDITION 1 AT THE CONTROL)
M00
G40
G1 X-10.165 Y0.
G1 X-10.165 Y-10.165
G1 X10.165 Y-10.165
G1 X10.165 Y10.165
G1 X-10.165 Y10.165
G1 X-10.165 Y0.
G1 X-20. Y0.
(CUT THE WIRE - REMOVE THE SLUG)
M00
M02
%
```

El desplaçament de 0.165 mm correspon a la condició d'exemple (fil de 0.25 mm, gap d'espurna de 0.04 mm).

- `G92 X Y` vol dir "el fil és ara en aquest punt". Hi poseu el fil abans de l'inici de cicle (amb desplaçament manual, cerca de vores o centratge en un forat, amb el fil vertical), tal com el manual d'operació de la HS-70A descriu per al punt d'inici de la mecanització.
- El programa s'atura (`M00`) perquè pugueu enfilar el fil i carregar la condició, i una altra vegada perquè pugueu tallar el fil i retirar el retall.
- No hi ha cap paraula `F`: la condició determina la velocitat de tall.
- No hi ha `G41` / `G42`: el desplaçament del fil (radi del fil més gap d'espurna) ja és a la trajectòria. Poseu a zero el corrector del control, o no crideu cap registre de corrector.
- Els arcs són `G2` / `G3` amb `I J` mesurats des de l'inici de l'arc.

## Abans de la primera prova

1. Obriu el Machine editor amb "Brother HS-70A". Introduïu els recorreguts X, Y, U i V de la vostra màquina. Els manuals no els indiquen, per això el fitxer no en té cap.
2. Substituïu les condicions d'exemple `1` i `2`: definiu el diàmetre del fil i el gap d'espurna de la condició que carregareu al control. El desplaçament de la trajectòria és la meitat del diàmetre del fil més el gap. Amb els valors d'exemple, la mida de la peça és errònia.
3. Genereu amb el postprocessador un punxó quadrat de 20 x 20 mm (Wire Contour, costat Punch, punt d'inici 10 mm fora del quadrat) sobre una placa plana de rebuig d'uns 10 mm de gruix.

## Pas 1 - comproveu el programa a la pantalla del control (sense moviment)

1. Carregueu el fitxer al control (vegeu com a les preguntes de més avall). La clau de protecció de dades ha d'estar a OFF per carregar o editar un programa.
2. Llegiu el programa a la pantalla PROGRAM. Fixeu-vos si apareixen alarmes quan el control el llegeix. Anoteu el número i el text de cada alarma.
3. Activeu el bloqueig de màquina ([M.LCK]) i executeu el programa en mode MEM. Els eixos no es mouen. Comproveu a la pantalla gràfica o de posició que:
   - la trajectòria és un quadrat de 20 x 20, no de 20 x 20 µm ni 1000 vegades massa gran (qüestió del punt decimal);
   - el punt d'inici és on diu el comentari del programa;
   - el programa s'atura a cada `M00`;
   - l'execució acaba a `M02` sense cap alarma.
4. Desactiveu el bloqueig de màquina.

## Pas 2 - prova en buit amb el fil sense enfilar

1. Pugeu Z de manera que el broquet superior quedi ben separat de la placa.
2. No enfileu el fil. Mantingueu desactivades la potència de mecanització ([ELEC]) i l'aigua.
3. Situeu les guies al punt d'inici.
4. Executeu el programa en mode MEM amb un avanç lent (mode de prova en buit o la velocitat de taula més baixa). A cada `M00`, premeu [START] una altra vegada.
5. Observeu com les guies segueixen el quadrat. Atureu amb [HOLD] si un broquet s'acosta a una brida.

## Pas 3 - tall del quadrat en material de rebuig

1. Feu servir una condició suau de la vostra pròpia taula de condicions (poca potència).
2. Enfileu el fil al punt d'inici, amb el fil vertical.
3. Executeu el programa. Al primer `M00`, carregueu la condició i després premeu [START].
4. Després del tall, al segon `M00`, talleu el fil i retireu el retall.
5. Mesureu el quadrat. Comuniqueu la mida que heu mesurat i el fil, el gap i el desplaçament que heu fet servir.

## Opcions del postprocessador per provar si el control rebutja una paraula

| Opció | Per defecte | Proveu-ho quan |
|---|---|---|
| Format dels nombres | Punt decimal (`X12.5`) | El quadrat és 1000 vegades massa petit o el control rebutja el punt: trieu Integer um (`X12500`) |
| Punt d'inici | `G92 X Y` | El control rebutja `G92`: trieu Work offset i definiu el zero peça al control |
| Escriure G21 / G20 | activat | El control rebutja `G21` |
| Escriure la línia O | activat | El control rebutja la línia `O` en un fitxer |
| Crida de condició | Aturada `M00` i una nota | Confirmeu que `G210 U<n>` crida una condició desada |
| Final de línia | LF | La transferència necessita CR LF |

## Preguntes obertes

Responeu cadascuna a la incidència o a la PR, amb el text de l'alarma si n'hi ha.

1. La HS-70A llegeix un punt decimal (`X12.5`), o µm enters (`X12500`)?
2. Accepta `G21` i `G20`?
3. Accepta `G92 X Y`? Si no, quin codi defineix el punt d'inici?
4. Accepta `%` i una línia `O` en un fitxer?
5. Quin codi crida una condició desada (`G210 U<n>`)? O bé definiu les condicions només a la pantalla?
6. Amb AWT: quin codi M enfila el fil (M522?) i quin codi M el talla?
7. Quin codi activa la conicitat, i quina paraula dona l'angle? (El postprocessador rebutja la conicitat fins que això no se sàpiga.)
8. El vostre taller fa servir `G41` / `G42 H<n>` (el corrector de fil del control)?
9. El control accepta `M01`? (El postprocessador escriu `M00` per a cada aturada.)
10. Com arriben els programes al control (Ethernet, RS-232C, disquet, USB)? Quin final de línia, quina velocitat en bauds i quina paritat?
11. Quins són els recorreguts X, Y, U, V i Z, i l'angle màxim de conicitat?
12. La funció de xamfrà/arrodoniment de cantonades està activada per defecte?

Quan la prova estigui feta, comuniqueu-ne el resultat amb el formulari d'incidència "Machine support report".

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20brother-hs70a-first-test.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20brother-hs70a-first-test.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fbrother-hs70a-first-test.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
