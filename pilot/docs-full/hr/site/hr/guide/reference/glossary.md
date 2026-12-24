+++
title = "Pojmovnik"
description = "Što znače CamCraftovi pojmovi, riječima koje koristi aplikacija, uz stranicu vodiča koja obrađuje svaki od njih."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Svaka natuknica navodi kako CamCraft koristi pojam i povezuje na stranicu vodiča koja ga detaljno obrađuje. Pojmovi su navedeni abecednim redom (prema engleskim nazivima).

**Adaptive.** Vrsta operacije 2D glodanja koja adaptivnim prolazima izvodi grubu obradu područja, a ujedno i jedna od strategija operacije 3D džep. Pogledajte [Operacije](@/guide/operations/_index.md).

**Mogućnosti.** Maska koju postprocesor `.cps` deklarira u svojem manifestu: 1 za glodanje i 2 za tokarenje. Za postprocesor koji ne deklarira masku smatra se da ne podržava tokarenje, pa CamCraft nikada ne nagađa što neki dijalekt podržava. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

**Preneseni pripremak.** Materijal koji ostaje nakon nekog stezanja. Kasnije stezanje može ga uzeti kao izvor pripremka umjesto sirovog pripremka, tako da verifikacija i obrada ostataka materijala vide već uklonjeni materijal. Nova stezanja mogu iz aktivnog stezanja prenijeti i pripremak i nultočku obratka. Pogledajte [Stezanja](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Sudar.** Pomak pri kojem dolazi do udarca u steznu napravu. Postprocesor provjerava cijeli program na sudare i odbija ga zapisati kada neki pomak udari u napravu. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL podaci.** Podaci o položaju rezača (cutter location): neutralni popis položaja alata koji CAM izrađuje prije nego što ga bilo koji postprocesor pretvori u G-kod. Pogledajte [Od modela do stroja](@/guide/model-to-machine.md#the-five-steps).

**Dijalekt.** Vlastita inačica G-koda pojedine upravljačke jedinice, koju zapisuje skripta postprocesora. Stranica Post nudi dijalekte po nazivu. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

**Probni hod.** Izvođenje programa bez rezanja (gibanje alata kroz zrak) radi sigurnog otkrivanja alarma i pogrešnih pomaka. Pogledajte [Od modela do stroja](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Zaseban pretvarač iz izvornih CAD datoteka u SolidCraft konstrukcije (`.sc`). Nije dio CamCrafta. Pogledajte [Od modela do stroja](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Izračunava putanju alata za operaciju i provjerava je. Generiranje koje ne može izraditi sigurnu putanju alata zaustavlja se s porukom koja imenuje spornu postavku ili geometriju i nikada ne ostavlja djelomičnu putanju alata. Pogledajte [Operacije](@/guide/operations/_index.md#generating).

**Zarezivanje u dio.** Materijal uklonjen s izratka na mjestu gdje program zarezuje u model. Postprocesor odbija program s takvim zarezivanjem, a Deviate pokazuje gdje se ono nalazi. Pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md#common-post-refusals).

**Držač alata.** Držač alata koji steže rezni alat. Profil držača alata crta se u uređivaču alata ili se preuzima iz biblioteke držača alata, a držač alata koji udara u izradak označava se upozorenjem na operaciji. Pojedinosti su u vodiču na stranici [Alati i biblioteke alata](@/guide/set-up/tools.md#holders-and-profiles).

**Tijelo držača alata.** Tijelo držača alata, dio iznad njegova vrha koji se crta na kartici Body u uređivaču alata. Provjerava se u odnosu na izradak kao i ostatak držača alata. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Pogonjeni alati.** Pogonjeni alat u revolverskoj glavi tokarilice ili tokarsko-glodačkog centra. Kada putanja alata zadaje C-kutove vretena, riječ je o radu s pogonjenim alatom: riječ S pokreće pogonjeni alat, a obradak se okreće samo po osi C. Pogledajte [Stezanja](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` poslužuje CamCraft kao MCP poslužitelj, tako da ga AI agent može upravljati bez grafičkog sučelja putem istih naredbi s mogućnošću poništavanja koje koristi i prozor. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#headless-posting).

**Tokarsko-glodački centar.** U CamCraftu je to tokarilica (višezadaćni tokarski centar) koja i gloda pogonjenim alatima, obično na osi C, pa glodanje i tokarenje obavlja u jednom stezanju. Mill-turning u skupini Setup prikazuje i skupine operacija glodanja i skupine operacija tokarenja. Ugrađeni stroj je `millturn.mch` (Multitasking 5-axis). Ista se riječ ponekad koristi za tokarenje na glodalici, što je drukčije stezanje: pogledajte tu natuknicu. Pogledajte [Stezanja](@/guide/set-up/setups.md#machines).

**Model.** Uvezena 3D mreža, STEP datoteka ili SolidCraft konstrukcija (STL, OBJ, STEP, `.sc` ili `.solidcraft`) koja opisuje izradak. Uvezite ga naredbom **Model** u skupini File. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md#a-first-toolpath).

**Izvorna datoteka.** Vlastita datoteka CAD programa (`.f3d`, `.sldprt`), s njegovom poviješću značajki koja se može uređivati. CamCraft je ne otvara: izvezite STEP ili je pretvorite pomoću alata Dutchman. Pogledajte [Od modela do stroja](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operacija.** Jedan korak strojne obrade: alat, područje koje se reže i način rezanja, zadani na karticama Geometry, Heights, Passes, Lead in / Lead out, Feeds i (kod nekoliko vrsta) Machine. Pogledajte [Operacije](@/guide/operations/_index.md).

**Izradak.** Fizički komad koji se strojno obrađuje. Modeli ga opisuju, iz pripremka se izrezuje, a Deviate s njim uspoređuje obrađeni pripremak. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocesor.** Skripta `.cps` koja operacije pretvara u NC program za jednu upravljačku jedinicu. Stezanje odabire svoj postprocesor na stranici Post ili učitava vlastiti naredbom **Load post (.cps)**. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

**Smanjena vjernost.** STEP model uvezen s grubljom mrežom od one koju uvoznik jamči. Stranica modela to označava, a provjera programa prije postprocesiranja odbija postprocesiranje na temelju ocjena za koje ne može jamčiti dok se model ponovno ne uveze s većim ograničenjem broja STEP faceta. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md#a-first-toolpath).

**Odbijanje.** CamCraft odbija radnju koju ne može učiniti sigurnom. Odbijeno postprocesiranje, izmjena ili generiranje ne zapisuje ništa i navodi razlog; to nije rušenje programa. Pogledajte [Kako čitati odbijanje](@/guide/reference/refusals.md).

**Preostali materijal.** Materijal koji je nakon prethodnih operacija još neodrezan i od kojeg polaze kasnije operacije i obrada ostataka materijala. **Frame rest** usmjerava pogled na najlošije neodrezano mjesto. Pogledajte [Operacije](@/guide/operations/_index.md#checking).

**Stezanje.** Jedan način na koji se izradak drži na jednom stroju: njegov pripremak, nultočka obratka, stroj, postprocesor, stezne naprave, alati i operacije. Pogledajte [Stezanja](@/guide/set-up/setups.md).

**Plan stezanja.** Tekstualna stranica za jedno stezanje s popisom alata redoslijedom izmjene, s duljinama rezanja i brzog hoda te procijenjenim vremenom. **Export setup sheets…** zapisuje te planove; postprocesiranje ih ne zapisuje. Pogledajte [Stezanja](@/guide/set-up/setups.md#setup-sheets).

**Pojedinačni blok.** Način rada upravljačke jedinice u kojem se izvede jedan redak, a zatim se čeka. To je siguran način za prolazak kroz novi program korak po korak. Pogledajte [Uhodavanje programa](@/guide/fundamentals/proving-out.md).

**Zastarjelo.** Operacija čija putanja alata više ne odgovara svojim ulaznim podacima: model, pripremak, alat, nultočka obratka ili njezine vlastite postavke promijenili su se nakon što je generirana. Zastarjela operacija blokira postprocesiranje dok se ponovno ne generira. Pogledajte [Operacije](@/guide/operations/_index.md#generating).

**Dubina po koraku.** Dubina rezanja po prolazu duž osi alata, postavka na kartici Passes. Pogledajte [Operacije](@/guide/operations/_index.md#the-settings-tabs).

**Bočni pomak.** Bočni razmak između susjednih prolaza, postavka na kartici Passes. Auto primjenjuje zakon visine šiljka ondje gdje ga vrsta operacije nudi. Pogledajte [Operacije](@/guide/operations/_index.md#the-settings-tabs).

**Duljina izboja.** Duljina od vrha alata do čeone plohe na vrhu držača alata: spiralni žlijeb i drška zajedno, prikazani na profilu držača alata za taj alat. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md#holders-and-profiles).

**Pripremak.** Sirovi komad iz kojeg se reže izradak: kvadar, valjak ili kopija modela, zadan naredbom **Stock** u skupini Setup. Verifikacija i simulacija režu u njega. Pogledajte [Stezanja](@/guide/set-up/setups.md).

**Dodatak za završnu obradu.** Materijal ostavljen na izratku kako bi ga uklonila kasnija operacija, zadan kao **Stock to leave** na kartici Passes. Pogledajte [Operacije](@/guide/operations/_index.md#the-settings-tabs).

**Broj alata.** Broj `T` koji program poziva (naziva se i brojem mjesta u spremniku alata). Mora odgovarati alatu postavljenom na to mjesto na stroju i retku tog alata u tablici alata upravljačke jedinice. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md).

**Korekcija alata.** Izmjerena duljina alata (`H`) i polumjer (`D`), pohranjeni u upravljačkoj jedinici pod brojem tog alata. Pogledajte [Od modela do stroja](@/guide/model-to-machine.md#at-the-machine).

**Vreteno alata.** Vreteno koje okreće rezni alat, za razliku od glavnog vretena koje nosi steznu glavu. Pokreće ga S iz postprocesora za glodanje. Pogledajte [Stezanja](@/guide/set-up/setups.md#machines).

**Putanja alata.** Pomaci reznog alata koje operacija generira i sprema u predmemoriju uz tu operaciju. **Paths** prikazuje sve spremljene putanje alata odjednom. Pogledajte [Operacije](@/guide/operations/_index.md#generating).

**Tokarenje na glodalici.** Glodalica koja se koristi kao tokarilica: izradak se okreće u vretenu glodalice, tokarski alati stoje na radnom stolu, a svaki alat ima vlastitu nultočku obratka. Neke radionice i to zovu "mill-turn", ali to nije CamCraftova vrsta Mill-turn (pogonjeni alati na tokarilici). CamCraft za to na stezanju za glodalicu ima način rada s izratkom u vretenu, koji se postavlja samo preko MCP-a. Za čelo stezne čahure i susjedne alate na stolu sudari se još ne provjeravaju: te zračnosti provjerite sami.

**Verifikacija.** Provjera cijelog programa prije nego što se zapiše: na simuliranom pripremku nema neželjenog zarezivanja alata, nijedan pokret ne udara u napravu i nijedan pokret ne prekoračuje granicu koju navodi postavljeni stroj. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Koordinatni sustav obratka u kojem je napisan program. Svako stezanje ima svoj, a postprocesor ga označava od G54 do G59. Pogledajte [Stezanja](@/guide/set-up/setups.md#work-offset).

**Nultočka obratka.** Položaj WCS-a na pripremku, koji se postavlja pomoću **Origin** u grupi Setup. Visine mjerene od nultočke obratka uzimaju nultočku tog stezanja. Pogledajte [Stezanja](@/guide/set-up/setups.md#work-offset).

**Glavno vreteno.** Vreteno koje nosi steznu glavu na tokarilici ili tokarsko-glodačkom centru. Sekcija programa za tokarenje otvara se na njemu, a brzina s konstantnim brojem okretaja (G97) veća od one dopuštene za steznu glavu u tom stezanju odbija se, umjesto da se ograniči. Pogledajte [Stezanja](@/guide/set-up/setups.md#machines).

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
