+++
title = "Slovníček"
description = "Co znamenají pojmy programu CamCraft, vyjádřeno slovy, která používá aplikace, a se stránkou příručky, která každý z nich popisuje."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Každé heslo uvádí, jak CamCraft daný pojem používá, a odkazuje na stránku příručky, která jej popisuje podrobně. Pojmy jsou seřazeny abecedně.

**Adaptive.** Druh operace pro frézování Milling 2D, který hrubuje oblast adaptivními průchody, a také jedna ze strategií 3D Pocket. Viz [Operace](@/guide/operations/_index.md).

**Schopnosti.** Maska, kterou postprocesor `.cps` deklaruje ve svém manifestu: 1 pro frézování a 2 pro soustružení. Postprocesor, který žádnou masku nedeklaruje, se považuje za postprocesor bez soustružení, takže CamCraft nikdy neodhaduje, co daný dialekt umí. Viz [Postprocesing](@/guide/check-and-post/posting.md#post-processors).

**Přenesený polotovar.** Materiál, který po upnutí zůstane. Pozdější upnutí jej může převzít jako zdroj polotovaru místo surového polotovaru, takže ověření a zbytkové obrábění vidí již odebraný materiál. Nová upnutí mohou také převzít polotovar a posunutí počátku z aktivního upnutí. Viz [Upnutí](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Kolize.** Pohyb, který narazí do upínacího přípravku. Postprocesor zkontroluje celý program na kolize a odmítne jej zapsat, pokud do některého přípravku narazí některý pohyb. Viz [Postprocesing](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL data.** Data o poloze nástroje (cutter location data): neutrální seznam poloh nástroje, který CAM vytvoří dříve, než jej kterýkoli postprocesor převede na G-kód. Viz [Od modelu ke stroji](@/guide/model-to-machine.md#the-five-steps).

**Dialekt.** Vlastní varianta G-kódu daného řídicího systému, kterou zapisuje skript postprocesoru. Stránka Post nabízí dialekty podle názvu. Viz [Postprocesing](@/guide/check-and-post/posting.md#post-processors).

**Běh naprázdno.** Spuštění programu bez řezu (řez naprázdno), aby se bezpečně odhalily alarmy a chybné pohyby. Viz [Od modelu ke stroji](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Samostatný převodník z nativních souborů CAD na návrhy SolidCraft (`.sc`). Není součástí CamCraft. Viz [Od modelu ke stroji](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Vypočítá dráhu nástroje pro operaci a zkontroluje ji. Generování, které nedokáže vytvořit bezpečnou dráhu, se zastaví se zprávou, která uvádí vadné nastavení nebo geometrii, a nikdy nezanechá částečnou dráhu. Viz [Operace](@/guide/operations/_index.md#generating).

**Zaříznutí.** Materiál odebraný ze součásti tam, kde program vede řez do modelu. Postprocesor odmítne program se zaříznutím a Deviate ukáže, kde k němu dochází. Viz [Jak číst odmítnutí](@/guide/reference/refusals.md#common-post-refusals).

**Držák nástroje.** Držák, který upíná řezný nástroj. Profil držáku se nakreslí v editoru nástrojů nebo se převezme z knihovny držáků a držák, který narazí do součásti, se u operace označí varováním. Podrobnosti najdete v části [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md#holders-and-profiles).

**Těleso držáku.** Těleso držáku, tedy úsek nad jeho nosem, který se kreslí na kartě Body v editoru nástrojů. Kontroluje se vůči součásti stejně jako zbytek držáku. Viz [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Poháněné nástroje.** Poháněný nástroj v revolverové hlavě soustruhu nebo soustružnicko-frézovacího stroje. Když dráha udává úhly C vřetena, jde o práci s poháněným nástrojem: slovo S pohání poháněný nástroj a obrobek se otáčí pouze v ose C. Viz [Upnutí](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` zpřístupňuje CamCraft jako server MCP, takže jej agent AI může ovládat bez grafického rozhraní pomocí stejných příkazů s možností vrácení zpět, jaké používá okno aplikace. Viz [Postprocesing](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** V CamCraft soustruh (multifunkční soustružnické centrum), který také provádí frézování poháněnými nástroji, obvykle s osou C, takže v jednom upnutí provádí frézování i soustružení. Volba Mill-turning ve skupině Setup zobrazí skupiny operací pro frézování i pro soustružení. Vestavěný stroj je `millturn.mch` (Multitasking 5-axis). Stejné slovo se někdy používá pro soustružení na frézce, což je jiné upnutí: viz příslušné heslo. Viz [Upnutí](@/guide/set-up/setups.md#machines).

**Model.** Importovaná 3D síť, soubor STEP nebo návrh SolidCraft (STL, OBJ, STEP, `.sc` nebo `.solidcraft`), který popisuje součást. Importuje se tlačítkem **Model** ve skupině File. Viz [První spuštění](@/guide/getting-started/first-run.md#a-first-toolpath).

**Nativní soubor.** Vlastní soubor programu CAD (`.f3d`, `.sldprt`) s editovatelnou historií prvků. CamCraft jej neotevře: exportujte STEP nebo jej převeďte pomocí Dutchman. Viz [Od modelu ke stroji](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operace.** Jeden krok obrábění: nástroj, oblast, v níž se vede řez, a způsob řezu, nastavené na kartách Geometry, Heights, Passes, Lead in / Lead out, Feeds a (u několika typů) Machine. Viz [Operace](@/guide/operations/_index.md).

**Součást.** Fyzický kus, který se obrábí. Popisují ji modely, polotovar se na ni obrábí řezem a Deviate s ní porovnává obrobený polotovar. Viz [První spuštění](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocesor.** Skript `.cps`, který převádí operace na NC program pro jeden řídicí systém. Upnutí si vybírá postprocesor na stránce Post nebo si načte vlastní pomocí **Load post (.cps)**. Viz [Postprocesing](@/guide/check-and-post/posting.md#post-processors).

**Snížená věrnost.** Model STEP importovaný s hrubší sítí, než importér slibuje. Stránka modelu to označí a kontrolní brána programu odmítne postprocesing na základě verdiktů, za které nemůže ručit, dokud se model znovu neimportuje s vyšším rozpočtem kroků. Viz [První spuštění](@/guide/getting-started/first-run.md#a-first-toolpath).

**Odmítnutí.** CamCraft odmítne akci, kterou nedokáže provést bezpečně. Odmítnutý postprocesing, změna nebo generování nic nezapíše a uvede důvod; nejde o pád aplikace. Viz [Jak číst odmítnutí](@/guide/reference/refusals.md).

**Zbytkový materiál.** Materiál, který po dřívějších operacích zůstává neobrobený a ze kterého vycházejí pozdější operace a zbytkové obrábění. **Frame rest** přesune pohled na nejhorší neobrobené místo. Viz [Operace](@/guide/operations/_index.md#checking).

**Upnutí.** Jeden způsob, jak je součást držena na jednom stroji: jeho polotovar, posunutí počátku, stroj, postprocesor, upínací přípravky, nástroje a operace. Viz [Upnutí](@/guide/set-up/setups.md).

**List upnutí.** Textová stránka pro jedno upnutí se seznamem jeho nástrojů v pořadí výměn, s délkami řezu a rychloposuvu a s odhadovaným časem. Listy zapisuje **Export setup sheets…**; postprocesing je nezapisuje. Viz [Upnutí](@/guide/set-up/setups.md#setup-sheets).

**Blok po bloku.** Režim řídicího systému, který provede jeden řádek programu a pak čeká. Je to bezpečný způsob, jak krokovat nový program. Viz [Odlaďování programu](@/guide/fundamentals/proving-out.md).

**Stale.** Operace, jejíž dráha nástroje už neodpovídá vstupům: model, polotovar, nástroj, posunutí počátku nebo její vlastní nastavení se po vygenerování změnily. Zastaralá operace brání postprocesingu, dokud se znovu nevygeneruje. Viz [Operace](@/guide/operations/_index.md#generating).

**Hloubka řezu.** Hloubka řezu na jeden průchod podél osy nástroje, nastavení na kartě Passes. Viz [Operace](@/guide/operations/_index.md#the-settings-tabs).

**Boční krok.** Boční vzdálenost mezi sousedními průchody, nastavení na kartě Passes. Volba Auto použije zákon hřebínku tam, kde ji daný typ operace nabízí. Viz [Operace](@/guide/operations/_index.md#the-settings-tabs).

**Vyložení nástroje.** Délka od špičky nástroje k čelní ploše nosu držáku: délka břitové části plus stopka, zobrazená na profilu držáku daného nástroje. Viz [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md#holders-and-profiles).

**Polotovar.** Surový blok, ze kterého se řezem vyrábí součást: kvádr, válec nebo kopie modelu, nastavený pomocí **Stock** ve skupině Setup. Verify a simulace v něm provádějí řez. Viz [Upnutí](@/guide/set-up/setups.md).

**Přídavek.** Materiál ponechaný na součásti, aby jej odebrala pozdější operace; nastavuje se jako **Stock to leave** na kartě Passes. Viz [Operace](@/guide/operations/_index.md#the-settings-tabs).

**Číslo nástroje.** Číslo `T`, které program volá (nazývá se také číslo pozice v zásobníku). Musí odpovídat nástroji založenému na tomto místě ve stroji a řádku nástroje v tabulce nástrojů řídicího systému. Viz [Nástroje a knihovny nástrojů](@/guide/set-up/tools.md).

**Ofset nástroje.** Změřená délka (`H`) a poloměr (`D`) nástroje, uložené v řídicím systému pod jeho číslem nástroje. Viz [Od modelu ke stroji](@/guide/model-to-machine.md#at-the-machine).

**Vřeteno nástroje.** Vřeteno, které otáčí řezným nástrojem, na rozdíl od vřetena obrobku, na kterém je sklíčidlo. Pohání jej slovo S z postprocesoru pro frézování. Viz [Upnutí](@/guide/set-up/setups.md#machines).

**Dráha nástroje.** Pohyby řezného nástroje, které operace vygeneruje a uloží si je do mezipaměti. **Paths** zobrazí najednou všechny uložené dráhy nástroje. Viz [Operace](@/guide/operations/_index.md#generating).

**Soustružení na frézce.** Frézka použitá jako soustruh: součást se otáčí ve vřeteni frézky, soustružnické nástroje stojí na stole a každý nástroj má vlastní posunutí počátku. Některé dílny tomu také říkají "mill-turn", ale nejde o typ Mill-turn v CamCraft (poháněné nástroje na soustruhu). CamCraft pro to má na frézovacím upnutí režim se součástí ve vřeteni, který lze nastavit pouze přes MCP. Čelo kleštiny a sousední nástroje na stole se zatím nekontrolují na kolize: tyto bezpečné vzdálenosti si zkontrolujte sami.

**Verify.** Kontrola celého programu před jeho zápisem: simulovaný polotovar nemá žádné zaříznutí, žádný pohyb nenaráží do upínacího přípravku a žádný pohyb nepřekračuje limit, který uvádí nasazený stroj. Viz [Postprocesing](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Souřadný systém obrobku, ve kterém je program zapsán. Každé upnutí má jeden vlastní a postprocesor jej označuje G54 až G59. Viz [Upnutí](@/guide/set-up/setups.md#work-offset).

**Posunutí počátku.** Umístění souřadného systému obrobku na polotovaru, nastavené pomocí **Origin** ve skupině Setup. Výšky měřené od posunutí počátku čtou ofset daného upnutí. Viz [Upnutí](@/guide/set-up/setups.md#work-offset).

**Vřeteno obrobku.** Vřeteno, na kterém je sklíčidlo u soustruhu nebo soustružnicko-frézovacího stroje. Oddíl programu pro soustružení se zahajuje na něm a konstantní otáčky (G97) vyšší, než jsou povolené otáčky sklíčidla daného upnutí, se odmítnou, nikoli omezí. Viz [Upnutí](@/guide/set-up/setups.md#machines).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
