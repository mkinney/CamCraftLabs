+++
title = "Výběr nástroje a dosah"
description = "Volba nejkratšího nástroje, který dosáhne, a jak CamCraft kontroluje dosah a držáky nástrojů."
weight = 2
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

**Nejkratší nástroj, který dosáhne.** Tuhost nástroje klesá s třetí mocninou jeho nepodepřené délky. Použijte nejkratší nástroj a nejmenší vyložení (délku od čela držáku nástroje po špičku), které dosáhne na nejhlubší prvek a zachová bezpečnou vzdálenost pro držák. Viz [Tuhost](@/guide/fundamentals/rigidity.md).

**Průměr vzhledem k součásti.** Nástroj nemůže obrobit vnitřní roh ostřejší, než je jeho vlastní rádius, takže nejmenší vnitřní rádius rohu omezuje největší nástroj pro dokončování tohoto rohu. Pro hrubování lze použít větší nástroj; menší pak odebere, co zbylo (obrábění zbytkového materiálu, viz [Strategie dráhy nástroje](@/guide/fundamentals/toolpath-strategy.md)). V úzké kapse se nástroj také musí vejít do nejužšího místa a mít prostor k pohybu.

**Zuby a materiál.** Méně zubů nechává více místa pro třísky, což vyhovuje měkkému, mazlavému materiálu a hlubokým drážkám. Více zubů dovoluje vyšší posuvovou rychlost při stejném posuvu na zub a dává jemnější povrch v tvrdším materiálu. Karbid pracuje rychleji a je tužší než HSS, ale při rázech se snáze vyštipuje.

**Bezpečná vzdálenost pro držák nástroje.** Držák je širší než řezný nástroj. Při zasahování podél stěny dolů nebo do kapsy může držák nebo stopka narazit do součásti nebo upínky dříve než špička.

## Co dělá CamCraft

U nástroje se ukládá jeho průměr, délka ostří, průměr a délka stopky, průměr a délka držáku, počet zubů, materiál ostří a to, zda řeže přes střed. Držák může být také modelované těleso, síť nebo nakreslený profil a kontroly pak místo prostého válce čtou toto těleso.

- **U vrtání se dosah kontroluje při generování.** Vrták nesmí jít do materiálu hlouběji, než je jeho využitelná délka drážek, a jeho držák musí při každém pohybu zůstat mimo polotovar. Obě kontroly to odmítnou a v hlášení uvedou, čeho se týká, dříve než se dráha může dostat do postprocesoru.
- **Poznámky k dosahu při frézování** označí kapsu, Adaptive, Offset nebo 2D obrys, který řeže hlouběji, než je délka ostří nástroje. Poznámka sama o sobě výstup z postprocesoru nezadrží; o tom rozhodují kontroly kolize stopky a držáku.
- **Kolize se kontrolují na simulovaném programu.** Simulace označí pohyby, při nichž stopka nebo držák projíždí materiálem, pohyb vede nástroj skrz upínací přípravek nebo rychloposuv prochází polotovarem. Označené pohyby jsou zvýrazněny v zobrazovacím okně a program s označenými pohyby se z postprocesoru nevydá. Pohyb se posuzuje ve výšce každého svého bodu, včetně oblouků a šroubovic: šroubovicový odskok nebo závitová fréza, která stoupá ode dna otvoru, se uvede v hlášení tam, kde její stopka nebo držák míjí stěnu pod horní hranou stěny, a oblouk, který klesne vedle stěny až poté, co ji minul, se neuvede.
- **Meze nástroje pro stroj** (délka a průměr nástroje, které zásobník přijme) se kontrolují proti nasazenému stroji, pokud je stroj uvádí.

CamCraft nemá samostatné hlášení „nejmenší vnitřní rádius v této součásti vůči vašemu nástroji“. Nástroj příliš velký pro daný roh tam prostě nechá materiál; **Deviate** zobrazí zbylý materiál a lze jej odebrat obráběním zbytkového materiálu menším nástrojem.

Pojmy týkající se držáku nástroje a vyložení najdete na stránce [Operace](@/guide/operations/_index.md) a ve [slovníku](@/guide/reference/glossary.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
