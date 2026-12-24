+++
title = "Drátové a hloubicí EDM"
description = "Operace Wire Contour (obrys drátem), Sinker Burn a Sinker Side Burn: stroj EDM a podmínky, které vyžadují, jejich nastavení a výchozí hodnoty a odmítnutí, se kterými se nejspíše setkáte."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Tato stránka je referencí pro druhy operací EDM na pásu karet [operací](@/guide/operations/_index.md): **Wire Contour**, jediný druh ve skupině **Wire EDM**, a **Sinker Burn** a **Sinker Side Burn** (s popiskem **Side Burn**), dva druhy ve skupině **Sinker EDM**. Samotné karty a to, co vybírá kliknutí, popisuje uvedená stránka; co obecně znamená odmítnutí, najdete v části [Jak číst odmítnutí](@/guide/reference/refusals.md).

Délky jsou v mm (v palcovém dokumentu v palcích); posuvové rychlosti jsou v mm/min. Nejprve jsou uvedeny drátové druhy; hloubicí druhy následují od části [Hloubení EDM](#sinker-edm).

Modrá ukazuje pohyb operace; čárkovaná oranžová ukazuje nájezd a odskok; šedá ukazuje obrobek. Tato schémata nejsou vygenerované NC dráhy a nemají žádné měřítko.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Drátové EDM: stroj, drát a postprocesor

**Drátový stroj EDM.** Operace Wire Contour (obrys drátem) vyžaduje upnutí, jehož soubor stroje deklaruje druh `wire_edm`. Knihovna obsahuje **Sodick ALC400G**; jsou u něj uvedeny pojezdy a mez úkosu. Dodává se s ním také ukázková počáteční sada: tři podmínky, výšky vedení a automatické navlékání (viz **Podmínky** níže). Ukázky umožní vygenerovat a postprocesovat první operaci Wire Contour. Nejsou to údaje firmy Sodick: před řezáním je nahraďte. Pro jiný stroj dodejte soubor s jeho vlastními údaji (klíče jsou uvedeny v části [Typy strojů](@/guide/check-and-post/machines.md)). Skupina **Wire EDM** na pásu karet se zobrazí jen tehdy, když je takový stroj nasazen. Na jakémkoli jiném stroji je operace odmítnuta ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first") a drátový stroj EDM zase nepřijme žádný jiný druh operace ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Žádný nástroj z knihovny.** Drát není nástroj z knihovny nástrojů: jeho průměr a jiskrová mezera pocházejí z **podmínky** EDM stroje, která je jediným zdrojem obou hodnot. Operace, která uvádí nástroj, je odmítnuta ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')") (operace obrys drátem nepoužívá žádný nástroj z knihovny - drátem je podmínka EDM stroje; pole nástroje nechte prázdné).

**Podmínky.** Soubor stroje uvádí své podmínky pod `edm.conditions`, každou s `id` a pro drátový řez také s `gap` (na stranu) a `wire_diameter`, převzatými z příručky vašeho stroje. CamCraft čte pouze tato dvě čísla; výkon a výplach zůstávají na řídicím systému, který je volí podle identifikátoru podmínky.

Soubor **Sodick ALC400G** obsahuje tři ukázkové podmínky pro drát 0.25 mm: `C110` (hrubování, mezera 0.04 mm), `C120` (dokončovací řez skim, mezera 0.02 mm) a `C130` (dokončení, mezera 0.01 mm). Každá má poznámku "EXAMPLE - not a Sodick figure". Soubor uvádí také ukázkové výšky vedení (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) a `edm.awt: true`, takže postprocesor Sodick zapisuje T91 / T90. Postup nahrazení ukázek:

1. Zkopírujte `sodick-alc400g.mch` a kopii dejte vlastní název modelu.
2. Do `edm.conditions` zapište jeden řádek pro každou podmínku z tabulky svého řídicího systému: její číslo C jako `id`, její jiskrovou mezeru na stranu jako `gap` a její drát jako `wire_diameter`.
3. Odstraňte ukázkové řádky, které ve vaší tabulce nejsou.
4. Nastavte `edm.lower_guide_z` a `edm.upper_guide_z` na výšky svých vedení. Pokud váš stroj nemá automatické navlékání, nastavte `edm.awt` na `false`.
5. Nasaďte kopii na upnutí. Operace, která uvádí odstraněný ukázkový identifikátor, je odmítnuta a hlášení jej jmenuje.

**Postprocesing a kontroly.** Drátové stroje obsluhují vestavěné postprocesory **Generic ISO Wire EDM** a **Sodick Wire EDM (Mark 21)**. Uživatelský postprocesor `.cps` může deklarovat `wireEdm = true`; jeho manifest a podpora stroje se před postprocesingem zkontrolují. Viz [Postprocesing](@/guide/check-and-post/posting.md). Kódy a podmínky EDM stroje musí pocházet z příručky skutečného řídicího systému. Program kontroluje prořez drátu, profil, bod navlékání, plán uvolnění a uvedené meze stroje. Simulate u drátového řezání neodebírá materiál z polotovaru: posuzují je kontroly drátu.

Postprocesor Sodick podporuje pouze svislé 2osé řezy. Odmítá úkos, 4osé profily, nepodporované pohyby s úhlovým slovem a ofsety G41/G42 z H-registrů na straně řídicího systému a v hlášení uvede název operace. CamCraft ověřuje jím vygenerovanou dráhu středu drátu, nikoli ofset zvolený zvlášť na řídicím systému. Ofsety dokončovacích řezů po stejné dráze nejsou podporovány. Když má drátový stroj v editoru stroje uvedeno **Tank** (ponořený nebo neponořený) a **Flushing** (vysoký nebo nízký), zapíše postprocesor Sodick po každém navlečení, před slovo podmínky, T94 / T89 a T84 / T85; pokud uvedeny nejsou, neprogramují se a nastavují se na řídicím systému. Slova pro napouštění a vypouštění vany, výplachové čerpadlo a pohon drátu se nikdy nezapisují. Výstup pro Sodick zůstává neověřen na skutečném řídicím systému.

<a id="wire-contour"></a>

## Wire Contour (drátový obrys)

<!-- catalog:examples:start -->
**Ukázkové příklady**

V katalogu zatím není žádný příklad.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Pohled shora na pohyb drátu od startovacího otvoru kolem profilu matrice.](../../../operation-paths.svg#WireContour)

**Použití:** řezání jednoho profilu skrz obrobek svislým nebo nakloněným drátem. **Matrice** si ponechává otvor (drát běží uvnitř profilu a výpadek vypadne); **razník** si ponechává díl (drát běží vně profilu). Řez začíná ve startovacím otvoru, vede přímo na dráhu, jednou obejde profil proti směru hodinových ručiček a vyjede zpět stejnou cestou, kterou přišel.

**Výběr:** jeden uzavřený profil, který se má řezat, na kartě Geometry. Bez výběru se řeže průchozí silueta modelu, která pak musí tvořit jediný obrys. Otevřené odříznutí používá jeden otevřený úsek, který na obou koncích dosahuje k okraji polotovaru, a stranu **Left** nebo **Right**. **Run-out clearance** udává, jak daleko za polotovarem leží bod navlékání a výběh.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Strana | Matrice - drát běží uvnitř profilu; nebo Razník - drát běží vně profilu |
| Geometrie | Startovací otvor zadán | vypnuto |
| Geometrie | Startovací otvor X / Startovací otvor Y | 0 / 0 při prvním zaškrtnutí |
| Geometrie | Ostré vnitřní rohy na poloměru drátu | ve výchozím stavu vypnuto |
| Geometrie | Úhel úkosu | 0 stupňů (svisle) |
| Geometrie | 4 osy (horní a dolní profil) | vypnuto |
| Výšky | Horní strana obrobku | horní strana modelu |
| Výšky | Spodní strana obrobku | spodní strana modelu |
| Průchody | Podmínka | (nic nevybráno) |

Není zde karta Lead in / Lead out ani karta Feeds (posuvové rychlosti): náběh je přímka od startovacího otvoru a rychlost řezání nastavuje generátor řídicího systému podle podmínky.

**Řezná spára.** Dráha je osa drátu: leží od profilu ve vzdálenosti rádius drátu + jiskrová mezera, na straně, kterou zadáte. Strana se nikdy neodhaduje z geometrie. Poznámky k vygenerované dráze uvádějí stranu, ofset a jeho dvě složky, šířku řezné spáry (dvojnásobek ofsetu) a startovací otvor.

**Korekce.** Wire Contour má režim korekce: počítač, řídicí systém nebo opotřebení. Při korekci v počítači zapíše postprocesor dráhu osy drátu. Při korekci v řídicím systému zapíše postprocesor, který ji podporuje (postprocesor Sodick LN2W), obrys součásti a ofset drátu nechá aplikovat řídicí systém pomocí G41 / G42. Pravidla pro drát v každém režimu stále posuzují dráhu osy drátu. Postprocesor, který neumí zapsat ofset pro řídicí systém, jej odmítne a uvede ho jménem.

**Dosah vedení.** Součást, jejíž počátek je na spodní straně součásti, projde postprocesorem, když je spodní vedení v Z0. Kontrola dosahu vedení nepovažuje zaokrouhlovací chybu čísel s plovoucí desetinnou čárkou za mezeru a její hlášení nikdy nevypisují "-0.000".

**Startovací otvor.** Zadejte jeho X a Y; nevybírá se v pohledovém okně. U matrice je to otvor ve výpadku, uvnitř profilu; u razníku je to otvor nebo hrana polotovaru vně profilu. V obou případech musí ležet od profilu dále, než je ofset řezné spáry.

**Výšky.** Jeden průchod obrobkem. Profil se snímá nahoře a dráha se programuje ve spodní rovině; spodek musí ležet pod vrškem.

**Podmínka.** Seznam Condition nabízí podmínky, které uvádí nasazený stroj. Podmínka, kterou stroj již neuvádí, zůstane zobrazena jako "... (not stated by the machine)" (stroj ji neuvádí), dokud nevyberete jinou.

**Průchody a uvolnění.** **Add skim** přidá průchod po hrubovacím řezu. U každého dokončovacího průchodu zvolte podmínku, příznak obrácení a pořadí v seznamu. Toto pořadí měníte tlačítky pro přesun a odebrání. Dokončovací průchody nelze kombinovat s úkosem, 4 osami, přídržnými můstky ani vypálením. **Freed piece captured** uvádí, že uvolněný kus zachytí lapač, magnet nebo přidržení na stroji. Druhou možností je **Hold with tabs**, která vyžaduje výslovně zadaný počet, šířku, polohy na profilu a **Tab cut-off condition**. **Burn out the pocket (no core)** odstraní vnitřek ofsetovými prstenci; **Wall clearance** musí být alespoň rovna ofsetu řezné spáry. Neúplný plán uvolnění se odmítne.

**Closing overlap** (uzavřené profily) vede řez před výběhem ještě o zadanou délku za místo uzavření, takže na začátku nezůstane stopa. Dokončovací průchod má stejné překrytí. Překrytí se odmítne s přídržnými můstky, na otevřeném úseku a při záporné délce. U otevřeného úseku vyřízne strana **Centre** štěrbinu podél linie úseku: řezná spára vypaluje obě strany a žádná strana se nezachovává. Dokončovací průchody fungují i na otevřených úsecích. Každý dokončovací průchod vjíždí znovu z volného prostoru na počátečním konci úseku. Obrácený dokončovací průchod na otevřeném úseku se odmítne a uvede se jménem.

**Úkos.** Kladný **Taper angle** rozšiřuje profil směrem dolů od horní roviny; záporný jej zužuje. Stroj musí uvádět maximální úkos. Nastavení nenulového úkosu se při Apply odmítne, pokud chybí `edm.max_taper_deg`, pokud jej úhel překračuje nebo pokud stroj U/V nemá roviny vedení. Stroje U/V používají geometrii svých vedení. Řídicí systémy se zadáním úhlovým slovem místo toho vyžadují v `edm.taper_angle` výslovně zadaný směr kladného úhlu a pravidlo pro rohy a k tomu kódy úkosu. CamCraft modeluje pravidla pro rohy `mitre` a `cone`. Kuželový náběh, který narazí na roh, se odmítne; přesuňte startovací otvor. Řídicí systém se zadáním úhlovým slovem neumí řezat rozdílný horní a spodní profil.

**4osé profily.** Vyberte jeden horní profil v horní rovině a jeden spodní profil ve spodní rovině. Zvolte párování podle délky oblouku nebo **By sync points** a nastavte **Twist tolerance**. Synchronizační páry lze zadat ručně nebo je sbírat volbou **Pick sync points in the viewport**: klikněte na vrchol horního profilu a potom na vrchol spodního profilu. **Apply** páry uloží. Vějíř může držet jeden koncový bod na místě, zatímco druhý prochází úsek. Překřížené pořadí párů, totožné tvořicí přímky a nejednoznačná celá otáčka v jednom koncovém bodě se odmítnou. Samostatné otevřené úseky se nespojují do profilu; vyberte plochu nebo jeden uzavřený řetězec hran.

Tam, kde se oba profily vůči sobě zkrucují, nemůže přímý drát ležet v ploše mezi nimi: odstupuje od ní až o toleranci zkroucení. **Stand off** určuje, kde. **Only where the surface twists** (výchozí) řeže každý přímý úsek na rozměr a drát odsazuje jen v místě zkroucení. **The same all round** odsadí každý úsek tak daleko, jak vyžaduje ten nejhorší. Zkroucení, které vyžaduje více než toleranci, se odmítne v místě, kde se nachází.

**Verify tolerance.** Kontrola před postprocesingem čte facety modelu. Facety šablonovaného (loft) modelu vystupují nad jeho skutečný povrch až o tětivovou toleranci, se kterou byl model facetován, takže správný 4osý řez se může jevit jako zaříznutí o několik mikrometrů. Tuto toleranci zadejte u řezu jako **Verify tolerance**: kontrola pak dovolí řezné spáře zasáhnout do facet nejvýše o tuto hodnotu a protokol uvede nejhlubší hodnotu, kterou propustila. 0 (výchozí) kontroluje facety tak, jak jsou. Zaříznutí se vždy odmítne s uvedením nejhlubší hodnoty v libovolné výšce, takže vidíte, zda jej vysvětluje tolerance modelu. Hodnota musí být menší než ofset řezné spáry a nejvýše 0.25 mm.

Řez s nastaveným **Taper angle** se posuzuje podle tětivové tolerance, kterou zaručuje samotný importér, tj. 0.005 mm. Model importovaný se sníženou věrností tuto toleranci nikdy nerozšiřuje: hrubý model činí kontrolu přísnější, ne volnější. Model, jehož přesnost CamCraft nezná (projekt uložený dříve, než CamCraft začal zaznamenávat věrnost sítě), se odmítne hlášením, které model jmenuje; importujte jej znovu, aby kontrola znala jeho přesnost.

**Vnitřní rohy.** Na kartě **Geometry** je volba **Sharp inside corners at the wire radius** ve výchozím stavu vypnutá: roh, drážka nebo zúžené místo, kam řezná spára nedosáhne, se odmítne. Zapněte ji jen tehdy, je-li vlastní rohový rádius drátu přijatelný. Dráha v ostrém vnitřním rohu zachovává vzdálenost rádius drátu + jiskrová mezera a poznámky k ní uvádějí největší neodříznutý zbytek a jeho polohu. Například drát 0.25 mm s jiskrovou mezerou 0.02 mm zanechá rohový rádius 0.145 mm. Tato povolená mez připouští ostré rohy 60 stupňů nebo více; nepřipouští libovolně úzké drážky ani ostré úhly. Odmítnutí s textem "even with sharp inside corners stated" (i se zadanými ostrými vnitřními rohy) znamená, že zbytek přesahuje tento rádius drátu + mezeru. Otevřete roh alespoň na 60 stupňů, zaoblete jej v modelu nebo zvolte podmínku s tenčím drátem.

Poznámka také jmenuje úzké zářezy: mělký zářez nebo drážka užší než dvojnásobek rádiusu drátu + mezery zůstane neodříznutá a poznámka to uvede spolu s touto šířkou. Při dokončovacích průchodech poznámka uvádí, co zanechá poslední průchod, protože žádný průchod neleží blíže k profilu než ten poslední; končí textem "(after the last pass, skim N)" (po posledním průchodu, dokončovacím N) a nahrazuje poznámku hrubovacího průchodu.

<a id="agie-wire-edm-agievision"></a>

## Drátové EDM Agie (AgieVision)

Nasaďte stroj **AGIECUT Classic 2S (template)** a nakonfigurujte jej podle instalovaného stroje. V nastavení **EDM** stroje přidejte hrubovací podmínku `AGIE_QN2` pro ocel pro práci za studena (materiál 0001) a drát Berco Cut 0.25 mm. Náhledovou mezeru nastavte na 0.005 mm. Použijte kvádrový polotovar v rozsahu XY 350 × 250 mm s prvním, nenatočeným počátkem obrobku na horní straně polotovaru. Náhledová mezera určuje umístění drátu v CamCraft. Řídicí systém používá k ofsetu jmenovitého obrysu vlastní technologii.

Vygenerujte svislou operaci **Wire Contour** a v **Post** vyberte **Drátové EDM Agie (AgieVision)**. Zvolte **One program** a nový adresář úlohy. **Separation cut length (mm)** nastavte na 1.0 pro uzavřené řezy a na 0 pro otevřené odříznutí. Úloha se otevře s nulovým počtem erozních kroků. Její soubory ISO, SBR a SBL uchovávejte pohromadě. Zkontrolujte výslednou kvalitu a v řídicím systému přiřaďte odpovídající technologii TECCUT. Před řezáním zkontrolujte ve FORMALCHECK a GRAFICHECK skutečný vztažný bod, pojezdy a ofsety. U uzavřených řezů zkontrolujte oddělení a podepření každého uvolněného kusu.

### Tloušťka polotovaru a ofsety pro QN2

Pro modelovaný razník přijímá QN2 změřené tloušťky polotovaru uvedené níže. Matrice, přímé odříznutí, skupina dvou razníků a razník z oblouků DXF vyžadují vždy polotovar 20 mm. Rozměry v tabulce jsou v milimetrech.

| Tloušťka polotovaru | Hrubování | Dořez 1 | Dořez 2 | Dořez 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft ověřuje rohy pomocí změřeného hrubovacího ofsetu pro zvolenou tloušťku. Rezerva na přímé ploše zahrnuje rádius drátu a při těchto tloušťkách se zaokrouhluje nahoru na 0.4 mm. Ostré vnější rohy mohou vyžadovat více místa. Postprocesor odmítne tloušťky mimo tabulku.

### Modelovaný razník s vnitřními rohy

Použijte jedno uzavřené svislé těleso s rovnými konci v rovinách polotovaru. Vyberte celý razník a **Side** nastavte na **Punch**. Potvrďte **Freed piece captured**. Celý 2 mm otvor pro navlečení drátu umístěte do odpadu uvnitř polotovaru. Kolmý náběh potřebuje alespoň 3 mm od otvoru a alespoň 3 mm přímé plochy na každé straně nájezdu.

Vybrání směřující dovnitř může projít, pokud hrubovací ofset dosáhne do každého jmenovitého rohu s přesností 0.002 mm. CamCraft také kontroluje, že každý segment umožňuje vytvořit své rohové spoje a že drát při svém pohybu nezasáhne nesousední plochy. Odmítne příliš těsné vybrání nebo razník bez volného nájezdu z vnější plochy.

### Konvexní průchozí otvor

Na stránce **Geometry** vyberte celou horní hranu jednoho konvexního průchozího otvoru ve svislé desce tloušťky 20 mm a nastavte **Side** na **Die**. Když upnutí drží výpadek, potvrďte **Freed piece captured**. CamCraft zkontroluje vybranou hranu vůči otvoru v celé výšce a odmítne slepé dno, neúplnou hranu nebo vnější okraj desky.

Celý otvor o průměru 2 mm pro navlečení drátu umístěte dovnitř otvoru. Nájezd musí z vnitřku otvoru dosáhnout k rovné stěně a minout ostatní stěny. CamCraft zkontroluje zbývající desku a dosah do rohů s hrubovacím ofsetem 0.245 mm. Ostrý pravoúhlý roh kontrolou dosahu neprojde. Úloha uvádí stranu matrice, takže řídicí systém použije ofset směrem dovnitř otvoru.

### Přímé otevřené odříznutí

Na stránce **Geometry** vyberte jednu přímou hranu rovnoběžnou s X nebo Y na ponechaném tělese plné výšky, která sahá k protilehlým plochám polotovaru tloušťky 20 mm. Zvolte **Left** nebo **Right** tak, aby řezná spára ležela na straně odpadu, a zrušte zaškrtnutí **Start hole stated**. Nastavte **Run-out clearance** nejvýše na 3.6 mm.

Na kartě **Passes** potvrďte **Both pieces clamped through all passes** a **Stock centered in installed XY travel**. Postprocesor prodlouží řez na každém konci o 4 mm do volného prostoru mimo materiál a umístí oddělené body nájezdu a výjezdu 3 mm směrem ke straně odpadu. Zkontroluje rohy polotovaru a pojezd s hrubovacím ofsetem a poloměrem drátu. Upnutí zaznamená zvolenou stranu a dva koncové body ve volném prostoru, s nulovou separací.

### Dva razníky v jedné úloze

Použijte dvě operace **Wire Contour** na stejném polotovaru tloušťky 20 mm a ve stejném upnutí. Pro každou operaci vyberte jiný úplný razník. Použijte stejný drát a podmínku QN2. U každého razníku zadejte otvor pro navlečení drátu a potvrďte zachycení. Mezi oblastmi řezání musí být volná mezera podél X nebo Y. Každá oblast zahrnuje razník, jeho otvor a nájezd, nejvzdálenější hrubovací roh a poloměr drátu. Pokud oblasti nelze oddělit podél žádné z obou os, CamCraft odmítne celou úlohu.

Použijte název úlohy nejvýše ze sedmi velkých písmen nebo číslic, který začíná písmenem. Úloha má dva objekty ISO, jeden SBR a jeden SBL. Na řídicím systému přiřaďte technologii a zkontrolujte pořadí uvolňování pro každou práci (work).

### Razník z DXF ve tvaru kruhu nebo oválu s rovnými stranami

Importujte DXF, umístěte jej na horní plochu polotovaru a na stránce **Geometry** vyberte jeden uzavřený řetězec pro svislý **Punch** se zachycením. Použijte polotovar tloušťky 20 mm a QN2. Kruh vyžaduje poloměr 6 až 15 mm a vodorovný nebo svislý radiální nájezd. Ovál s rovnými stranami vyžaduje dva stejné tečně navazující půlkruhy a dvě přímé strany rovnoběžné s X nebo Y, každou dlouhou nejméně 6 mm. Otvor umístěte nejméně 3 mm od profilu a do oválu najíždějte přes přímou stranu tak, aby na každé straně nájezdu zůstaly nejméně 3 mm přímé stěny.

Postprocesor vyžaduje, aby středy, poloměry a koncové body ležely na rastru ISO s pěti desetinnými místy. Kontroluje, že hrubovací řez mine zbytek výkresu a zůstane uvnitř polotovaru. Náhled používá mnohoúhelník opsaný kolem oblouků. Objekt ISO pro AgieVision zapisuje jmenovité oblouky `G03` proti směru hodinových ručiček s přírůstkovými středy `I` a `J`.

### Požadavek na CCB035 pro jeden razník

Pro jeden uzavřený polygonální razník z oceli tloušťky 20 mm s drátem Berco Cut 0.25 mm přidejte hrubovací podmínku `AGIE_BERCO_RA035` se stejnou náhledovou mezerou 0.005 mm a vyberte ji na kartě **Passes**. Úloha požaduje **CCB035** s Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm a zapnutou volbou rychlosti. Otevře se s nulovým počtem erozních kroků. S touto podmínkou se odmítají jiné tloušťky, otvory matric, otevřená odříznutí, skupiny razníků a razníky z DXF s oblouky.

Před přiřazením technologie zkontrolujte, že TECCUT zobrazuje `TYPE:VS` a předvolí `estbca25nsn060b035020`. Zkontrolujte pět ofsetů v tomto pořadí: 0.234, 0.189, 0.154, 0.139 a 0.129 mm. CamCraft používá první ofset pro své hrubovací kontroly volného prostoru. Pokud se technologie nebo ofsety liší, zastavte. Ra 0.35 µm je požadovaná drsnost povrchu.

### Vyžádání drátu Cobra Cut D 0.25 mm pro jeden 40 mm razník

Pro jeden uzavřený polygonální razník z oceli tloušťky 40 mm s drátem Cobra Cut D 0.25 mm přidejte hrubovací podmínku `AGIE_COBRA_RA030` (kvalita **CCD030**, Ra 0.30 µm, 4 průchody) nebo `AGIE_COBRA_RA070` (kvalita **CCD070**, Ra 0.70 µm, 3 průchody) se stejnou náhledovou mezerou 0.005 mm. Drát Cobra nastavují jak obrobek (piece), tak práce (work). Zkontrolujte ofsety v tomto pořadí: 0.250, 0.170, 0.145 a 0.135 mm pro CCD030; 0.245, 0.165 a 0.140 mm pro CCD070. S těmito podmínkami se odmítají jiné tloušťky, otvory matric, otevřená odříznutí, skupiny razníků a razníky z DXF s oblouky.

### Jmenovitá kontrola pro Classic Cut 2S

Pomocí **Setup → Post → Agie nominal inspection** vytvořte kontrolní upnutí z jednoho uzavřeného otvoru z DXF. Použijte referenční polotovar tloušťky 10 mm s počátkem obrobku v ose Z na jeho horní ploše a drátový nástroj 0.25 mm. Zadejte střed otvoru o průměru 3 mm pro navlečení drátu, který se celý vejde dovnitř otvoru. Vyberte uloženou operaci a použijte **Export Agie inspection setup**.

Export pro AgieVision obsahuje jmenovitou geometrii a nulový počet pracovních kroků. Použijte jej ke kontrole geometrie na řídicím systému. Příkazy CLI a MCP a kontrolní hlášení řídicího systému najdete v části [postup exportu pro kontrolu](@/guide/automate/mcp.md#agie-nominal-inspection).

## Odmítnutí operace Wire Contour

Při **Apply** nebo při vytvoření, týkající se podmínky:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (operace drátového obrysu Wire Contour vyžaduje ve svém upnutí drátový elektroerozivní stroj - podmínky EDM stroje udávají průměr drátu a jiskrovou mezeru);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (operace drátového obrysu Wire Contour neuvádí žádnou podmínku EDM) - vyberte některou na kartě Passes; "it states none - add edm.conditions to the machine file" znamená, že soubor stroje žádnou neuvádí;
- "machine ... states no EDM condition \"...\" (it states ...)" - toto id v souboru stroje není;
- "machine ...: EDM condition \"...\" states no gap" (nebo "no wire_diameter") - do dané podmínky doplňte chybějící číslo.

Při **Generate**, týkající se geometrie a startovního otvoru (každé začíná "wire contour:" (drátový obrys)):

- "no profile to cut" (žádný profil k řezu);
- Otevřený profil se stranou Die nebo Punch: pro podporovaný otevřený řez použijte Left nebo Right. Více uzavřených profilů vyžaduje samostatné operace a starty.
- "the profile crosses itself - a wire path cannot cross its own kerf" (profil protíná sám sebe - dráha drátu nemůže křížit vlastní řeznou spáru);
- Profil s nulovou plochou nebo zúžení, drážka či vnitřní roh těsnější, než dovoluje řezná spára: opravte profil nebo použijte podmínku s tenčím drátem.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (není zadán startovní otvor - uzavřený profil se řeže z bodu navlečení; drát nelze navléct skrz plný materiál) - zaškrtněte **Start hole stated** a zadejte X a Y;
- Startovní otvor na dráze nebo v rámci ofsetu její řezné spáry: posuňte otvor dál od profilu. U matrice se drát navléká uvnitř výpadku; u razníku vně ponechané součásti.
- "the workpiece's bottom (...) does not stand below its top (...)" (spodek obrobku neleží pod jeho horní stranou).

Na hlášení, které uvádí nějaké místo, lze kliknout a zobrazit toto místo v záběru. Další hlášení najdete v části [Řešení potíží](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Hloubicí EDM

Hloubicí elektroerozivní stroj (die-sink) vypaluje dutinu tak, že zavádí tvarovou elektrodu dolů v ose Z do obrobku; čelo elektrody se okopíruje do součásti, zvětšené o jiskrovou mezeru. CamCraft obsahuje dva druhy hloubení: **Sinker Burn**, tedy zanoření do hloubky (s volitelným orbitem na dně), a **Sinker Side Burn**, totéž zanoření následované jedním bočním pohybem, který vysune jednu stěnu ven.

**Hloubicí elektroerozivní stroj.** Oba druhy vyžadují upnutí, jehož soubor stroje deklaruje druh `sinker_edm`, a tento soubor musí uvádět osu Z ("Z axis: required for a sinker EDM machine"). Žádný soubor hloubicího stroje se nedodává. Skupina **Sinker EDM** na pásu karet se zobrazí jen tehdy, když je takový stroj namontován. Na jakémkoli jiném stroji je operace odmítnuta ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first") a hloubicí elektroerozivní stroj nepřijímá žádné frézování, soustružení, plazmu ani drátové řezání.

**Elektroda je nástroj z knihovny.** Na rozdíl od drátu je elektroda nástroj druhu **Sinker electrode** v knihovně nástrojů. Její čelo může být obdélníkový blok s ostrými rohy nebo uzavřený obrys vytažený podél Z. Příkaz MCP `electrode_from_faces` odvodí elektrodu z ploch dutiny, včetně kapes se zaoblenými rohy, tvarů L a otočených obdélníků. Pomocí `list_features` určete vodorovné dno a každou rovinnou svislou stěnu. Zadejte tyto výběry, `undersize` nebo id `condition` stroje (ne obojí), `stub` držáku a ofset `pickup`. Volitelný poloměr `orbit` také zmenší obrys elektrody. Kontrola vypalování přičte k odvozené ploše jiskrovou mezeru dané podmínky. Na stránce nástroje:

| Pole nástroje | Význam |
|---|---|
| Rozměr elektrody v X | rozměr vypalovací plochy podél X |
| Rozměr elektrody v Y | rozměr vypalovací plochy podél Y |
| Délka břitu | délka elektrody pod držákem: největší hloubka, do které může vypalovat, aniž by se zanořil její držák |
| Délka stopky | ofset upínacího místa: od horní plochy elektrody nahoru k upínacímu místu, od kterého jej řídicí systém měří |

U elektrody vytvořené z tělesa jsou X a Y krajní rozměry obrysu. Projekt a knihovna nástrojů si tento obrys uchovávají; změna rozměru bez odpovídajícího obrysu se odmítne. Náhled nástroje zůstává obdélníkový, takže nezobrazuje skutečný řez tělesem.

Elektroda neotáčí vřetenem, takže její otáčky jsou 0 a nemá žádný rádius rohu. Nástroj se odmítne, pokud uvádí něco jiného:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (hloubicí elektroda neotáčí vřetenem – její otáčky musí být nulové);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (hloubicí elektroda uvádí rozměr Y ve své šířce; její průměr je rozměr X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (čelo hloubicí elektrody má ostré rohy – rádius rohu se nemodeluje).

Hloubicí operace používá pouze hloubicí elektrodu a žádný jiný druh operace ji nepoužívá: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (mezi nástroji není žádná hloubicí elektroda – operace Sinker Burn s ní provádí řez; přidejte ji do knihovny nástrojů), nebo "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (uvedená položka je jiného druhu; operace Sinker Burn provádí řez hloubicí elektrodou).

**Podmínky.** Soubor stroje uvádí své podmínky pod `edm.conditions`, stejně jako u drátového EDM. Podmínka pro hloubení uvádí `gap` (jiskrovou mezeru na stranu, větší než 0 a nejvýše 0.5 mm) a může uvádět `undersize` (podměrek elektrody na stranu, který vyžaduje, nejvýše 1 mm a ne menší než mezera); nikdy neuvádí `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). Vyjiskřování čte pouze mezeru: hrot elektrody se zastaví o tuto vzdálenost nad dnem vyjiskření.

**Orbitální pohyby.** Sinker Burn může na dně provádět orbitální pohyb. Soubor stroje uvádí pod `edm.orbits`, které vzory jeho řídicí systém nabízí (u každého `kind` – `circular`, `vector` nebo `planetary` – a vlastní `word` řídicího systému pro něj), a pod `edm.max_orbit_radius` největší povolený poloměr orbitálního pohybu. Ani jedno se nepředpokládá: stroj, který neuvádí žádné orbitální pohyby, žádný nepřijímá, a stroj, který neuvádí maximum, nepřijímá také žádný.

**Postprocesing.** Postprocesor "Sinker EDM (ISO)" slouží pro hloubicí EDM a je jediný, který to umí: každý jiný postprocesor se zastaví s hlášením "... does not serve ..., a sinker EDM machine". Slova pohybu zapisuje sám a každý kód EDM bere z `edm.codes` v souboru stroje – slovo jednotek (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, volitelně `{f}`) a `end`. Pokud stroj některý kód neuvádí, postprocesor se zastaví a hlášení tento kód jmenuje. Zapisuje přímý Sinker Burn a pro Sinker Side Burn boční pohyby posuvovou rychlostí rovnoběžné s osou. Boční pohyb posuvovou rychlostí musí zachovat konstantní Z a kladnou posuvovou rychlost. Stroj musí poskytovat `edm.codes.side` s `{x}`, `{y}`, `{z}` a `{f}`. Boční pohyb menší než rozlišení programu se odmítne. Podmínka, kterou `edm.conditions` stroje neuvádí, a orbitální pohyb se odmítnou a hlášení je jmenuje. Neověřeno na skutečném řídicím systému EDM.

**Ověření.** Vyhodnocení programu při každém pohybu provádí řez polotovaru čelem elektrody zvětšeným o jiskrovou mezeru. Elektroda z tělesa používá svůj skutečný obrys; obdélníková elektroda používá svůj kvádr. Zobrazení polotovaru zatím hloubicí elektrodu nevykresluje a oznamuje to: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (zobrazení polotovaru zatím nemá prvek hloubicí elektrody – vyjiskření posuzuje vyhodnocení programu).

## Sinker Burn

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Boční pohled na elektrodu, která se zanořuje do dutiny a provádí odskok.](../../../operation-paths.svg#SinkerBurn)

**K čemu:** vyjiskření dutiny ve tvaru čela elektrody, přímo dolů v ose Z. Elektroda najede rychloposuvem na nájezdovou rovinu nad bodem vyjiskření, sjede posuvovou rychlostí do hloubky vyjiskření (její hrot je o jiskrovou mezeru nad dnem vyjiskření), volitelně tam provede orbitální pohyb, aby rozšířila dutinu do stran, a rychloposuvem vyjede zpět nahoru. Zvolte jej pro slepou dutinu, žebro nebo detail, na který frézovací nástroj pro frézování nedosáhne; jedna operace je jedno zanoření v jednom bodě.

**Výběry:** bod vyjiskření se zadává jako X a Y; je to střed čela elektrody. Orbitální pohyb má také volitelné řádky **Orbit start stated** a **Orbit exit stated** se zadanými souřadnicemi X a Y. Sinker Side Burn má řádky **Side move start stated** a **Side move exit stated**. Jsou to zadané body, ne výběry ve výřezu. Přímé zanoření bez orbitálního pohybu nepřijímá body začátku ani výjezdu.

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Geometrie | Vyjiskřit v X / Vyjiskřit v Y | 0 / 0 |
| Geometrie | Podmínka EDM | (prázdné) – zadejte id podmínky stroje |
| Výšky | Nájezdová rovina | rovina bezpečné vzdálenosti z návrhu |
| Výšky | Horní plocha obrobku | horní strana modelu |
| Výšky | Základna dna dutiny | spodní strana modelu |
| Průchody | Hloubka od | Horní plocha obrobku (hloubka dolů); nebo Dno dutiny (odstup nahoru); nebo Hrot elektrody (dolů od nájezdu) |
| Průchody | Hloubka | 5 mm |
| Průchody | Otáčení | Žádný (prosté zanoření); nebo Kruhový, Vektorový, Planetární |
| Průchody | Poloměr orbitálního pohybu | 0.1 mm při prvním výběru vzoru |
| Průchody | Vektory (pouze Vektorový) | 4, od 1 do 72 |
| Průchody | Počet oběhů (pouze Planetární) | 1, od 1 do 20 |
| Posuvové rychlosti | Posuvová rychlost serva | 50 mm/min |

Karta Lead in / Lead out zde není: elektroda vjíždí přímo dolů.

**Hloubka.** Hloubka se odečítá od zvolené základny: dolů od horní plochy obrobku, nahoru od základny dna dutiny (nad ní zůstane odstup; 0 vyjiskří přesně až k ní), nebo dolů od nájezdové roviny. Ať zvolíte kteroukoli, dno vyjiskření nesmí přejít přes základnu dna dutiny ani přes nejnižší bod modelu a musí ležet pod horní plochou obrobku.

**Orbitální pohyb.** Kruhový orbitální pohyb oběhne jednou po kružnici o poloměru orbitálního pohybu na dně vyjiskření; vektorový vyjíždí a vrací se v zadaném počtu rovnoměrně rozložených směrů; planetární se rozvíjí po spirále v zadaném počtu oběhů a potom projede kružnici. Každý se před odskokem vrátí do středu. Vzor musí být takový, jaký stroj uvádí, a poloměr nesmí překročit jeho maximum.

Poznámky vygenerované dráhy uvádějí hloubku a základnu, dno vyjiskření a Z hrotu, jiskrovou mezeru a základnu dna dutiny a u orbitálního pohybu vzor, poloměr a počet pohybů.

**Dimenzování pro hrubování a dokončování.** **Electrode pass** volí Jedna elektroda, Hrubovací (zmenšená) nebo Dokončovací (na míru). Hrubovací a Dokončovací také uvádějí **Finished cavity X/Y**. Rozměr elektrody určuje podměrek z podmínky. Kontrola rozměru zahrnuje dvojnásobek součtu jiskrové mezery a poloměru orbitálního pohybu v XY. Hrubování musí zůstat uvnitř hotové dutiny; dokončování musí dosáhnout jejího rozměru. Odstup hrotu ode dna se rovná podměrku minus poloměr orbitálního pohybu. Dokončovací vektorový orbitální pohyb vyžaduje počet směrů dělitelný čtyřmi, aby dosáhl na všechny čtyři stěny. Orbitální pohyb, který vyjiskří příliš nebo nechá dokončovací rozměr nedosažený, se odmítne.

**Vrstvy a opotřebení.** **Layer step** může rozdělit zanoření do vrstev. **Measured wear** a **Measured over** udávají délku ztracenou na vyjiskřené hloubce. Obě hodnoty se vyžadují společně. Naměřené opotřebení má přednost před rychlostí opotřebení z podmínky; pokud chybí obojí, vyjiskřování probíhá bez korekce. Poznámky dráhy uvádějí tuto rychlost, krok vrstvy, nejhlubší přikázanou polohu hrotu a zbývající délku elektrody. Korekce nadále podléhá kontrolám dna a délky elektrody.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Ukázkové příklady**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Boční pohled na elektrodu, která se zanořuje, posouvá se k jedné stěně a vrací se.](../../../operation-paths.svg#SinkerSideBurn)

**K čemu:** posunutí jedné stěny vyjiskřené dutiny o malou hodnotu směrem ven po zanoření. Elektroda se zanoří stejně jako u Sinker Burn, potom se posuvovou rychlostí posune do strany podél jedné osy o zadanou hodnotu, vrátí se do středu a rychloposuvem vyjede nahoru. Zvolte jej pro dokončení nebo dosažení rozměru jedné strany dutiny elektrodou vyrobenou s podměrkem; pro rovnoměrné zvětšení na všech stranách použijte místo toho Sinker Burn s orbitálním pohybem.

Karty Geometry, Heights a Feeds a také **Depth from** a **Depth** na kartě Passes jsou stejné jako u Sinker Burn, se stejnými výchozími hodnotami. Místo orbitálního pohybu obsahuje karta Passes:

| Karta | Nastavení | Výchozí hodnota |
|---|---|---|
| Průchody | Vyjiskřovaná stěna | Stěna +X; nebo stěna -X, stěna +Y, stěna -Y |
| Průchody | Stěna se posune o | 0.1 mm |
| Průchody | Podměrek elektrody | 0.2 mm (na stranu) |

**Dovolený posun.** Elektroda je na každé straně menší než hotová dutina o svůj podměrek; jiskrová mezera už jeho část spotřebuje. Stěna se proto smí posunout nejvýše o podměrek zmenšený o mezeru z podmínky. Větší posun by vyjiskřoval do součásti a odmítne se s hlášením, které jej jmenuje; nikdy se za vás nezkrátí. Výchozí čísla jsou návrh k úpravě, ne hodnoty pro váš stroj.

Poznámky vygenerované dráhy uvádějí posun a jeho stěnu, Z vyjiskření a Z hrotu, podměrek, jiskrovou mezeru a zbývající dovolený posun.

Side Burn nabízí také **Layer step**, **Measured wear** a **Measured over**. Uplatňuje se pouze naměřené osové opotřebení; samotná rychlost opotřebení z podmínky boční vyjiskřování nekoriguje. Boční pohyb a návrat probíhají na poslední korigované poloze hrotu. Boční opotřebení boční pohyb neprodlužuje.

## Odmítnutí u hloubení

Při **Apply** nebo při vytvoření, k číselným hodnotám bočního vyjiskřování (každé hlášení začíná "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (boční hodnota neposune žádnou stěnu – zadejte kladnou, konečnou hodnotu);
- "an electrode undersize of ... per side is not a finite, non-negative number" (podměrek elektrody na stranu není konečné nezáporné číslo);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (boční pohyb vyjiskřuje do součásti – překračuje podměrek elektrody na stranu);
- jakmile je zadána podmínka, také odmítnutí týkající se podmínky a dovoleného posunu uvedená níže u Generate.

Při **Generate**, ke stroji a podmínce (hlášení bočního vyjiskřování uvádějí "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (Sinker Burn vyjiskřuje na hloubicím EDM; stroj tohoto upnutí je jiného druhu);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (operace Sinker Burn neuvádí žádnou podmínku EDM – uveďte jednu z podmínek daného stroje, její jiskrová mezera určuje polohu, kam se umístí elektroda) – zadejte ji na kartě Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (stroj neuvádí žádný oddíl EDM, a tedy ani tuto podmínku) – přidejte do souboru stroje oddíl `edm` s `conditions`;
- "machine ... states no EDM condition \"...\"" (stroj neuvádí tuto podmínku EDM) – toto ID v souboru stroje není;
- "machine ...: EDM condition \"...\" states no gap" (podmínka EDM neuvádí mezeru) – doplňte k této podmínce mezeru.

K orbitálnímu pohybu (pouze Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (stroj tento orbitální pohyb v edm.orbits neuvádí – vypalujte bez orbitálního pohybu, nebo vyberte vzor, který stroj nabízí);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (stroj neuvádí maximální poloměr orbitálního pohybu, takže orbitální pohyb podle něj nelze zkontrolovat);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (poloměr orbitálního pohybu překračuje maximální poloměr orbitálního pohybu stroje);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (orbitální pohyb s tímto poloměrem nic neposune – zadejte kladný poloměr).

K hloubce a k tomu, jakou má roli elektroda (každé hlášení začíná "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (tato hloubka nic nevypálí – zadejte kladnou hloubku);
- "the servo feed ... must be positive" (posuvová rychlost servopohonu musí být kladná);
- "the cavity floor datum (...) stands above the work top (...)" (základna dna tvarové dutiny leží nad horní plochou obrobku);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (hloubka sahá až za základnu dna tvarové dutiny) – vypalujte méně hluboko, nebo základnu snižte, pokud dutina opravdu sahá hlouběji;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (hloubka sahá až za dno modelu);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (dno vypalování nezasahuje do obrobku, jehož horní plocha je výše uvedena);
- "the approach plane Z ... must stand above the work top Z ..." (přibližovací rovina musí ležet nad horní plochou obrobku) – zvyšte přibližovací rovinu na kartě Heights;
- Jiskrová mezera tak velká jako hloubka vypalování: vypalujte hlouběji, nebo zvolte menší mezeru, aby elektroda pronikla do obrobku.
- Vypalování hlubší, než je délka elektrody: použijte delší elektrodu, nebo vypalujte méně hluboko, aby držák zůstal nad obrobkem.

K dovolenému posunutí stěny u bočního vypalování (každé hlášení začíná "sinker side burn:"):

- Mezera větší než podměrek, který má elektroda: zvolte podmínku, jejíž mezera se do podměrku vejde.
- Posunutí větší než podměrek minus mezera: posuňte stěnu méně, nebo použijte elektrodu s větším podměrkem.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (Sinker Side Burn se pohybuje podél jedné osy a orbitální pohyb nepřijímá; pro orbitální pohyb použijte Sinker Burn).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
