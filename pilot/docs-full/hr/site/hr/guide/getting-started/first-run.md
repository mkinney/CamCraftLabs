+++
title = "Prvo pokretanje"
description = "Prozor, vrpca i prva putanja alata."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

## Najprije isprobajte u pregledniku

Kada izdanje ove web-stranice ima verziju za preglednik, [CamCraft u pregledniku](@/app.md) otvara ga bez ikakve instalacije (potreban je preglednik s WebGL2: aktualni Chrome, Firefox, Edge ili Safari), pa možete razgledati prozor opisan u nastavku; ako je nema, ta stranica to navodi, a naslovnica kaže o kojem je slučaju riječ. Verzija za preglednik otvara model ili projekt pomoću preglednikova odabira datoteka. Save i Save As preuzimaju projekt. Post preuzima program kada je Output postavljen na jedan objedinjeni program; zasebna datoteka za svaku operaciju odbija se. Plan stezanja, popis alata, STL obrađenog sirovca i izvoz biblioteke alata također se preuzimaju kao datoteke. Naredbe za datoteke koje trebaju mapu ili alat za odabir koji preglednik još nema (nedavne datoteke, datoteke tema, datoteke naprava i biblioteka naprava te nekoliko izvoza kao što su datoteka za kontrolu Agie, DXF profila i datoteke držača alata) zasivljene su ili se odbijaju uz razlog naveden u statusnom retku. Za stvarni rad instalirajte [verziju za stolno računalo](@/guide/getting-started/install.md).

## Prozor

Prečaci na ovoj stranici napisani su s tipkom Ctrl. Na macOS-u umjesto nje pritisnite Cmd (Cmd+N, Cmd+O i tako dalje): CamCraft ih ondje veže uz tipku Command.

- **Traka aplikacije** tamna je pruga na samom vrhu. Na njezinoj su lijevoj strani naziv CamCraft i izbornici **File**, **Edit**, **View**, **Operations**, **Window** i **Help**; zatim brze radnje **Save**, **Undo** i **Redo**, gumb **Home** (početna stranica, opisana u nastavku) i kartica otvorenog dokumenta s gumbom za zatvaranje. Na desnoj su strani **Donate**, **Feedback**, **Help** i **Settings**. Svaki se izbornik gradi iz iste tablice naredbi kao i vrpca, pa se pojedina naredba nalazi samo u jednom izborniku, a stavka koja otvara dijaloški okvir završava s "…". **Operations** navodi Setups, Stock i Origin, po jedan podizbornik za svaki odjeljak operacija, Generate te Simulate, Paths i Deviate. **View** ima podizbornik **Panels** (prikaz ili skrivanje okana preglednika, svojstava, strojeva i AI Chata, rasporedi okana, vraćanje izgleda) i podizbornik **Theme** (teme, **Browse…** i načini za poremećaje raspoznavanja boja). Kada je prozor preuzak, izbornici koji ne stanu premještaju se iza izbornika **More**.
- **Vrpca** je kartica ispod trake aplikacije. Njezine kartice slijede redoslijed rada: **Setup**, po jedna kartica za svaki odjeljak operacija koje stroj može izvoditi, **Simulate** i **Post**. Stroj za glodanje ima Setup, 2D, 3D, Drill, Multi-axis, Simulate i Post; tokarilica ima Setup, Drill, Turn, Simulate i Post. Otvaranjem operacije odabire se kartica njezina odjeljka. Svaka grupa ima svoj naziv ispod gumba (na kartici Setup to su File, Setup, Edit i View; na kartici odjeljka Create, Toolpath, Inspect i Output; na kartici Simulate to su Playback, Stock i View; na kartici Post to su Output i File). Kliknite naziv grupe kako biste otvorili izbornik sa svim naredbama te grupe. U prozoru visokom najmanje 800 točaka gumbi imaju natpise; u nižem prozoru redak prikazuje samo ikone, a opis uz svaki gumb navodi njegovu naredbu. U uskom prozoru gumbi postaju uži, zatim se grupa sažima u jedan gumb, a potom u izbornik **»** na kraju retka; nijedna se naredba ne izostavlja. Tipke Left i Right služe za pomicanje među karticama.
  - **Setup:** grupa File sadrži {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (uvoz modela, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekt, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) i **Save As** (Ctrl+Shift+S). Grupa Setup sadrži {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (nultočka obratka) i {{ <icon name="tools" /> }} **Tools**. Grupa Edit sadrži **Undo** (Ctrl+Z) i **Redo** (Ctrl+Y). Grupa View sadrži **Panels** i **Theme**. **Panels** prikazuje ili skriva Browser, Properties, Machines i AI Chat. **Panel setups...** sprema rasporede okana; **Reset layout** vraća zadani izgled.
  - **Način rada stroja** (Milling – glodanje, Turning – tokarenje, Mill-turning – tokarilica-glodalica) jedan je gumb na lijevoj strani retka kartica. Kliknite ga, a zatim redak, kako biste promijenili radni prostor.
  - **Kartice operacija** ovise o načinu rada stroja. Za glodanje postoje **2D**, **3D**, **Drill** i **Multi-axis**; tokarilica ima **Turn**. Grupa Create navodi operacije. Kliknite operaciju desnom tipkom miša kako biste je prikvačili (najviše četiri prikvačene). Grupa Toolpath (putanja alata) sadrži {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) i **Delete**. Inspect sadrži {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) i {{ <icon name="act-frame-all" /> }} **Frame** (F). Output sadrži **Post** (Ctrl+P).
  - Kartica odjeljka prikazuje svoje operacije u jednom retku. Ako je kartica preuska, posljednje se sažimaju iza gumba **More** koji ih sve navodi. Zasivljena operacija u svojem skočnom opisu navodi razlog.
  - **Simulate:** reproducirajte putanju alata pomoću **Simulate**, usporedite obrađeni sirovac s modelom pomoću **Deviate**, prikažite **Paths** ili pomoću **Frame** uklopite scenu u prikaz.
  - **Post:** {{ <icon name="act-post" /> }} **Post** zapisuje program; **Save** i **Save As** spremaju projekt.
  - **Search commands** polje je na desnom kraju retka kartica. Pritisnite **S** (kada nijedno tekstno polje ne prima unos s tipkovnice) ili kliknite polje, upišite dio naziva, kartice, grupe ili putanje u izborniku te pritisnite Enter ili kliknite redak kako biste pokrenuli naredbu, bez obzira na to na kojoj se kartici nalazi. Naredba koja se trenutačno ne može pokrenuti navedena je zasivljeno.
  - **Fold** sažima vrpcu na redak kartica kako bi prikaz dobio prostor retka s naredbama; **Open** je vraća. CamCraft pamti taj odabir za sljedeće pokretanje.
- **Preglednik** navodi sadržaj dokumenta: {{ <icon name="tree-part" /> }} modele, {{ <icon name="tree-setup" /> }} postavke stezanja s njihovim {{ <icon name="tree-stock" /> }} sirovcem, {{ <icon name="tree-machine" /> }} strojem, {{ <icon name="act-post" /> }} postprocesorom, {{ <icon name="tree-fixture" /> }} napravama i {{ <icon name="tools" /> }} alatima te {{ <icon name="tree-op-group" /> }} operacije.
  - Svaki redak operacije ima riječ stanja: **current**, **never** (još nije generirana), **stale**, **review**, **refused** (postprocesor je odbija) ili **blocked**. Mirni redak ili redak s upozorenjem prikazuje svoju riječ na kraju retka; redak sa stanjem stale ili review, kao i redak s upozorenjima, nosi i oznaku upozorenja. Redak sa stanjem refused ili blocked, ili redak čije generiranje nije uspjelo, umjesto te riječi nosi oznaku pogreške i gumb "Show ... in Issues" (s nazivom operacije). Gumb otvara karticu Issues na retku te operacije, gdje je naveden razlog. Tekst koji se prikazuje pri prelasku pokazivačem počinje riječju stanja i vrstom operacije te sadrži upozorenja tog retka.
  - Redovi se sklapaju pomoću svojih strelica, a oko u retku skriva ga ili prikazuje. Izborni gumb u retku stezanja čini to stezanje aktivnim. Povucite operaciju da biste promijenili redoslijed u programu: ispuštanje na gornjih 30 posto retka stavlja je ispred tog retka, a ispuštanje na ostatak stavlja je iza njega.
  - Tipkovnica radi u stablu: tipke sa strelicama kreću se po redovima, lijeva i desna strelica sklapaju i rasklapaju, Enter otvara redak kao i klik, a F2 preimenuje grupu modela.
  - Alati dokumenta pripadaju prozoru **Tool library** – ćelija Tools na vrpci ili izbornik View ovog preglednika: on navodi svaki alat te ga otvara, uređuje i briše. Pod stezanjem, **Tools in this setup** navodi alate koje koriste operacije tog stezanja, s njihovim brojevima alata.
  - Redak Machine prikazuje **not set** uz oznaku upozorenja kada stezanje nema stroj; klik otvara stranicu stroja.
  - Dok program nema nijednu operaciju, savjet pri dnu preglednika glasi "Setup first: machine, stock and work zero, then the operations in program order." (Najprije stezanje: stroj, pripremak i nultočka obratka, zatim operacije redoslijedom u programu.)
  - Isto stanje, broj upozorenja i broj odbijanja postprocesora prikazuju se u traci Properties, u pilulama, u retku preglednika i u statusnom retku. Operacija koju postprocesor odbija nikada ne prikazuje "OK" ni "up to date" (ažurno).
- **Okno svojstava** prikazuje stranicu onoga što ste odabrali. Za alat prikazuje postavke tog alata; pregledavanje biblioteke alata odvija se u zasebnom prozoru **Tool library** (vidi [Alati](@/guide/set-up/tools.md)).
- **Prikazno područje** prikazuje model, pripremak, putanje alata i simulaciju. To je prostor koji kartice preglednika i svojstava ostavljaju slobodnim, a iscrtava se i ispod njih. Nema traku s karticama.
- **Poruke** se prikazuju kao male obavijesti u donjem desnom kutu prikaznog područja. Obična poruka nestaje nakon nekoliko sekundi; odbijanje ili upozorenje ostaje dok ga ne zatvorite. Odbijeno postprocesiranje i neuspjeli uvoz ostaju i u kartici **Issues**.
- **Statusna traka** pri dnu prikazuje desno tri značke: **jedinice**, **nultočku obratka** koju koristi postprocesor stezanja (na primjer G54 ili `preset 1` na postprocesoru za Heidenhain) i **postprocesor**. Postavite pokazivač iznad značke da biste pročitali što je to. Traka ne prikazuje broj operacija. **Regenerate all stale** izvodi se u pozadini uz karticu napretka i **Cancel**, a prozor ostaje upotrebljiv.

### Kartice, sklapanje i pilule

Preglednik, okno svojstava i ostala okna kartice su zaobljenih kutova, s malim razmakom među njima i mekom sjenom. Radni prostor radi na sustavu panela programa SolidCraft: karticu možete otvoriti, zatvoriti, sklopiti, promijeniti joj veličinu, složiti je s drugima i odvojiti da slobodno lebdi, a raspored možete spremiti kao postavu panela (**View > Panels**). Postave panela koje je spremila starija verzija pretvaraju se pri učitavanju. Postava koja se ne može pretvoriti odbija se uz poruku koja navodi njezino ime, a ostaje zadani raspored; učitavanje nikada ne prepisuje spremljenu datoteku, pa je starija verzija i dalje može pročitati.

Sklopite bočnu karticu i ona ostaje na svom mjestu kao traka zaglavlja: hvatište, naslov s tekstualno ispisanim stanjem i strelica za rasklapanje, na vrhu svog stupca i u širini otvorene kartice. Ostatak stupca pripada prikazu. Jednim klikom na strelicu kartica se ponovno otvara na istom mjestu i u istoj veličini. Klik ili povlačenje po sklopljenoj traci ne odabire i ne zakreće ništa u prikazu. Sklopljenost je stanje prikaza: to nije naredba i ne dodaje ništa u Undo.

### U prikaznom području

- **Pilula Display** dolje na sredini alatna je traka prikaznog područja. Sadrži **Display** i, prema zadanim postavkama, kontrole pogleda: pogled sprijeda, odozgo, zdesna i izometrijski pogled, orbitiranje, pomicanje, zumiranje i uklapanje svega u prikaz. Putanje alata i prekidač žičanog prikaza nisu na zadanoj traci. Putanje alata prikažite pomoću **Paths** u grupi Inspect na vrpci, a žičani izgled odaberite u izborniku Display, pod **Display mode**. Oba gumba možete vratiti na traku. Kliknite desnom tipkom miša alatnu traku ili otvorite **Settings > Viewport toolbar** da biste dodali gumb (drugi pogledi, projekcija, putanje alata, žičani prikaz, Generate, Simulate, Post), uklonili neki, pomaknuli ga ulijevo ili udesno ili vratili zadane gumbe. Na traku stane do 12 gumba. Odabir se pamti za vas, a ne u projektu. Ostali alati (Move, Rotate, odabir kroz, Orbit, Pan, Zoom, osi globalnog sustava, projekcija) nalaze se u izborniku Display, u grupi **Tools** na njegovu vrhu. U uskom prikazu pilula se smanjuje na sam gumb Display, a njegov izbornik navodi gumbe alatne trake kao retke. Ostaje vidljiva sve dok prikaz ima najmanje 128 točaka širine i 260 točaka visine; ispod toga prikaz ne pokazuje ni pilulu ni kompas pogleda.
- **Measure features** (redak grupe **Look at** u izborniku Display, tipka **I** ili **Measure** u Search commands) otvara panel **Measure**. Redak je označen dok je alat uključen; odaberite ga ili ponovno pritisnite **I** da biste zatvorili alat. Kliknite plohu, brid ili točku na dijelu, napravi ili pripremku: jedan odabir očitava njegovu značajku (visinu, površinu i normalu plohe, promjer i dubinu provrta, duljinu brida, X Y Z točke), a drugi odabir dodaje dX, dY, dZ, pravocrtnu udaljenost i, za dvije paralelne ravne plohe, razmak među njima. Očitanja su u WCS-u aktivnog stezanja (zadano) ili u sustavu World i navode koliko je točna mreža modela. Mjerenje ništa ne mijenja i ne dodaje korak za poništavanje. Preko MCP-a `measure` daje ista očitanja.
- **Redak sa savjetima** ispod pilule imenuje aktivni način unosa. U mirovanju navodi radnje mišem. Gesta na dodirnom zaslonu prikazuje dodir, orbitiranje jednim prstom, pomicanje s dva prsta i zumiranje štipanjem. Gesta na preciznoj dodirnoj podlozi prikazuje pomicanje i zumiranje štipanjem. Redak također imenuje način rada kamere dok traje povlačenje.
- **Legenda visina** gore lijevo navodi visine otvorene operacije, svaku s njezinom bojom i vrijednošću. Visina po osi Z prikazuje se u prikazu kao ravna ravnina. Na rotacijskoj operaciji visina koja je polumjer prikazuje se kao prozirni valjak oko osi rotacije, a njezina vrijednost počinje s "R".
- **Legenda Move types** gore lijevo navodi vrste gibanja na putanjama alata koje prikaz pokazuje (Feed – posmak, Plunge – poniranje, Rapid – brzi hod), svaku s bojom njezine putanje alata. Prikazuje se kada su putanje alata prikazane te na kartici Simulate. Ustupa mjesto legendi visina dok je otvorena grupa Heights neke operacije, pa te dvije kartice nikada ne stoje zajedno.
- **Strelice smjera** na putanji alata male su ispunjene strelice u drugoj boji (plavozelene na tamnom prikaznom području). Veličina im ostaje približno ista na svakoj razini zumiranja, a duga putanja alata ima jednu strelicu za dugi niz posmičnog gibanja.
- **Kompas pogleda** gore desno u prikazu ima šest vrhova osi. Kliknite vrh da biste gledali duž te osi; kliknite ga ponovno da biste gledali sa suprotne strane. **Home** uklapa cijelu scenu u prikaz, a povlačenje po kompasu zakreće pogled. Izometrijski pogled je gumb **Iso** na alatnoj traci. Natpis ispod kompasa imenuje aktivnu nultočku obratka i pogled.
- **Zadani pogled** gleda sa strane operatera, sprijeda i odozgo (+X, -Y, +Z).
- Stranica **WCS page** u tekstu koji se pojavi iznad zasivljenog gumba za četvrtinu okreta navodi zašto je zasivljen. Redovi Flip X, Flip Y i Flip Z izgledaju kao gumbi.

### Izgled i kontrast

Sučelje koristi paletu programa SolidCraft, pisma IBM Plex i njegovo pravilo kontrasta: na ugrađenim temama osnovni tekst ima kontrast najmanje 4.5:1, a sekundarne oznake najmanje 3:1. Otvorena kartica operacija i omogućeni primarni gumbi koriste tamniju naglasnu boju ispune kako bi njihove oznake zadovoljile to pravilo. Pilula **Donate** obična je kontrola na aplikacijskoj traci, u nijansi same trake, tako da **Generate** ostaje jedina primarna radnja. Upozorenja, pogreške i uspjeh zadržavaju vlastite boje. Prozori, dijaloški okviri i izbornici imaju tanak obrub, zaobljenije kutove i sjenu, a kontrole obrazaca (potvrdni okviri, gumbi, padajući popisi, brojčana polja) preuzete su iz kompleta; brojčano polje koje napustite bez tipkanja zadržava svoju točnu vrijednost.

Postavite pokazivač iznad bilo kojeg gumba na vrpci da biste pročitali što radi. Zasivljena operacija navodi razlog u tekstu koji se pojavi kada pokazivač postavite iznad nje, na primjer "No tool yet - add one (Setup > Tools)" (još nema alata – dodajte ga) ili "No stock yet - set up stock first (Setup > Stock)" (još nema pripremka – najprije ga postavite).

Svaki tipkovnički prečac i gesta mišem, za Windows, Linux i macOS, nalazi se na stranici [Tipkovnica i miš](@/guide/getting-started/keyboard-and-mouse.md).

### Početna stranica

Kad pokrenete CamCraft bez navedene datoteke, ponovno otvara projekt koji je bio otvoren pri posljednjem urednom zatvaranju programa ako je uključena opcija **Reopen the last project at start** (Settings > Appearance). U suprotnom umjesto okana prikazuje početnu stranicu. Na stranici su navedeni vaši nedavni projekti, od najnovijeg. Kliknite projekt da biste ga otvorili. Projektna datoteka koje više nema zasivljena je i označena s **(missing)**; zadržite pokazivač iznad nje da vidite gdje se nalazila. Na stranici su i **Open project…**, **New project** i **Back to the project**.

Gumb **Home** na traci aplikacije u svakom trenutku ponovno prikazuje tu stranicu. Pritisnite ga ponovno ili odaberite **Back to the project** za povratak na svoj dokument. Stranica se sama zatvara kad se dokument promijeni, na primjer kad se otvori projekt. Pri otvaranju projekta s te stranice najprije se pojavljuje upit ako imate nespremljene promjene, kao i pri svakom otvaranju projekta. Vrpca prikazuje broj verzije kad ima mjesta.

### Otvaranje primjera projekta

Izdani paket sadrži primjere projekata u mapi `examples` pokraj programa. Odaberite {{ <icon name="file-import" /> }} **Open** u grupi File na kartici **Setup**, zatim **Open example** i izaberite projekt. Popis prikazuje projektne datoteke (`.cc` i `.camproj`) iz te mape, redoslijedom po nazivu. Ako ih u mapi nema, stavka glasi **No example projects**. Stavke nema kad mapa nedostaje te u verziji za web-preglednik. Pri otvaranju primjera najprije se pojavljuje upit ako imate nespremljene promjene, kao i pri svakom otvaranju projekta.

### Otvaranje datoteke iz naredbenog retka

Izvršna datoteka za stolno računalo prihvaća jednu datoteku u naredbenom retku:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Datoteka modela se uvozi, a projektna datoteka se otvara. Uz putanju se mogu navesti i opcije. Nečitljiva datoteka, nepoznata ekstenzija ili više putanja datoteka daju statusnu poruku `open refused` i ostavljaju prazan projekt. Za podržane ekstenzije i razliku u odnosu na alat bez grafičkog sučelja pogledajte [Naredbeni redak](@/guide/automate/cli.md#open-a-file-in-the-window). Otvaranje bez grafičkog sučelja projekta čija se povezana datoteka modela promijenila od posljednjeg spremanja i dalje otvara projekt: promijenjena datoteka ponovno se uvozi i otvaranje se ne računa kao neuspjelo.

### Što vidite nakon otvaranja dokumenta

Otvaranje dokumenta usmjerava kameru tako da uokviri otvoreni izradak i pripremak, pa se pri kruženju pogled okreće oko izratka, a ne oko ciljne točke starog prikaza. Pritisnite F da biste u svakom trenutku ponovno uokvirili prikaz. Na tokarilici prikazni prozor postavlja os vretena slijeva nadesno, s poprečnim suportom prema gore (tokarsko-glodački centar, to jest tokarilica s pogonjenim alatima, zadržava prikaz za glodanje). To mijenja samo prikaz, a ne nultočku obratka ni postprocesirani program.

### Obavijesti o ažuriranju

Aplikacija za stolno računalo pri pokretanju provjerava GitHub Releases, najviše jednom u 24 hours. Kad pronađe noviju verziju, na vrpci se pojavljuje **Update available: vX.Y.Z**. Odaberite to da biste u web-pregledniku otvorili napomene o izdanju. Da biste isključili provjere pri pokretanju, poništite **Check for updates** u **Settings**.

### O programu

**Settings** ima odjeljak **O programu**: što je CamCraft, poveznice na održavatelja i repozitorij, **Version**, **Build time** i **Source commit** tog builda, poveznice na obavijesti trećih strana i licencu za CamCraft te popis **Contributors** s javnim korisničkim imenima na GitHubu. Popis je pohranjen u buildu i prikazuje se i bez mreže; build koji ga nema to i navodi. Botovi, održavatelj i korisnička imena s popisa za izuzimanje nisu navedeni. CamCraft je neovisan o tvrtki Autodesk, koja je vlasnik zaštitnog znaka HSMWorks.

### Teme i čitači zaslona

Vrpca, nazivi njezinih grupa, kartice operacija i stablo preglednika preuzimaju veličine i boje iz teme, pa se tekst i simboli jasno čitaju i u temi Horizon Day i u temi Teal Night. Reci preglednika, njihovi prekidači s ikonom oka i reci kontekstnog izbornika imaju oznake pristupačnosti, pa ih čitač zaslona ili automatizirani test može imenovati.

Popis tema na stranici **Appearance** u **Settings** najprije sadrži **Dark** i **Light**, a zatim ugrađene teme u izgledu SolidCrafta, kao što su Nord, Gruvbox, Tokyo Night i SolidCraft 95. Kratki popisi tema (**View > Theme** i gumb teme na vrpci) završavaju stavkom **More themes…**, koja otvara tu stranicu. Tema mijenja prozore, izbornike i panele; 3D prikaz zadržava pozadinu teme Dark ili Light, pa se putanje alata, pomaci i upozorenja jednako čitaju u svakoj temi. **Browse…** učitava datoteku teme u vlastitom formatu CamCrafta ili u formatu tema SolidCrafta. Tema koju aktivni način prilagodbe vidu boja ne može pročitati odbija se već pri odabiru, uz poruku koja je imenuje ("theme not selected: ..."), i ništa se ne mijenja.

### Širina linije i zaglađivanje rubova

Otvorite **Settings** na traci aplikacije, a zatim odaberite **Graphics** da biste postavili kako prikazni prozor iscrtava:

- **Line width** (1, 1.5, 2 ili 3 pt; zadano je 1.5) određuje širinu linija za putanje alata, ravnine visina, konture i osi. Te linije uvijek imaju glatke rubove.
- **Anti-aliasing** (Off, 2x ili 4x; zadano je 4x) zaglađuje rubove modela i pripremka. 4x troši najviše grafičke memorije; smanjite tu vrijednost na sporom integriranom grafičkom čipu. Vrijednost koju grafički uređaj ne nudi prikazuje se, ali se ne može odabrati.

Oba se odabira čuvaju za sljedeće pokretanje.

Prozor **Settings** ima popis stranica s lijeve strane i polje za pretraživanje koje pronalazi postavku na svim stranicama. Odabir se odmah prikazuje, ali se zapisuje tek kad kliknete **Apply** ili **OK**. **Cancel** ili Esc poništava sve promjene. **Restore page defaults** vraća otvorenu stranicu na zadane vrijednosti. Postavke nisu u povijesti poništavanja.

## Ploča Issues

**Issues card** je prozor s informacijama i pogreškama ispod prikaza. To je ploča u spremniku panela kao i ostale, pa je možete usidriti, sklopiti i odvojiti kao plutajuću. U novom rasporedu na početku je zatvorena, a zatvorena ploča prikazuje se kao pilula. U njezinu su retku kartica tri kartice: **Issues**, s brojem otvorenih problema; **Jobs**, s brojem generiranja koja su u tijeku i koja čekaju; te **Checks**. Ploča se otvara na kartici Issues.

### Issues

Kartica Issues ima po jedan redak za svaki otvoreni problem. Svaki je redak ploča s izvješćem: naslov joj je uzrok u jednoj rečenici, podnaslov riječ za razinu problema (failed, stale, review ili note), a ima jedan gumb za popravak. Proširite redak da vidite pojedinosti; **Copy details** kopira cijeli uzrok, a uzrok se nalazi i u tekstu koji se pojavljuje kad pokazivač zadržite iznad retka. Gumb **Report** na ploči otvara prozor za prijavu problema. Njezin gumb **Delete** ne briše ništa: problem nestaje kad se ukloni njegov uzrok, i statusni redak to i kaže. Reci s neuspjehom dolaze prvi, a broj na kartici broji sve retke.

| Uzrok | Gumb | Što radi |
|---|---|---|
| Alat nije prikladan za operaciju | **Choose tool** | Otvara stranicu operacije na njezinu retku Tool |
| Postprocesor odbija operaciju | **Show warnings** | Otvara stranicu operacije |
| Posljednje generiranje operacije nije uspjelo (spremljeno stanje Failed, pogledajte [Čitanje poruke o odbijanju](@/guide/reference/refusals.md)) | **Regenerate** | Ponovno generira operaciju, kao i njezin gumb Generate |
| Otvoren je prozor **Post refused** | **Show refusal** | Dovodi taj prozor u prvi plan |
| Putanja alata je zastarjela | **Regenerate** | Ponovno generira operaciju, kao i njezin gumb Generate |
| Operacija ima upozorenja koja treba pročitati | **Show warnings** | Otvara stranicu operacije |
| Operacija ima samo napomene o ulazu alata | **Show warnings** | Otvara stranicu operacije |
| Stezanje nema stroj | **Choose machine** | Otvara stranicu Machine tog stezanja |

Operacija koja nikad nije generirana nema redak; preglednik je prikazuje kao **never**. Reci čitaju isto stanje operacije kao preglednik, pojas Properties i statusni redak, pa se to četvero nikad ne razilazi. Ploča je jedino mjesto koje navodi razlog neuspjeha: neuspjelo generiranje otvara ploču na svojem retku, a pojas i redak preglednika upućuju na nju. Redak o odbijanju ostaje i nakon što uredite dokument te dodaje "The document has changed since." (Dokument je u međuvremenu promijenjen.) Redak nestaje kad postprocesiranje uspije, kad zatvorite prozor **Post refused** ili kad otvorite ili započnete drugi dokument.

### Jobs

Kartica Jobs ima jedan redak za generiranje koje je u tijeku: operaciju, vrijeme koliko traje, dokle je stiglo (postotak ili korak kad generator ne daje ukupan broj), traku napretka i **Cancel**. Svaki posao koji čeka također ima redak s **Cancel**. Cancel u retku zaustavlja samo taj posao, a red čekanja se nastavlja; **Cancel generation** u sloju preko prikaza i dalje zaustavlja posao koji je u tijeku i odbacuje red čekanja. Ispod njih kartica navodi neuspjele i odbijene operacije (uz svaku piše "see Issues"), neuspjeh koji nije zabilježen ni u jednom stanju operacije, s cijelim uzrokom, te nedavne završetke generiranjem i otkazivanjem. Natpis kartice zasebno broji neuspjele i odbijene, na primjer "Jobs 0 · 1 failed". Postprocesiranje koje je u tijeku zauzima prvi redak.

### Checks

Kartica Checks ima tri retka: **Collision**, **Machine travel** i **Fixture**. Svaki pokazuje da je provjera prošla, da nije prošla ili da nije izvršena. Provjera prolazi samo ako svaka operacija ima ažurnu putanju alata i ništa nije pronađeno; inače nije izvršena i navodi za koliko operacija. Ako nema stroja, provjere hoda i naprave nisu izvršene. Redak Fixture broji svoja tijela. Ako ne pronađe sudar i preskoči neko tijelo, prikazuje **partly checked** i "Not checked: ghost (no geometry to read)." Provjera koja nije prošla vidi se u natpisu kartice ("Checks · 1 failed"). Uvjet za postprocesiranje i dalje vrijedi.

### Oznaka Issues

Sklopite ili zatvorite karticu i ona postaje **Issues pill** dolje lijevo u prikazu. Na oznaci piše "Issues", a zatim slijede simbol i brojevi kao tekst, na primjer "1 failed · 1 note". Otvoren prozor **Post refused** broji se zasebno kao "refused", pa je broj uz "failed" jednak broju neuspjelih i odbijenih operacija u oznaci preglednika. Jedan klik na oznaku ponovno otvara karticu. Gumb za zatvaranje na oznaci ne briše je ("Issues cannot be cleared"): problemi nestaju kada se uklone njihovi uzroci.

<a id="a-first-toolpath"></a>

## Prva putanja alata

1. **Uvezite model.** Kliknite {{ <icon name="folder-open" /> }} **Model** i odaberite STL, OBJ ili STEP datoteku. Ako uvezena mreža ima rupe, na stranici modela nalazi se **Repair mesh**, koji spaja vrhove, popunjava rupe i javlja što je promijenio. Zatvorene STL i OBJ ljuske s orijentacijom prema unutra pri uvozu se okreću prema van, pa njihove provjere tijela koriste vanjsku stranu dijela. Zatvorena STEP ljuska čija mreža nastaje s nedostajućim stijenkama može se učitati kao **Incomplete** za pregled i pripremu stezanja. Njezina stranica navodi rupu; postprocesor odbija svaku operaciju na njoj. Ponovno izvezite ispravan model ili uvezite STL; povećanje ograničenja broja faceta ne popravlja nedostajuće stijenke.
2. **Zadajte pripremak.** Kliknite {{ <icon name="tree-stock" /> }} **Stock**. Pripremak je kvadar, valjak ili kopija modela.
3. **Postavite nultočku obratka.** Kliknite {{ <icon name="tree-wcs" /> }} **Origin** da biste zadali koordinatni sustav obratka (WCS) u kojem je program napisan.
4. **Dodajte alat.** Kliknite {{ <icon name="tools" /> }} **Tools**, zatim **New tool…**. Unesite vrstu i veličinu reznog alata, a zatim odaberite **Add tool**. Za držače alata, brojeve alata te uvoz i izvoz biblioteka `.camtools` pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md).
5. **Dodajte operaciju.** Odaberite jednu iz grupe operacija, na primjer {{ <icon name="op-face" /> }} **Face** na kartici **2D**. Njezina se stranica otvara s karticama: Geometry, Heights, Passes, Lead in / Lead out (prilaz i izlazak alata), Feeds (i Machine za nekoliko vrsta). Svaka vrsta prikazuje samo kartice za koje ima postavke.
6. **Generirajte.** Kliknite {{ <icon name="act-generate" /> }} **Generate** na dnu stranice. **Apply** potvrđuje izmijenjene postavke bez generiranja; **Clear toolpath** uklanja putanju alata, ali zadržava operaciju.
7. **Provjerite.** Upotrijebite {{ <icon name="act-simulate" /> }} **Simulate** za izvođenje programa na pripremku, a {{ <icon name="tree-stock" /> }} **Deviate** za usporedbu obrađenog pripremka s modelom.
8. {{ <icon name="device-floppy" /> }} **Save**: spremite projekt (`.cc`) i {{ <icon name="act-post" /> }} [postprocesirajte](@/guide/check-and-post/posting.md) ga.

Više zadataka: [Uobičajeni tijekovi rada](@/guide/getting-started/workflows.md).

Cjeloviti prvi izradci, svaki na jednom stroju: [Vaš prvi dio na CNC routeru](@/guide/getting-started/first-router-part.md) (posao na routeru s pločastim materijalom) i [Vaš prvi 4-osni dio](@/guide/getting-started/first-4axis-part.md) (indeksirana 3+1 obrada na stroju Tormach 770MX s microARC 4). Na istom stroju [Vaš prvi kontinuirani 4-osni program](@/guide/getting-started/first-continuous-4axis-part.md) postprocesira i bez rezanja, u zraku, izvodi program koji zakreće os A tijekom posmičnih gibanja.

## Poništi

Svaka promjena dokumenta je naredba, pa Ctrl+Z i Ctrl+Y (Cmd+Z i Cmd+Y na macOS-u) korak po korak prolaze kroz uvoze, pripremak, alate, postavke operacija i stezanja. Promjene teme, pomicanje pogleda, prelazak pokazivačem i položaj reprodukcije simulacije ne ulaze u povijest.

Prije uvoza modela pročitajte [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md): STL ili OBJ datoteka nema mjernu jedinicu, a pogrešku od 25.4 puta lako je previdjeti.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
