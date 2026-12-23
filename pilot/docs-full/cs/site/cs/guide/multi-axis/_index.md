+++
title = "Víceosové obrábění"
description = "Indexované a simultánní víceosové obrábění: co CamCraft dělá u každého druhu, jak ho nastavit a co se kontroluje."
sort_by = "weight"
weight = 5
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/_index.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Víceosové obrábění přidává ke třem lineárním osám rotační osy. Tento oddíl popisuje čtyři druhy víceosového obrábění, co CamCraft u každého dělá, co nastavujete vy a co CamCraft kontroluje, než se program vygeneruje postprocesorem. Popisuje CamCraft ve větvi `main` a otevřeně říká, kde nějaká funkce zatím neexistuje.

| Typ | Rotační osy | Jak to nazývá CamCraft | Stránka |
|---|---|---|---|
| 4osé indexované (3+1) | Jedna rotační osa se natočí do pevného úhlu, poté následuje 3osé obrábění | Nakloněná rovina (3+2) pouze s úhlem A | [Indexované obrábění](@/guide/multi-axis/indexed.md) |
| 5osé indexované (3+2) | Dvě rotační osy drží pevnou orientaci, poté následuje 3osé obrábění | Nakloněná rovina (3+2) s A a B | [Indexované obrábění](@/guide/multi-axis/indexed.md) |
| 4osé plynulé | Jedna rotační osa se otáčí během obrábění | Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided | [Plynulé 4osé obrábění](@/guide/multi-axis/continuous-4-axis.md) |
| 5osé simultánní | Všechny osy se pohybují současně | 5-Axis Contour, 5-Axis Parallel, Swarf, Advanced Swarf, 5-Axis Flow, Multi-Axis Rough, Multi-Axis Contour, Multi-Axis Deburr | [Simultánní 5osé obrábění](@/guide/multi-axis/simultaneous-5-axis.md) |

Nejprve si přečtěte [Stroje, kinematika a TCP](@/guide/multi-axis/machines-and-tcp.md): který soubor stroje připojíte, rozhoduje o tom, co je dovoleno, a zvolený postprocesor rozhoduje o tom, zda se naklopené pohyby vůbec vygenerují. Seznam [kontrol](@/guide/multi-axis/checks.md) uvádí, co se odmítne a co jen vyvolá varování.

## Stroje dodávané s rotační osou

Ze souborů strojů v `assets/machines/` jich šest uvádí rotační osu. Všechny ostatní dodávané stroje jsou 3osé (nebo jsou to soustruhy).

| Soubor stroje | Rotační osy | Poznámky |
|---|---|---|
| `doosan-dnm.mch` (Doosan DNM 5700 + stůl s rotační osou) | A kolem X, pojezd od -360000 do 360000 stupňů, bez `nose_to_axis` | Stůl A. Páruje se s `doosan-dnm.cps`. Katalog neuvádí žádnou hodnotu vzdálenosti od čela vřetene k ose, takže každá operace se odmítne, dokud upnutí neuvede vlastní (`SetSetupNoseToAxis`). Čistě 3osý stroj je `doosan-dnm-3axis.mch` (Doosan DNM 5700). |
| `tormach-770mx-microarc4.mch` (Tormach 770MX + microARC 4) | A kolem X, bez uvedeného limitu pojezdu A, `nose_to_axis` 10.6 palce | Stůl A. Páruje se s `tormach.cps`, který indexuje osu A a do výstupu zapisuje i A, které se otáčí během operace (`G93`). Soubor uvádí rychlost osy A 360 stupňů za minutu. |
| `haas-vf2-hrt210.mch` (Haas VF-2 + HRT210) | A kolem X (`table_rh`), bez uvedeného limitu pojezdu A, `nose_to_axis` 457.6 mm | Stůl A. Páruje se s `haas.cps`, který indexuje osu A a do výstupu zapisuje i A, které se otáčí během operace (`G93`). Soubor uvádí rychlost osy A 4500 stupňů za minutu. Čistě 3osý stroj je `haas-vf2.mch` (Haas VF-2). |
| `tilthead.mch` (5osý s naklápěcí hlavou) | A kolem X a B kolem Y, každá od -120 do 120 stupňů, nesou hlavu | Naklápění typu hlava–hlava. 5osý stroj v této sadě. |
| `ac-trunnion-mach4.mch` (5osý s kolébkou AC (Mach4, příklad)) | A kolem X, od -120 do 30 stupňů, nese C kolem Z, od -720 do 720 stupňů | Kolébka typu stůl–stůl pro `mach4.cps`, bez řízení špičky nástroje. Jde o příklad: všechna čísla jsou vymyšlená, proto nahraďte pojezdy, střed otáčení osy A a ofset osy C naměřenými hodnotami svého stroje. |
| `millturn.mch` (víceúčelový 5osý) | C kolem Z, od -360 do 360 stupňů | Soustružnicko-frézovací (poháněné nástroje); osa C nic nenaklápí. |

Chcete-li do souboru vlastního stroje přidat rotační osu, postupujte podle [`docs/MACHINE-ONBOARDING.md`](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md): uveďte rotační díl s jeho směrem `axis`, jeho `travel` ve stupních a (u stolu, který otáčí obrobkem) jeho `nose_to_axis`.

## Související stránky

- Kompletní indexovaná úloha na stroji Tormach 770MX s rotační osou microARC 4, od modelu po program vygenerovaný postprocesorem, je v [Vaše první 4osá součást](@/guide/getting-started/first-4axis-part.md).
- Plynulá úloha na stejném stroji, od modelu po program vygenerovaný postprocesorem a řez naprázdno, je v [Váš první plynulý 4osý program](@/guide/getting-started/first-continuous-4axis-part.md).
- Referenční popis jednotlivých operací víceosového obrábění je v [Operace víceosového obrábění](@/guide/multi-axis/operations-multiaxis.md).
- Co každý typ stroje znamená pro upnutí a operace, najdete v [Typy strojů](@/guide/check-and-post/machines.md).
- Pokud je postprocesing odmítnut, viz [Jak číst odmítnutí](@/guide/reference/refusals.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2F_index.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2F_index.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
