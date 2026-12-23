+++
title = "Kontroly při víceosovém obrábění"
description = "Dosah a pojezd, tolerance naklopení, kolize nástroje a držáku, otáčení při indexování a co se odmítne nebo jen vyvolá varování."
weight = 5
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Cokoli, co kontrola označí jako nebezpečné, zablokuje postprocesing. Níže uvedené kontroly se provádějí u víceosového obrábění. U každé je uvedeno, co pokrývá a co ne.

## Kontrola stroje: dosah a pojezd pro každou osu

Než se program vygeneruje postprocesorem, kontrola stroje posoudí uložené pohyby každé operace podle souboru připojeného stroje, jednou větou na každý problém. U pohybů s naklopením a s rotační osou hlásí:

- pohyb naklápí nástroj, ale stroj neuvádí žádnou naklápěcí rotační osu;
- pohyb zadává písmeno rotační osy, pro které stroj neuvádí žádnou osu;
- zadaný úhel je mimo pojezd této rotační osy (vypíše rozsah);
- samotná rotační osa kolem X nemůže dosáhnout dané polohy, posuzováno podle osy nástroje;
- otočení vřetene C na stroji bez osy C nebo mimo její pojezd.

Osa, pro kterou stroj neuvádí pojezd, se na pojezd nekontroluje ("the unstated-limit law"). Zkontrolujte čísla v souboru svého stroje podle příručky stroje. Pokud počet problémů překročí limit hlášení, zbývající se pouze spočítají.

Odmítnutí kvůli pojezdu na stroji AC uvádí původní pohyb programu, takže ho můžete najít v dráze nástroje.

## Tolerance naklopení

Pravidla dosahu považují nástroj za svislý, když je jeho naklopení od +Z v mezích 1e-9 radiánu (`UPRIGHT_TILT_RAD`), takže pohyb naklopený jen šumem čísel s plovoucí čárkou (asi 1e-10 stupně, jaký může vzniknout u natočeného upnutí) se posoudí jako svislý a nevyvolá falešnou kolizi držáku. Skutečné naklopení větší než tato mez se zpracuje větví pro naklopený nástroj.

## Kolize stopky, držáku a upínacího přípravku

Podél naklopených pohybů verifikátor v poloze každého pohybu porovnává stopku a držák nástroje s neobrobeným polotovarem a se součástí a pásma přípravků s nástrojem. Zásah se hlásí jako zásah stopkou (jednou za pohyb). Funkce Shank avoid u 5osých operací přesune polohu mimo takový zásah v rámci kužele Max tilt ještě před jeho nahlášením.

Operace Rotary Flow na otáčející se ose A už nedostane falešné odmítnutí "spindle housing strikes a fixture" (těleso vřetene naráží do přípravku), když radiální poloha přejde přes rovník přímky A.

## Přehrávání u rotační osy, která otáčí obrobkem

Na stroji s rotační osou, která otáčí obrobkem (například stůl A), vykresluje přehrávání simulace skutečnou kinematiku. Součást, polotovar a upínání obrobku se otáčejí kolem uvedené přímky rotační osy. Nástroj zůstává svislý. Dřívější sestavení vykreslovala nástroj vykývnutý kolem jeho vlastní špičky. Jde pouze o změnu zobrazení: žádná kontrola z něj nevychází. S obrobkem se otáčí i trasovaný polotovar, který přehrávání zobrazuje místo prostého kvádru polotovaru, takže kvádr, součást a trasovaný polotovar po řezu stojí v jedné soustavě, místo aby polotovar zůstával na místě, zatímco se součást otáčí.

## Přehrávání na stroji s naklápěcí hlavou

Na stroji s naklápěcí hlavou, kde jedna rotační osa nese druhou, postprocesor zapisuje a kontrola pojezdu posuzuje úhly rotačních dvojic, které vyřeší řetězec naklápění. Přehrávání simulace používá stejné řešení: pásmo rotační osy a časy úseků vycházejí z úhlů rotačních dvojic a údaj u ovládání přehrávání uvádí tyto úhly, nikoli písmena A a B z proudu programu. Stroj bez řetězce naklápění se chová beze změny. Jde pouze o zobrazení a odhad času; slova vygenerovaná postprocesorem se nemění.

<a id="index-swing"></a>

## Otáčení při indexování

Než rotační osa, která otáčí obrobkem (stůl A nebo B), provede indexování, postprocesor zařadí odskok nástroje na bezpečné Z stroje. Kontrolní brána postprocesoru pak ověří, že špička nástroje v této výšce s rezervou 5 mm míjí poloměr, který polotovar, součásti a upínání obrobku otáčející se s rotační osou opisují kolem přímky této osy. Při příliš malé bezpečné vzdálenosti se postprocesing odmítne se zprávou, která tento důvod jmenuje.

- V souboru stroje potřebuje `nose_to_axis` rotační osy (vzdálenost od čela vřetene k ose otáčení při bezpečném Z). Neuvedená nebo neplatná hodnota vede k odmítnutí, protože brána nemůže prokázat, že otočení proběhne bez kolize.
- Opisovaný prostor měří od středu otáčení daného upnutí: je to bod na přímce rotační osy (u dvou rotačních os, které otáčejí obrobkem, bod, kde se jejich přímky protínají). Upnutí uvádí, kde leží počátek jeho souřadného systému obrobku vůči tomuto středu otáčení: počátek souřadného systému obrobku minus střed otáčení, v mm podél os dokumentu. `[0, 0, 0]` udává, že počátek leží ve středu otáčení.
  - **Na stránce upnutí.** Klikněte na řádek **Machine** daného upnutí. Pod řádky osy rotační osy se u položky **WCS origin from the rotary pivot** zobrazuje `not stated`, dokud upnutí tuto hodnotu neuvede. Zaškrtněte **This setup states its WCS origin from the rotary pivot**: hodnota začíná na X 0, Y 0, Z 0 (počátek v bodě otáčení) a stránka to uvádí. Do polí zadejte jiné X, Y nebo Z v jednotce dokumentu. Každá změna je jeden krok zpět a zrušením zaškrtnutí se hodnota vymaže. Pole odmítne text, který není konečné číslo, i hodnotu přesahující 100000 mm a uvede důvod; hodnota zůstane, jaká byla.
  - **Přes MCP.** `set_setup_wcs_from_pivot` přijímá `[x, y, z]` a `null` hodnotu vymaže. Souřadnice, která není konečná nebo přesahuje 100000 mm, a volání, které nic nemění, jsou odmítnuty. `get_rotary_stack` čte hodnotu zpět jako `stated_wcs_from_pivot`.

  Kontrola prostoru opsaného otáčeným obrobkem vůči upínací ploše a pevným upínacím přípravkům (níže) používá stejný bod otáčení. Postprocesor odmítne upnutí, které neuvádí nic (`rotary pivot not stated`): hodnota vztažená k počátku souřadného systému obrobku může být příliš vysoká nebo příliš nízká, když je počátek obrobku na horní ploše polotovaru nebo na desce.
- Posuzuje vodorovnou přímku rotační osy (A kolem X, B kolem Y). Svislá (C) zachovává všechny výšky. Šikmá přímka vede k odmítnutí s hlášením, které ji jmenuje.
- Neplatí pro rotační osu, která nese hlavu (naklápěcí hlava).

Kontrola také ověřuje prostor opsaný otáčeným obrobkem vůči upínací ploše rotační osy a pevným upínacím přípravkům. `axis_to_table` stroje udává vzdálenost od osy rotační osy k její upínací ploše. Kolize vede k odmítnutí postprocesingu. Neuvedená výška upínací plochy nebo pevné ocelové díly, které kontrola poloměru nedokáže posoudit, dávají výsledek "not judged" (neposouzeno) s uvedením názvu. Tyto bezpečné vzdálenosti zkontrolujte sami; "not judged" neznamená, že je to bezpečné.

## Odmítnuto, nebo jen varování

| Podmínka | Výsledek |
|---|---|
| Naklopení na stroji bez naklápěcí rotační osy | Odmítnuto kontrolou stroje a postprocesorem |
| Úhel rotační osy mimo rozsah pojezdu stroje | Odmítnuto |
| Naklopení mimo indexované nebo simultánní režimy, které zvolený postprocesor podporuje | Odmítnuto postprocesorem; započítané varování blokuje postprocesing |
| Bezpečná vzdálenost pro otočení při indexování je příliš malá, nebo `nose_to_axis` není uvedeno | Odmítnuto hlášením s uvedením názvu |
| Stopka nebo držák nástroje zasahuje do součásti nebo polotovaru | Varování, které blokuje postprocesing |
| Simulace polotovaru u programu s naklopenými polohami | "Not judged" (neposouzeno) s uvedením názvu: sloupcový výpočetní modul nedokáže posoudit naklopený nástroj, takže se netvrdí, že kontrola prošla |
| Prostor opsaný otáčeným obrobkem vůči uvedené upínací ploše nebo pevnému upínacímu přípravku, který kontrola dokáže posoudit | Kolize vede k odmítnutí postprocesingu; neznámá geometrie dává "not judged" (neposouzeno) |
| Uvedené těleso vřetene vůči geometrii upínacího přípravku | Zjištěná kolize blokuje postprocesing |
| Vřeteno nebo celé těleso stroje vůči součásti a polotovaru | Kontrola vřetene vůči upínacímu přípravku toto nekontroluje |

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
