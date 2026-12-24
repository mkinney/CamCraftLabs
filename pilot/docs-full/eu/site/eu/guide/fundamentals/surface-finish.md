+++
title = "Gainazalaren akabera eta tolerantzia"
description = "Iraganaldi-zabalera eta gandor-altuera, akaberarako soberakina, tolerantziaren ezarpenak eta neurria konfigurazio batetik bestera mantentzea."
weight = 6
+++

> **Lanean.** Hau itzulpenaren aurrebista bat da, ez dokumentazio ofiziala. Benetako dokumentazioa ikusteko, joan hona: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Orri hau itzulpen automatikoa da. Oraindik ez du jatorrizko hiztun batek egiaztatu. Ingelesezko orritik desberdina bada, ingelesezko orria da zuzena. Hizkuntza honetako tailerreko terminoak beste hizkuntzetakoak baino ziurtasun txikiagokoak dira.

## Printzipioak

**Gandor-altuera.** Gainazal kurbatu batean zehar iraganaldiz iraganaldi mugitzen den punta esferiko edo biribileko erreminta batek gandor bat uzten du pasaden artean. `R` erradioko bola baterako eta `s` iraganaldi-zabalerarako, gandorraren altuera `h = R - sqrt(R^2 - (s/2)^2)` da, gutxi gorabehera `s^2 / (8R)`. Helburuko altuera bat lortzeko, iraganaldi-zabalera `sqrt(8 R h)` ingurukoa da. Iraganaldi-zabalera erdira murrizteak gandorra laurdenera jaisten du, ebaketa-denbora bikoiztearen truke. Hondo lau batean, punta lauko fresa batekin, iraganaldi-zabalerak ez du gandorrik uzten, baina hala ere iraganaldiek gainjarri egin behar dute.

**Akaberarako soberakina.** Utzi geruza txiki eta uniforme bat akabera-iraganaldirako, eta egin haren ebaketa karga arin eta konstantearekin. Gutxiegi bada, akabera-erreminta arbastaketa irregularraren gainean igurtzi egiten da; gehiegi bada, flexionatu egiten da.

**Ereduaren tolerantzia eta erremintaren ibilbidearena.** Ereduak neurri-tolerantziak ditu (planoak onartzen duena). Erremintaren ibilbideak bere tolerantzia du: kurbak mugimendu laburren bidez hurbiltzean sortzen den errorerik handiena. Mantendu erremintaren ibilbidearen tolerantzia piezaren tolerantziaren oso barruan, esate baterako haren zati txiki bat. Balio estuagoak programa handiagoak eta makinan mugimendu motelagoa dakartza.

**Tolerantzia konfigurazio batetik bestera mantentzea.** Pieza berriro lotzen den bakoitzean posizio-errorea gehitzen da. Elkarren arteko erlazio estua mantendu behar duten elementuen ebaketa konfigurazio berean egitea da onena, edo elementu horiek datum erreferentzia komun batetik kokatzea, hala nola mandrinatutako zulo batetik edo mekanizatutako aurpegi batetik.

## CamCraft-ek egiten duena

- **Cusp height** (gandor-altuera) fresaketa-eragiketen ezarpen bat da. 3D akabera motetan akaberaren muga da: lerroak eta mailak haren arabera tartekatzen dira, eta, beraz, gandorra gandor-altuera ingurukoa da (zerbait handiagoa gandor-altuera handia denean). Iraganaldi-zabalera **Auto** denean, CamCraft-ek gandor-altueratik eta erremintatik kalkulatzen du, gandorraren legearen bidez; adierazitako iraganaldi-zabalera batek hori ordezkatzen du.
- **Chord tolerance** (korda-tolerantzia) doitutako lerroak eta arkuak eskaintzen dituzten 3D akabera-ereduetan dago erabilgarri. Korda-errorea mugatzen du mugimendu horiek ereduari jarraitzen diotenean. **Auto** aukerak gandor-altueraren laurden bat erabiltzen du. Honek kurben hurbilketa kontrolatzen du, pasaden arteko gandorraren altueratik bereizita.
- 3D akaberako **gandorren egiaztapenak** tolerantziatik kanpo geratzen den gandor baten berri ematen du. Eragiketan erakusten eta izendatzen da, baina kalitate-oharra da eta ez du inoiz postprozesatzea blokeatzen (ez da ez nahi gabeko ebaketa bat, ez talka bat).
- **Stock to leave** akaberarako soberakina da.
- **Setups** direlakoek lehengaia eta piezaren zero-puntua konfigurazio batetik bestera eramaten dituzte (**Carry stock and WCS over**), eta geroagoko konfigurazio batek aurreko batek utzitako materiala ikus dezake. Ikus [Konfigurazioak](@/guide/set-up/setups.md).

CamCraft-ek ez ditu tolerantziak eredutik irakurtzen, eta ez du programatutako neurri bat planoarekin egiaztatzen. Programa ereduaren geometriarantz doan ibilbide bat da; pieza planoarekin bat datorren ala ez, pieza neurtuz erabakitzen da. Berriro lotzeen arteko konfigurazioaren zehaztasuna zure piezaren loturaren eta zero-hartzearen (touch-off) esku dago, ez da CamCraft-ek egiazta dezakeen zerbait.

---

**Iradoki aldaketa bat:** [zuzendu itzulpena](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28eu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) edo [zuzendu ingelesezko testua](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28eu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=eu&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
