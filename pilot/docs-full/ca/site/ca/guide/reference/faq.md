+++
title = "Preguntes freqüents"
description = "Respostes ràpides i on trobar ajuda."
weight = 7
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## CamCraft no s'inicia al Windows, o el meu PC es penja. Què puc provar?

Comenceu per [Resolució de problemes al Windows](@/guide/reference/windows-troubleshooting.md). S'hi expliquen les opcions del motor gràfic, les comprovacions per a un PC que es penja i què cal incloure en un informe de problema. Si CamCraft mostra un missatge de rebuig, cerqueu-lo a [Resolució de problemes](@/guide/reference/troubleshooting.md).

## El meu programa postprocessat es veu malament en un visor de codi G en línia

Primer compareu el programa amb la vista de la trajectòria de l'eina a CamCraft. Si la vista de la trajectòria de l'eina es veu bé, comproveu la configuració del visor abans d'informar d'un error del postprocessador:

- **Mode torn o diàmetre**: desactiveu el mode torn/diàmetre per als programes de fresatge (per exemple, **Diameter Mode (Lathe)** a NC Viewer redueix a la meitat els valors X i distorsiona els arcs).
- **Unitats**: feu que les unitats del visor (`mm` o `inch`) coincideixin amb la sortida del vostre postprocessador.
- **Mode del centre d'arc**: feu que `G90.1` (absolut) o `G91.1` (incremental) coincideixi amb el que emet el postprocessador.

Si el programa encara es veu malament després de comprovar aquests paràmetres, incloeu a l'informe d'error el nom del postprocessador, el fitxer del projecte i el codi G postprocessat.

<a id="support-camcraft"></a>

## Doneu suport a CamCraft

Doneu suport a CamCraft mitjançant [GitHub Sponsors](https://github.com/sponsors/NeoTech) o feu una [donació a Ko-fi](https://ko-fi.com/camcraft).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
