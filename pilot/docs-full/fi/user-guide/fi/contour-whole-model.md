> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/contour-whole-model.md>.

# 2D Contour -muototyöstö koko mallille

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

**2D Contour** -muototyöstö, johon ei ole valittu pintoja eikä särmiä, tekee lastuamisen koko kappaleen ympäri. Kun kappale levenee ulospäin Top Z -tason alapuolella (olake, porras, viiste), muototyöstö seuraa jokaista alempaa, leveämpää ääriviivaa alas Bottom Z -tasoon asti.

## Uusi ääriviiva työstetään portaittain Top Z -tasosta alas

Muototyöstö ei tunne aihion ääriviivaa. Se olettaa, että kappaleen ulkopuolella oleva materiaali ulottuu Top Z -tasoon asti tai aihion yläpintaan asti, kun aihio on Top Z -tason yläpuolella. Ääriviiva, joka ulottuu kaikkien sitä ennen tehtyjen lastuamisratojen ulkopuolelle, työstetään Top Z -tasosta alas, yksi lastuamissyvyys kerrallaan. Uuden ääriviivan ensimmäinen työstökerta ei koskaan ole hautautuneena materiaaliin sillä tasolla, jolla kyseinen ääriviiva ilmestyy.

## Lähes pystysuoran viisteen ohut kaistale

Ääriviivaa, joka ulottuu alle 0.05 mm sitä ennen tehtyjen lastuamisratojen ulkopuolelle, ei työstetä portaittain Top Z -tasosta alas. Se työstetään vain omalla tasollaan. Tämä työstökerta lastuaa myös aiempien työstökertojen ulkopuolelle jääneen ohuen kaistaleen koko korkeudelta, Top Z -tasosta työstökerran tasolle asti, yhdellä lastuamisella.

Näin käy lähes pystysuorassa viisteessä tai pienessä hellityksessä: tällöin jokainen syvyyskaista kasvaa alle 0.05 mm. Mitattu tapaus: pyöreä viiste, joka kasvaa 0.02 mm jokaista syvyyden mm:ä kohti, jättää 2 mm lastuamissyvyydellä 0.04 mm leveitä kaistaleita. Viimeinen kaista lastuaa oman kaistaleensa 20 mm korkeudelta, Top Z -tasosta Bottom Z -tasoon.

Tällaisen lastuamisen säteittäinen työkalun kosketus on alle 0.05 mm, kuten kevyellä viimeistelyn työstökerralla, mutta se ulottuu koko lastuamisessa mukana olevalle kierukkauran pituudelle. Jos työkalusi tai materiaalisi ei kestä sitä, käytä pienempää lastuamissyvyyttä tai lastua viiste omalla työvaiheellaan.

## Muototyöstön antamat huomautukset

- "the outline changes between Z a and Z b but has no floor level there" (ääriviiva muuttuu näiden Z-tasojen välillä, mutta siellä ei ole pohjatasoa): kahden syvyyskaistan välisellä seinällä ei ole tasoa, jolla työkalu voisi olla irti kappaleesta. Tätä seinää ei lastuta. Käytä pienempää lastuamissyvyyttä.
- "the ring at (x, y) has no floor level between Z a and Z b" (kohdassa olevalla renkaalla ei ole pohjatasoa näiden Z-tasojen välillä): sama asia yhden ääriviivan kohdalla kaistassa, jossa lastutaan muita ääriviivoja.
- "stock stays near (x, y) between the sweeps of two outlines" (aihiota jää kohdan lähelle kahden ääriviivan pyyhkäisyjen väliin): muototyöstö ei poista aihiota kahden ääriviivan ympäri kulkevien työstökertojen välistä.
- "levels below skipped" (alemmat tasot ohitettu): ääriviiva päättyy kappaleen umpinaiseen materiaaliin, eikä mikään myöhempi kaista lastua sen alapuolisia tasoja. Jos kappaleesta ei voida muodostaa leikkausta, muototyöstö sen sijaan pysähtyy siihen ja nimeää kohdan ilmoituksessaan. Alaspäin kapeneva reikä ei anna tällaista huomautusta: kapeampi reikä lastutaan seuraavassa kaistassa.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20contour-whole-model.md%20%28fi%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20contour-whole-model.md%20%28fi%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fcontour-whole-model.md&language=fi&commit=485ba2026fa8702e87091060be95f53cab10e857).
