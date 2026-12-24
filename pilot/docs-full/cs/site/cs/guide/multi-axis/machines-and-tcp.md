+++
title = "Stroje, kinematika a TCP"
description = "Stroje typu stůl-stůl, hlava-hlava a s naklápěcí hlavou, které meze os platí a co který postprocesor dělá s nakloněnými pohyby."
weight = 1
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Co soubor stroje říká programu CamCraft

Strom `parts` v souboru stroje uvádí každou osu v pořadí, v jakém se pohybuje. Díl rotační osy nese směr `axis` (přímku, kolem které se otáčí), `travel` ve stupních a díly pod ním. Vyplývají z toho tři věci:

- **Naklápí stroj nástroj?** CamCraft na to odpovídá geometricky. Stroj umí naklápět, pokud některá rotační osa uvádí směr, který není sloupcem Z. Stůl C (osa podél Z) nenaklápí nic. Rotační osa bez uvedeného směru se počítá jako nenaklápějící nic: schopnost musí být uvedena, nikdy se nepředpokládá.
- **Otáčí rotační osa obrobkem, nebo nástrojem?** Rotační osa, která má ve stromu pod sebou hlavu, otáčí nástrojem; rotační osa bez ní otáčí obrobkem. [Kontrola otočení při indexaci](@/guide/multi-axis/checks.md) platí pouze pro rotační osy, které otáčejí obrobkem.
- **Které meze platí?** Pojezd každé rotační osy se posuzuje pro každý pohyb a lineární osy se posuzují podle vlastních zdvihů.

## Stroje se stolem, hlavou a naklápěcí hlavou

- **Stůl-stůl nebo pouze stůl (kolébka nebo stůl 4. osy).** Rotační osa otáčí obrobkem. Dodávané soubory `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` a `haas-vf2-hrt210.mch` mají každý jeden stůl A kolem X. Vzorová kolébka `ac-trunnion-mach4.mch` má osu A kolem X, která nese otočnou desku C; její čísla jsou vymyšlená. Součást sedí na rotační ose, takže posunutí počátku musí ležet na středové přímce rotační osy (viz [Indexované obrábění](@/guide/multi-axis/indexed.md)).
- **Hlava-hlava nebo naklápěcí hlava.** Rotační osy nesou vřeteno, takže součást stojí v klidu. `tilthead.mch` je právě takový: A kolem X, potom B kolem Y, potom hlava, každá osa omezená na -120..120 stupňů.
- **Soustružnicko-frézovací stroj (poháněné nástroje).** `millturn.mch` má osu C kolem Z. Je to rotační osa vřetene pro práci s poháněnými nástroji a pro rotační obrábění, ne naklopení.

Proč na tom záleží:

- **Dosah.** Kontrola stroje posuzuje vypočtené úhly rotačních os vůči jejich pojezdům a lineární pohyby vůči jejich zdvihům.
- **Které meze platí.** Stroj, jehož jediná rotační osa je kolem X, se posuzuje přes osu nástroje: zadaná poloha, například A0 B180, se čte jako jí odpovídající A180. Pro podporovaný řetězec s osou A kolem X a osou B kolem Y řeší CamCraft úhly rotačních dvojic v pořadí, které uvádí soubor stroje. Postprocesor, kontrola pojezdů i přehrávání používají totéž řešení.
- **Singularity a změny větve řešení.** Podporovaný výpočet A/B zachovává předchozí stav rotačních dvojic a odmítne řezný pohyb, který vyžaduje přeskočení na jinou větev. Nejde o model dynamiky rotačních os každého řídicího systému. Ověřte program v simulaci řídicího systému a zkontrolujte skutečné meze stroje.

## TCP, RTCP a bez TCP

TCP (také nazývané RTCP nebo TCPM) je režim řídicího systému, v němž je programovaným bodem špička nástroje a řídicí systém pohybuje lineárními osami tak, aby špička během otáčení rotačních os zůstávala na dráze. Bez něj musí program obsahovat kompenzační lineární pohyby. `tormach.cps` a `haas.cps` je počítají pro stůl A kolem X. `mach4.cps` podporuje indexované obrábění na kolébce AC; souběžný pohyb rotačních os odmítá.

Postprocesor čte `machine.rtcp` ze souboru stroje (hodnota je true, když některá rotační osa udává směr mimo Z) a provede toto:

| Postprocesor | Naklopené pohyby |
|---|---|
| `fanuc.cps` | Když je `machine.rtcp` true, aktivuje `G43.4 H<tool>` jednou pro každý nástroj a modálně zapisuje slova rotačních os. Odmítne (započítané varování, výstup postprocesoru je zablokován) naklopení na stroji bez naklápěcí rotační osy, písmeno, pro které stroj neuvádí žádnou rotační osu, naklopení uvnitř skupiny pevného cyklu a jedinou rotační osu zadanou podél -X. |
| `doosan-dnm.cps` | Stejná větev `G43.4`, když je `machine.rtcp` true. Když je false, větev bez TCP indexuje pouze stůl A: vyžaduje kódy pro zpevnění (zablokování brzdou) a uvolnění rotační osy deklarované ve stroji nebo ve volbách postprocesoru a odmítá slova B nebo C. |
| `tormach.cps` | Bez TCP. Stůl kolem X se indexuje mezi operacemi; osa A, která se otáčí uvnitř operace, se zapisuje v `G93` s pohyby X Y Z, které vypočítá postprocesor. Viz [Indexované obrábění](@/guide/multi-axis/indexed.md) a [Souvislé 4osé obrábění](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Bez TCP. Stůl A kolem X se indexuje mezi operacemi; osa A, která se otáčí uvnitř operace, se zapisuje v `G93` s pohyby X Y Z, které vypočítá postprocesor; jakékoli jiné naklopení je odmítnuto. Viz [Indexované obrábění](@/guide/multi-axis/indexed.md) a [Souvislé 4osé obrábění](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Bez TCP. Indexuje kolébku AC typu stůl-stůl se změřenými údaji o středech otáčení. Odmítá současný pohyb rotačních os. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Odmítají každý naklopený pohyb: tyto postprocesory nemají výstup RTCP. |
| `carvera.cps` | Odmítá každý naklopený pohyb: postprocesor je 3osý. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Soustružnické postprocesory; `fanuc-lathe.cps` zpracovává úseky s poháněnými nástroji v ose C a odmítá slova A/B. |

Odmítnuté naklopení je započítané varování, které zablokuje výstup postprocesoru, takže se do souboru nemůže dostat nepozorovaně.

### Když váš řídicí systém nemá TCP

Použijte postprocesor, který podporuje skutečnou konfiguraci stroje. Bez TCP podporují `tormach.cps` a `haas.cps` souvislé obrábění s osou A kolem X, zatímco `mach4.cps` podporuje pouze indexované obrábění AC. Nerozšiřujte tyto režimy na jiné uspořádání rotačních os.

Ve větvi bez TCP postprocesoru `doosan-dnm.cps` se první indexování zapíše explicitně, i když jde o A0, a to i po výměně nástroje. Postprocesor vyžaduje deklarované kódy pro zpevnění (zablokování brzdou) a uvolnění rotační osy. Před použitím výstupu zkontrolujte požadavky zvoleného postprocesoru.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
