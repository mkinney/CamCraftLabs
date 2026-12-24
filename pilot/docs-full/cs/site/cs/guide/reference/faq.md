+++
title = "Časté dotazy"
description = "Rychlé odpovědi a kde najít pomoc."
weight = 7
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## CamCraft se ve Windows nespustí nebo mi zamrzá počítač. Co mám zkusit?

Začněte stránkou [Řešení potíží ve Windows](@/guide/reference/windows-troubleshooting.md). Vysvětluje možnosti grafického backendu, kontroly při zamrzání počítače a co uvést v hlášení o problému. Pokud CamCraft zobrazí hlášení o odmítnutí, vyhledejte je na stránce [Řešení potíží](@/guide/reference/troubleshooting.md).

## Můj program z postprocesoru vypadá v online prohlížeči G-kódu špatně

Nejprve porovnejte program se zobrazením dráhy nástroje v programu CamCraft. Pokud zobrazení dráhy nástroje vypadá správně, zkontrolujte nastavení prohlížeče dříve, než nahlásíte chybu postprocesoru:

- **Režim soustruhu nebo průměrový režim**: pro frézovací programy vypněte režim soustruhu/průměrový režim (například **Diameter Mode (Lathe)** v NC Viewer zmenšuje hodnoty X na polovinu a zkresluje oblouky).
- **Jednotky**: nastavte jednotky prohlížeče (`mm` nebo `inch`) podle výstupu svého postprocesoru.
- **Režim středu oblouku**: nastavte `G90.1` (absolutní) nebo `G91.1` (přírůstkový) podle toho, co vydává postprocesor.

Pokud program po kontrole těchto nastavení stále vypadá špatně, uveďte v hlášení chyby název postprocesoru, soubor projektu a vygenerovaný G-kód.

<a id="support-camcraft"></a>

## Podpořte CamCraft

Podpořte CamCraft prostřednictvím [GitHub Sponsors](https://github.com/sponsors/NeoTech) nebo pošlete [příspěvek přes Ko-fi](https://ko-fi.com/camcraft).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
