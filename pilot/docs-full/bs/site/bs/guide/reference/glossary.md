+++
title = "Rječnik pojmova"
description = "Šta znače pojmovi u CamCraftu, riječima koje koristi aplikacija, uz stranicu vodiča koja obrađuje svaki od njih."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Svaka stavka objašnjava kako CamCraft koristi pojam i sadrži link na stranicu vodiča koja ga detaljno obrađuje. Pojmovi su navedeni abecednim redom engleskih naziva.

**Adaptivna.** Vrsta operacije Milling 2D (glodanje) koja izvodi grubu obradu područja adaptivnim prolazima, a ujedno i jedna od strategija za 3D Pocket (džep). Pogledajte [Operacije](@/guide/operations/_index.md).

**Mogućnosti.** Maska koju `.cps` postprocesor deklariše u svom manifestu: 1 za glodanje i 2 za struganje. Za postprocesor koji ne deklariše masku smatra se da ne podržava struganje, tako da CamCraft nikada ne nagađa šta neki dijalekt podržava. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

**Preneseni pripremak.** Materijal koji ostaje nakon jednog stezanja. Kasnije stezanje može ga uzeti kao izvor pripremka umjesto sirovog pripremka, tako da provjera i obrada ostatka materijala vide već uklonjeni materijal. Nova stezanja mogu od aktivnog stezanja preuzeti i pripremak i nultu tačku radnog predmeta. Pogledajte [Stezanja](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Sudar.** Pomak koji udara u steznu napravu. Postprocesor provjerava cijeli program na sudare i odbija ga zapisati kada neki pomak udari u nju. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL podaci.** Podaci o položaju rezača: neutralna lista položaja alata koju CAM izrađuje prije nego što je bilo koji postprocesor pretvori u G-kod. Pogledajte [Od modela do mašine](@/guide/model-to-machine.md#the-five-steps).

**Dijalekt.** Vlastita varijanta G-koda upravljačke jedinice, koju zapisuje skripta postprocesora. Stranica Post nudi dijalekte po nazivu. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

**Probni hod.** Pokretanje programa bez rezanja (prazan hod, bez stvarnog reza), radi sigurnog pronalaženja alarma i pogrešnih pomaka. Pogledajte [Od modela do mašine](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Zaseban konverter iz izvornih CAD datoteka u SolidCraft dizajne (`.sc`). Nije dio CamCrafta. Pogledajte [Od modela do mašine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generisanje.** Izračunava putanju alata neke operacije i provjerava je. Generisanje koje ne može napraviti sigurnu putanju zaustavlja se s porukom koja navodi spornu postavku ili geometriju i nikada ne ostavlja djelimičnu putanju. Pogledajte [Operacije](@/guide/operations/_index.md#generating).

**Neželjeno zasijecanje.** Materijal uklonjen s dijela na mjestu gdje program reže u model (nastaje neželjeni rez). Postprocesor odbija program s takvim zasijecanjem, a Deviate pokazuje gdje se ono nalazi. Pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md#common-post-refusals).

**Držač alata.** Držač alata koji steže rezač. Profil držača crta se u uređivaču alata ili se uzima iz biblioteke držača, a držač koji udara u dio označava se kao upozorenje na operaciji. Vodič daje detalje na stranici [Alati i biblioteke alata](@/guide/set-up/tools.md#holders-and-profiles).

**Tijelo držača.** Tijelo držača, dio iznad njegovog vrha koji se crta na kartici Body u uređivaču alata. Provjerava se u odnosu na dio kao i ostatak držača. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Pogonjeni alati.** Pogonjeni alat u revolverskoj glavi struga ili glodačko-strugarske mašine. Kada putanja navodi C uglove vretena, radi se o obradi pogonjenim alatom: S riječ pokreće pogonjeni alat, a obradak se okreće samo po C. Pogledajte [Stezanja](@/guide/set-up/setups.md#machines).

**MCP.** Model Context Protocol. `camcraft-cli mcp` poslužuje CamCraft kao MCP server, tako da AI agent može njime upravljati bez korisničkog interfejsa, putem istih naredbi s mogućnošću poništavanja koje koristi prozor. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#headless-posting).

**Glodanje-struganje.** U CamCraftu to je strug (višenamjenski strugarski centar) koji obavlja i glodanje pogonjenim alatima, obično na C osi, tako da u jednom stezanju i gloda i struže. Mill-turning u grupi Setup prikazuje i grupe operacija glodanja i grupe operacija struganja. Ugrađena mašina je `millturn.mch` (Multitasking 5-axis). Ista riječ ponekad se koristi za struganje na glodalici, što je drugačije stezanje: pogledajte tu stavku. Pogledajte [Stezanja](@/guide/set-up/setups.md#machines).

**Model.** Uvezena 3D mreža, STEP datoteka ili SolidCraft dizajn (STL, OBJ, STEP, `.sc` ili `.solidcraft`) koji opisuje dio. Uvezite ga pomoću **File > Import model…**. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md#a-first-toolpath).

**Izvorna datoteka.** Vlastita datoteka CAD programa (`.f3d`, `.sldprt`), s historijom karakteristika koja se može uređivati. CamCraft je ne otvara: izvezite STEP ili je konvertujte pomoću programa Dutchman. Pogledajte [Od modela do mašine](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Operacija.** Jedan korak obrade: alat, područje za rez i način rezanja, koji se zadaju na njenim karticama Geometry, Heights, Passes, Lead in / Lead out (prilaz alata i odmicanje alata), Feeds (posmaci) i (kod nekoliko vrsta) Machine. Pogledajte [Operacije](@/guide/operations/_index.md).

**Dio.** Fizički komad koji se obrađuje. Modeli ga opisuju, pripremak se rezom oblikuje u njega, a Deviate upoređuje obrađeni pripremak s njim. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md#a-first-toolpath).

**Postprocesor.** Skripta `.cps` koja pretvara operacije u NC program za jednu upravljačku jedinicu. Stezanje bira svoj postprocesor na stranici Post ili učitava vlastiti pomoću **Load post (.cps)**. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#post-processors).

**Smanjena vjernost.** STEP model uvezen s grubljom mrežom nego što uvoznik obećava. Stranica modela to označava, a kontrolna provjera programa odbija postprocesiranje na osnovu ocjena za koje ne može jamčiti dok se model ponovo ne uveze s većim budžetom STEP faceta. Pogledajte [Prvo pokretanje](@/guide/getting-started/first-run.md#a-first-toolpath).

**Odbijanje.** CamCraft odbija radnju koju ne može učiniti sigurnom. Odbijeno postprocesiranje (postprocesor), izmjena ili generisanje ne zapisuje ništa i navodi svoj razlog; to nije rušenje programa. Pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md).

**Preostali materijal.** Materijal koji je nakon ranijih operacija još neodrezan i od kojeg polaze kasnije operacije i obrada ostatka materijala. **Frame rest** pomjera pogled na najgore neodrezano mjesto. Pogledajte [Operacije](@/guide/operations/_index.md#checking).

**Stezanje.** Jedan način na koji se dio drži na jednoj mašini: njegov pripremak, nulta tačka radnog predmeta, mašina, postprocesor, stezne naprave, alati i operacije. Pogledajte [Stezanja](@/guide/set-up/setups.md).

**Plan stezanja.** Tekstualna stranica za jedno stezanje s popisom njegovih alata po redoslijedu izmjene, s dužinama reza i brzog hoda te procijenjenim vremenom. **Export setup sheets…** ih zapisuje; postprocesiranje ne. Pogledajte [Stezanja](@/guide/set-up/setups.md#setup-sheets).

**Pojedinačna rečenica.** Način rada upravljačke jedinice koji izvrši jedan red, a zatim čeka. To je siguran način za prolazak kroz novi program korak po korak. Pogledajte [Probna provjera](@/guide/fundamentals/proving-out.md).

**Zastarjela.** Operacija čija putanja alata više ne odgovara ulaznim podacima: model, pripremak, alat, nulta tačka radnog predmeta ili njene vlastite postavke promijenjeni su nakon što je generisana. Zastarjela operacija blokira postprocesiranje dok se ponovo ne generiše. Pogledajte [Operacije](@/guide/operations/_index.md#generating).

**Dubina rezanja po prolazu.** Dubina reza po prolazu duž ose alata, postavka na kartici Passes. Pogledajte [Operacije](@/guide/operations/_index.md#the-settings-tabs).

**Razmak između prolaza.** Bočna udaljenost između susjednih prolaza, postavka na kartici Passes. Auto primjenjuje zakon visine neravnina kod vrsta operacija koje ga nude. Pogledajte [Operacije](@/guide/operations/_index.md#the-settings-tabs).

**Prepust.** Dužina od vrha alata do čeone površine vrha držača: spiralni utor plus drška, prikazana na profilu držača alata. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md#holders-and-profiles).

**Pripremak.** Sirovi blok iz kojeg se reže dio (rez): kvadar, valjak ili kopija modela, a zadaje se pomoću **Stock** u grupi Setup. Verify i simulacija izvode rez u njemu. Pogledajte [Stezanja](@/guide/set-up/setups.md).

**Dodatak za obradu.** Materijal ostavljen na dijelu da ga ukloni kasnija operacija, zadaje se kao **Stock to leave** na kartici Passes. Pogledajte [Operacije](@/guide/operations/_index.md#the-settings-tabs).

**Broj alata.** Broj `T` koji program poziva (naziva se i broj mjesta u magacinu). Mora odgovarati alatu postavljenom na to mjesto na mašini i redu tog alata u tabeli alata upravljačke jedinice. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md).

**Korekcija alata.** Izmjerena dužina (`H`) i radijus (`D`) alata, pohranjeni u upravljačkoj jedinici pod njegovim brojem alata. Pogledajte [Od modela do mašine](@/guide/model-to-machine.md#at-the-machine).

**Vreteno alata.** Vreteno koje okreće rezni alat, za razliku od radnog vretena koje drži steznu glavu. Njime upravlja S iz postprocesora za glodanje. Pogledajte [Postavke](@/guide/set-up/setups.md#machines).

**Putanja alata.** Kretanja reznog alata koja operacija generiše i kešira u samoj operaciji. **Paths** prikazuje sve keširane putanje alata odjednom. Pogledajte [Operacije](@/guide/operations/_index.md#generating).

**Struganje na glodalici.** Glodalica koja se koristi kao strug: dio se okreće u vretenu glodalice, strugarski alati stoje na stolu, a svaki alat ima vlastitu nultu tačku radnog predmeta. Neke radionice i ovo zovu "mill-turn", ali to nije CamCraftova vrsta Mill-turn (pogonjeni alati na strugu). CamCraft za to na stezanju za glodalicu ima način rada s dijelom u vretenu, koji se postavlja samo preko MCP-a. Vrh stezne čahure i susjedni alati na stolu još se ne provjeravaju na sudare: te razmake provjerite sami.

**Verify.** Provjera cijelog programa prije nego što se zapiše: na simuliranom pripremku nema neželjenog zasijecanja, nijedno kretanje ne udara u steznu napravu i nijedno kretanje ne prekoračuje ograničenje koje navodi montirana mašina. Pogledajte [Postprocesiranje](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**WCS.** Koordinatni sistem obratka u kojem je program napisan. Svaka postavka ima svoj, a postprocesor ga označava od G54 do G59. Pogledajte [Postavke](@/guide/set-up/setups.md#work-offset).

**Nulta tačka radnog predmeta.** Položaj koordinatnog sistema obratka (WCS) na pripremku, koji se postavlja pomoću **Origin** u grupi Setup. Visine mjerene od nulte tačke radnog predmeta očitavaju nultu tačku postavke. Pogledajte [Postavke](@/guide/set-up/setups.md#work-offset).

**Radno vreteno.** Vreteno koje drži steznu glavu na strugu ili glodačko-strugarskom centru. Odjeljak struganja počinje na njemu, a brzina pri konstantnom broju obrtaja (G97) veća od najveće dozvoljene za steznu glavu, navedene u postavci, odbija se, a ne ograničava. Pogledajte [Postavke](@/guide/set-up/setups.md#machines).

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=bs&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
