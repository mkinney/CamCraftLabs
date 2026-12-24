+++
title = "Prvo pokretanje"
description = "Prozor, vrpca i prva putanja alata."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

## Najprije isprobajte u pregledniku

Kada izdanje ove web stranice ima verziju za preglednik, [CamCraft u pregledniku](@/app.md) otvara je bez ikakve instalacije (potreban je preglednik s WebGL2: aktuelni Chrome, Firefox, Edge ili Safari), pa možete razgledati prozor opisan u nastavku; ako je nema, ta stranica to navodi, a naslovna stranica kaže o kojem je slučaju riječ. Verzija za preglednik otvara model ili projekat pomoću birača datoteka u pregledniku. Save i Save As preuzimaju projekat. Post preuzima program kada je Output postavljen na jedan objedinjeni program; jedna datoteka za svaku operaciju se odbija. Plan stezanja, popis alata, STL obrađenog pripremka i izvoz biblioteke alata također se preuzimaju kao datoteke. Komande za datoteke kojima treba mapa ili birač koji preglednik još nema (nedavne datoteke, datoteke tema, datoteke steznih naprava i biblioteka steznih naprava te nekoliko izvoza, kao što su Agie datoteka za kontrolu, DXF profila i datoteke držača alata) zasivljene su ili se odbijaju, a razlog se navodi u statusnoj traci. Za stvarni rad instalirajte [verziju za desktop](@/guide/getting-started/install.md).

## Prozor

Prečice na ovoj stranici napisane su s tipkom Ctrl. Na macOS-u umjesto nje pritisnite Cmd (Cmd+N, Cmd+O i tako dalje): CamCraft ih tamo veže za komandnu tipku.

- **Traka aplikacije** je tamna traka na samom vrhu. S lijeve strane nalaze se naziv CamCraft i meniji **File**, **Edit**, **View**, **Operations**, **Window** i **Help**; zatim brze radnje **Save**, **Undo** i **Redo**, dugme **Home** (početna stranica, opisana niže) i kartica otvorenog dokumenta s dugmetom za zatvaranje. S desne strane su **Donate**, **Feedback**, **Help** i **Settings**. Svaki meni gradi se iz iste tabele komandi kao i vrpca, pa se komanda nalazi samo u jednom meniju, a red koji otvara dijalog završava s "…". Meni **Operations** navodi Setups, Stock i Origin, po jedan podmeni za svaku sekciju operacija, Generate te Simulate, Paths i Deviate. Meni **View** ima podmeni **Panels** (prikaz ili sakrivanje okana preglednika, svojstava, mašina i AI Chat, rasporedi okana, vraćanje rasporeda) i podmeni **Theme** (teme, **Browse…** i režimi za raspoznavanje boja). Kada je prozor preuzak, meniji koji ne stanu premještaju se iza menija **More**.
- **Vrpca** je ploča ispod trake aplikacije. Njene kartice prate redoslijed rada: **Setup**, po jedna kartica za svaku sekciju operacija koju mašina može izvršiti, **Simulate** i **Post**. Mašina za glodanje ima Setup, 2D, 3D, Drill, Multi-axis, Simulate i Post; strug ima Setup, Drill, Turn, Simulate i Post. Otvaranjem operacije odabire se kartica njene sekcije. Svaka grupa ima naziv ispod svoje dugmadi (na kartici Setup: File, Setup, Edit i View; na kartici sekcije: Create, Toolpath, Inspect i Output; na Simulate: Playback, Stock i View; na Post: Output i File). Kliknite na naziv grupe da otvorite meni sa svim komandama grupe. U prozoru visokom najmanje 800 tačaka dugmad ima natpise; u nižem prozoru red prikazuje samo ikone, a oblačić s opisom svakog dugmeta navodi njegovu komandu. U uskom prozoru dugmad postaje uža, zatim se grupa sklapa u jedno dugme, a potom u meni **»** na kraju reda; nijedna komanda ne ispada. Tipke Left i Right služe za kretanje između kartica.
  - **Setup:** grupa File sadrži {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (uvoz modela, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (projekat, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) i **Save As** (Ctrl+Shift+S). Grupa Setup sadrži {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (nulta tačka radnog predmeta) i {{ <icon name="tools" /> }} **Tools**. Grupa Edit sadrži **Undo** (Ctrl+Z) i **Redo** (Ctrl+Y). Grupa View sadrži **Panels** i **Theme**. **Panels** prikazuje ili sakriva Browser, Properties, Machines i AI Chat. **Panel setups...** čuva rasporede okana; **Reset layout** vraća zadani raspored.
  - **Režim mašine** (Milling, Turning, Mill-turning) je jedno dugme na lijevoj strani reda s karticama. Kliknite na njega, zatim na red, da promijenite radni prostor.
  - **Kartice operacija** zavise od režima mašine. Režim za glodanje ima **2D**, **3D**, **Drill** i **Multi-axis**; strug ima **Turn**. Grupa Create navodi operacije. Kliknite desnim tasterom na operaciju da je prikačite (najviše četiri). Grupa Toolpath sadrži {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) i **Delete**. Inspect sadrži {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) i {{ <icon name="act-frame-all" /> }} **Frame** (F). Output sadrži **Post** (Ctrl+P).
  - Kartica sekcije prikazuje svoje operacije u jednom redu. Ako je kartica preuska, posljednje se sklapaju iza stavke **More** koja navodi sve operacije. Zasivljena operacija navodi razlog u svom oblačiću s opisom.
  - **Simulate:** reprodukujte putanju alata pomoću **Simulate**, uporedite obrađeni pripremak pomoću **Deviate**, prikažite **Paths** ili uokvirite scenu pomoću **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** zapisuje program; **Save** i **Save As** čuvaju projekat.
  - **Search commands** je polje na desnom kraju reda s karticama. Pritisnite **S** (kada nijedno tekstualno polje nema fokus tastature) ili kliknite na to polje, upišite dio naziva, kartice, grupe ili putanje u meniju i pritisnite Enter ili kliknite na red da pokrenete komandu, na kojoj god kartici da se nalazi. Komanda koja se trenutno ne može pokrenuti navedena je zasivljeno.
  - **Fold** sklapa vrpcu na red s karticama, tako da prikaz dobija prostor reda s komandama; **Open** je vraća. CamCraft pamti izbor za sljedeće pokretanje.
- **Preglednik** navodi sadržaj dokumenta: {{ <icon name="tree-part" /> }} modele, {{ <icon name="tree-setup" /> }} stezanja (setups) s njihovim {{ <icon name="tree-stock" /> }} pripremkom, {{ <icon name="tree-machine" /> }} mašinom, {{ <icon name="act-post" /> }} postprocesorom, {{ <icon name="tree-fixture" /> }} steznim napravama i {{ <icon name="tools" /> }} alatima, te {{ <icon name="tree-op-group" /> }} operacije.
  - Svaki red operacije ima riječ stanja: **current**, **never** (još nije generisana), **stale**, **review**, **refused** (postprocesor je odbija) ili **blocked**. Red bez isticanja ili red s upozorenjem prikazuje svoju riječ na kraju reda; red sa stanjem stale ili review, kao i red s upozorenjima, nosi i oznaku upozorenja. Red sa stanjem refused ili blocked, ili red čije generisanje nije uspjelo, umjesto te riječi nosi oznaku greške i dugme "Show ... in Issues" (s nazivom operacije). Dugme otvara ploču Issues na redu te operacije, gdje je naveden razlog. Tekst koji se pojavi pri prelasku mišem počinje riječju stanja i vrstom operacije te sadrži upozorenja tog reda.
  - Redovi se sklapaju pomoću svojih strelica, a oko na redu skriva ga ili prikazuje. Radio-dugme na redu stezanja čini to stezanje aktivnim. Povucite operaciju da promijenite redoslijed u programu: ispuštanje na gornjih 30 posto reda stavlja je ispred tog reda, a ispuštanje na ostatak reda stavlja je iza njega.
  - Tastatura radi u stablu: tipke sa strelicama kreću se po redovima, lijeva i desna strelica sklapaju i rasklapaju, Enter otvara red kao i klik, a F2 preimenuje grupu modela.
  - Alatima dokumenta upravlja prozor **Tool library** - ćelija Tools na vrpci ili meni View ovog preglednika: on navodi svaki alat te otvara, uređuje i briše pojedini alat. Ispod stezanja, **Tools in this setup** navodi alate koje koriste operacije tog stezanja, s njihovim brojevima alata.
  - Red Machine prikazuje **not set** s oznakom upozorenja kada stezanje nema mašinu; klik otvara stranicu mašine.
  - Dok program nema nijednu operaciju, savjet u dnu preglednika glasi "Setup first: machine, stock and work zero, then the operations in program order." (Najprije postavite stezanje: mašinu, pripremak i nultu tačku radnog predmeta, a zatim operacije po redoslijedu u programu.)
  - Isto stanje, broj upozorenja i broj odbijanja postprocesora prikazuju se u traci Properties, pilulama, redu preglednika i statusnoj liniji. Operacija koju postprocesor odbije nikada ne prikazuje "OK" niti "up to date".
- **Okno svojstava** prikazuje stranicu onoga što ste odabrali. Za alat prikazuje postavke tog alata; pregledanje biblioteke alata obavlja se u zasebnom prozoru **Tool library** (pogledajte [Alati](@/guide/set-up/tools.md)).
- **Prikazni prozor** prikazuje model, pripremak, putanje alata i simulaciju. To je prostor koji kartice preglednika i svojstava ostavljaju slobodnim, a iscrtava se ispod njih. Nema traku s tabovima.
- **Poruke** se prikazuju kao mala obavještenja u donjem desnom uglu prikaznog prozora. Obična poruka nestaje nakon nekoliko sekundi; odbijanje ili upozorenje ostaje dok ga ne zatvorite. Odbijeno postprocesiranje i neuspjeli uvoz ostaju i u kartici **Issues**.
- **Statusna traka** pri dnu prikazuje s desne strane tri male oznake: **jedinice**, **nultu tačku radnog predmeta** koju koristi postprocesor stezanja (na primjer G54, ili `preset 1` na Heidenhain postprocesoru) i **postprocesor**. Zadržite pokazivač iznad oznake da pročitate šta je to. Traka ne prikazuje broj operacija. **Regenerate all stale** izvršava se u pozadini uz karticu napretka i **Cancel**, a prozor ostaje upotrebljiv.

### Kartice, sklapanje i pilule

Preglednik, okno svojstava i druga okna su kartice sa zaobljenim uglovima, malim razmakom između njih i blagom sjenom. Radni prostor zasniva se na SolidCraftovom sistemu za smještaj panela (panel host): karticu možete otvoriti, zatvoriti, sklopiti, promijeniti joj veličinu, složiti je s drugima i učiniti plutajućom, te sačuvati raspored kao postavku panela (**View > Panels**). Postavke panela koje je sačuvala starija verzija programa pretvaraju se pri učitavanju. Postavka koja se ne može pretvoriti odbija se uz navođenje njenog naziva i ostaje zadani raspored; učitavanje nikada ne prepisuje sačuvanu datoteku, pa je starija verzija i dalje može pročitati.

Sklopite bočnu karticu i ona ostaje na svom mjestu kao traka zaglavlja: hvataljka, naslov s njenim stanjem u obliku teksta i strelica za rasklapanje, na vrhu njene kolone i u širini otvorene kartice. Ostatak kolone pripada pogledu. Jedan klik na strelicu ponovo otvara karticu na istom mjestu i u istoj veličini. Klik ili povlačenje na sklopljenoj traci ne bira i ne orbitira u pogledu. Sklapanje je stanje prikaza: ono nije naredba i ne dodaje ništa u Undo.

### U prikaznom prozoru

- **Pilula Display** u donjem dijelu po sredini je alatna traka prikaznog prozora. Sadrži **Display** i, prema zadanim postavkama, kontrole pogleda: prednji, gornji, desni i izometrijski pogled, orbitiranje, pomicanje pogleda, zumiranje i uklapanje svega u pogled. Putanje alata i prekidač za žičani prikaz nisu na zadanoj traci. Putanje alata prikažite pomoću **Paths** u grupi Inspect na vrpci, a žičani izgled odaberite u meniju Display, pod **Display mode**. Oba dugmeta možete vratiti na traku. Kliknite desnom tipkom na alatnu traku ili otvorite **Settings > Viewport toolbar** da dodate dugme (drugi pogledi, projekcija, putanje alata, žičani prikaz, Generate, Simulate, Post), uklonite neko, pomjerite ga lijevo ili desno ili vratite zadane dugmiće. Na traku stane do 12 dugmića. Izbor se čuva za vas, a ne u projektu. Ostali alati (Move, Rotate, biranje kroz objekte, Orbit, Pan, Zoom, globalne ose, projekcija) nalaze se u meniju Display, u grupi **Tools** na njegovom vrhu. U uskom pogledu pilula se smanjuje samo na dugme Display, a njen meni navodi dugmiće alatne trake kao redove. Ostaje vidljiva sve do pogleda širokog 128 tačaka i visokog 260 tačaka; ispod toga pogled ne prikazuje ni pilulu ni kompas pogleda.
- **Measure features** (red grupe **Look at** u meniju Display, tipka **I** ili **Measure** u Search commands) otvara panel **Measure**. Red je označen dok je alat uključen; odaberite ga ili ponovo pritisnite **I** da zatvorite alat. Kliknite površinu, ivicu ili tačku dijela, stezne naprave ili pripremka: jedan odabir očitava njegovu geometrijsku karakteristiku (visinu, površinu i normalu plohe, prečnik i dubinu provrta, dužinu ivice, X Y Z tačke), a drugi odabir dodaje dX, dY, dZ, pravolinijsko rastojanje i, za dvije paralelne ravne površine, razmak između njih. Očitanja su u koordinatnom sistemu obratka (WCS) aktivnog stezanja (zadano) ili u World, i navode koliko je tačna mreža modela. Mjerenje ništa ne mijenja i ne dodaje korak za poništavanje. Preko MCP-a, `measure` daje ista očitanja.
- **Linija sa savjetima** ispod pilule navodi aktivni način unosa. U mirovanju navodi radnje mišem. Gesta na ekranu osjetljivom na dodir prikazuje dodir, orbitiranje jednim prstom, pomicanje pogleda s dva prsta i zumiranje štipanjem. Gesta na preciznoj dodirnoj podlozi prikazuje pomicanje pogleda i zumiranje štipanjem. Linija navodi i način rada kamere dok traje povlačenje.
- **Legenda visina** u gornjem lijevom uglu navodi visine otvorene operacije, svaku s njenom bojom i vrijednošću. Visina po Z prikazuje se u pogledu kao ravan. Kod operacije s obrtnom osom, visina koja je radijus prikazuje se kao prozirni cilindar oko ose rotacije, a njena vrijednost počinje s "R".
- **Legenda Move types** u gornjem lijevom uglu navodi vrste kretanja putanja alata koje pogled prikazuje (Feed (posmak), Plunge (uranjanje), Rapid (brzi hod)), svaku s bojom njene putanje. Prikazuje se kada se prikazuju putanje i na tabu Simulate. Ustupa mjesto legendi visina dok je otvorena grupa Heights neke operacije, pa te dvije kartice nikada ne stoje zajedno.
- **Strelice smjera** na putanji su male ispunjene strelice u drugoj boji (tirkizne na tamnom prikaznom prozoru). Njihova veličina ostaje približno ista na svakom nivou zumiranja, a duga putanja ima jednu strelicu za dugu dionicu posmaka.
- **Kompas pogleda** u gornjem desnom uglu pogleda ima šest vrhova osa. Kliknite vrh da gledate duž te ose; kliknite ga ponovo da gledate sa suprotne strane. **Home** uklapa cijelu scenu u pogled, a povlačenje po kompasu orbitira pogled. Izometrijski pogled je dugme **Iso** na alatnoj traci. Natpis ispod kompasa navodi aktivnu nultu tačku radnog predmeta i pogled.
- **Zadani pogled** gleda sa strane rukovaoca, sprijeda i odozgo (+X, -Y, +Z).
- **WCS page** (stranica koordinatnog sistema obratka) u tekstu koji se prikazuje pri zadržavanju pokazivača iznad zasivljenog dugmeta za četvrt okreta navodi zašto je ono zasivljeno. Redovi Flip X, Flip Y i Flip Z izgledaju kao dugmići.

### Izgled i kontrast

Sučelje koristi SolidCraftovu paletu boja, fontove IBM Plex i njegovo pravilo kontrasta: osnovni tekst ima kontrast najmanje 4.5:1, a sekundarne oznake najmanje 3:1 na ugrađenim temama. Otvoreni tab operacije i omogućena primarna dugmad koriste tamniju naglašenu ispunu kako bi njihove oznake zadovoljile to pravilo. Pilula **Donate** je obična kontrola na traci aplikacije, u vlastitoj nijansi trake, tako da **Generate** ostaje jedina primarna radnja. Upozorenja, greške i uspjeh zadržavaju vlastite boje. Prozori, dijalozi i meniji imaju tanak obrub, zaobljenije uglove i sjenu, a kontrole obrazaca (polja za potvrdu, dugmad, padajuće liste, polja za brojeve) dolaze iz kompleta komponenti (kit); polje za broj koje napustite bez tipkanja zadržava svoju tačnu vrijednost.

Zadržite pokazivač iznad bilo kojeg dugmeta na vrpci da pročitate šta radi. Zasivljena operacija navodi razlog u svom opisu alatke, na primjer "No tool yet - add one (Setup > Tools)" (Još nema alata - dodajte ga) ili "No stock yet - set up stock first (Setup > Stock)" (Još nema pripremka - prvo ga postavite).

Sve prečice na tastaturi i geste mišem, za Windows, Linux i macOS, nalaze se na stranici [Tastatura i miš](@/guide/getting-started/keyboard-and-mouse.md).

### Početna stranica

Kada pokrenete CamCraft bez navedene datoteke, ponovo se otvara projekat koji je bio otvoren pri posljednjem urednom izlasku, ako je opcija **Reopen the last project at start** uključena (Settings > Appearance). U suprotnom se umjesto panela prikazuje početna stranica. Na stranici su navedeni vaši nedavni projekti, od najnovijeg. Kliknite na projekat da ga otvorite. Datoteka projekta koje više nema na tom mjestu prikazana je sivo i označena s **(missing)**; zadržite pokazivač iznad nje da vidite gdje se nalazila. Na stranici su i **Open project…**, **New project** i **Back to the project**.

Dugme **Home** na traci aplikacije u svakom trenutku ponovo prikazuje tu stranicu. Pritisnite ga ponovo ili odaberite **Back to the project** da se vratite na svoj dokument. Stranica se sama zatvara kada se dokument promijeni, na primjer kada se otvori projekat. Pri otvaranju projekta sa stranice prvo se pojavljuje pitanje ako imate nesačuvane izmjene, kao i pri svakom otvaranju projekta. Vrpca prikazuje broj verzije kada ima mjesta.

### Otvaranje primjera projekta

Izdani paket isporučuje primjere projekata u folderu `examples` pored programa. Odaberite {{ <icon name="file-import" /> }} **Open** u grupi File na tabu **Setup**, zatim **Open example**, i izaberite projekat. Lista prikazuje datoteke projekata (`.cc` i `.camproj`) iz tog foldera, po redoslijedu imena. Ako folder ne sadrži nijednu, stavka glasi **No example projects**. Stavke nema kada folder nedostaje, kao ni u verziji za preglednik. Pri otvaranju primjera prvo se pojavljuje pitanje ako imate nesačuvane izmjene, kao i pri svakom otvaranju projekta.

### Otvaranje datoteke iz komandne linije

Desktop izvršna datoteka prihvata jednu datoteku na komandnoj liniji:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Datoteka modela se uvozi, a datoteka projekta se otvara. Uz putanju se mogu navesti i opcije. Nečitljiva datoteka, nepoznata ekstenzija ili više putanja datoteka daju statusnu poruku `open refused` i ostavljaju prazan projekat. Pogledajte [Komandna linija](@/guide/automate/cli.md#open-a-file-in-the-window) za podržane ekstenzije i razliku u odnosu na alat bez grafičkog sučelja. Pri otvaranju bez grafičkog sučelja, projekat čija se povezana datoteka modela promijenila od posljednjeg čuvanja i dalje se otvara: promijenjena datoteka se ponovo uvozi, a otvaranje se ne računa kao neuspjelo.

### Šta vidite nakon otvaranja dokumenta

Pri otvaranju dokumenta kamera se kadrira na otvoreni dio i pripremak, pa se pri kruženju pogled okreće oko dijela, a ne oko cilja starog pogleda. Pritisnite F da u bilo kojem trenutku ponovo kadrirate. Kod struga se u prikazu osa glavnog vretena postavlja slijeva nadesno, s poprečnim suportom gore (glodačko-strugarski centar, tj. strug s pogonjenim alatima, zadržava prikaz za glodanje). Ovo mijenja samo pogled, ne nultu tačku radnog predmeta niti program dobijen postprocesorom.

### Obavijesti o ažuriranju

Desktop aplikacija pri pokretanju provjerava GitHub Releases, najviše jednom u 24 sata. Kada pronađe noviju verziju, na vrpci se pojavljuje **Update available: vX.Y.Z**. Odaberite to da otvorite napomene o izdanju u pregledniku. Da isključite provjere pri pokretanju, poništite **Check for updates** u **Settings**.

### O programu

**Settings** ima odjeljak **O programu**: šta je CamCraft, linkove na održavatelja i repozitorij, **Version**, **Build time** i **Source commit** tog izdanja, linkove na obavijesti trećih strana i CamCraft licencu, te listu **Contributors** s javnim GitHub korisničkim imenima. Lista je pohranjena u izdanju i prikazuje se bez mreže; izdanje bez nje to i navodi. Botovi, održavatelj i korisnička imena s liste za izuzimanje nisu navedeni. CamCraft je neovisan od kompanije Autodesk, koja je vlasnik zaštitnog znaka HSMWorks.

### Teme i čitači ekrana

Vrpca, naslovi njenih grupa, tabovi operacija i stablo preglednika preuzimaju veličine i boje iz teme, pa se tekst i simboli jasno čitaju i u temi Horizon Day i u temi Teal Night. Redovi preglednika, njihovi prekidači s okom i redovi kontekstnog menija imaju oznake pristupačnosti, pa ih čitač ekrana ili automatizirani test može imenovati.

Na listi tema na stranici **Appearance** u **Settings** prvo su **Dark** i **Light**, a zatim ugrađene teme u izgledu SolidCrafta, kao što su Nord, Gruvbox, Tokyo Night i SolidCraft 95. Kratke liste tema (**View > Theme** i dugme za temu na vrpci) završavaju stavkom **More themes…**, koja otvara tu stranicu. Tema mijenja prozore, menije i panele; 3D prikaz zadržava podlogu teme Dark ili Light, pa se putanje alata, pomaci i upozorenja jednako čitaju u svakoj temi. **Browse…** učitava datoteku teme u vlastitom formatu CamCrafta ili u formatu tema SolidCrafta. Tema koju aktivni način za vid boja ne može prikazati čitljivo odbija se već pri odabiru, uz poruku koja navodi njen naziv ("theme not selected: ..."), i ništa se ne mijenja.

### Širina linija i zaglađivanje rubova

Otvorite **Settings** na traci aplikacije, zatim odaberite **Graphics** da podesite način iscrtavanja prikaza:

- **Line width** (1, 1.5, 2 ili 3 pt; zadano je 1.5) određuje širinu putanja alata, ravni visina, kontura i osa. Ove linije uvijek imaju glatke rubove.
- **Anti-aliasing** (Off, 2x ili 4x; zadano je 4x) zaglađuje rubove modela i pripremka. 4x koristi najviše grafičke memorije; smanjite tu vrijednost na sporom integriranom grafičkom čipu. Broj uzoraka koji grafički uređaj ne nudi prikazuje se, ali se ne može odabrati.

Oba izbora se čuvaju za sljedeće pokretanje.

Prozor **Settings** ima listu stranica lijevo i polje za pretragu koje pronalazi postavku na bilo kojoj stranici. Izbor se prikazuje odmah, ali se zapisuje tek kada kliknete **Apply** ili **OK**. **Cancel** ili Esc poništava sve izmjene. **Restore page defaults** vraća otvorenu stranicu na zadane vrijednosti. Postavke nisu u historiji poništavanja.

## Kartica Issues

**Issues card** je prozor s informacijama i greškama ispod prikaza. To je kartica domaćina panela kao i ostale, pa je možete usidriti, sklopiti i odvojiti kao plutajuću. U novom rasporedu ona je na početku zatvorena, a zatvorena kartica prikazuje se kao pilula. Njen red tabova ima tri taba: **Issues**, s brojem otvorenih problema; **Jobs**, s brojem generisanja koja se izvršavaju i koja čekaju; i **Checks**. Kartica se otvara na tabu Issues.

### Issues

Tab Issues ima po jedan red za svaki otvoreni problem. Svaki red je kartica izvještaja: naslov je uzrok u jednoj rečenici, podnaslov je riječ za njegov nivo (failed, stale, review ili note), a ima i jedno dugme za ispravku. Rasklopite red da vidite detalje; **Copy details** kopira cijeli uzrok, a uzrok se nalazi i u tekstu koji se prikaže kada zadržite pokazivač iznad reda. Dugme **Report** na kartici otvara prozor za prijavu problema. Njeno dugme **Delete** ne briše ništa: problem nestaje kada se otkloni njegov uzrok, i to se navodi u statusnoj liniji. Neuspjeli redovi su na vrhu, a broj na tabu broji sve redove.

| Uzrok | Dugme | Šta radi |
|---|---|---|
| Alat ne odgovara operaciji | **Choose tool** | Otvara stranicu operacije na redu za alat (Tool) |
| Postprocesor odbija operaciju | **Show warnings** | Otvara stranicu operacije |
| Posljednje generisanje operacije nije uspjelo (pohranjeno stanje Failed, pogledajte [Čitanje odbijanja](@/guide/reference/refusals.md)) | **Regenerate** | Ponovo generiše operaciju, kao i njeno dugme Generate |
| Otvoren je prozor **Post refused** | **Show refusal** | Dovodi taj prozor naprijed |
| Putanja alata je zastarjela | **Regenerate** | Ponovo generiše operaciju, kao i njeno dugme Generate |
| Operacija ima upozorenja koja treba pročitati | **Show warnings** | Otvara stranicu operacije |
| Operacija ima samo napomene o ulazu u materijal | **Show warnings** | Otvara stranicu operacije |
| Postavka nema mašinu | **Choose machine** | Otvara stranicu Machine te postavke |

Operacija koja nikada nije generisana nema red; preglednik je prikazuje kao **never**. Redovi čitaju isto stanje operacije kao preglednik, traka Properties i statusna linija, pa se to četvero nikada ne razilazi. Kartica je jedino mjesto koje navodi razlog neuspjeha: neuspjelo generisanje otvara karticu na njegovom redu, a traka i red u pregledniku upućuju na nju. Red o odbijanju ostaje i nakon što uredite dokument, uz dodatak "The document has changed since." (dokument je od tada promijenjen). Red nestaje kada postprocesor uspješno prođe, kada zatvorite prozor **Post refused** ili kada otvorite ili započnete drugi dokument.

### Jobs

Tab Jobs ima jedan red za generisanje koje se izvršava: operaciju, vrijeme izvršavanja, dokle je stiglo (procenat, ili korak kada generator ne daje ukupan broj), traku napretka i **Cancel**. Svaki posao koji čeka također ima red s dugmetom **Cancel**. Cancel u redu zaustavlja samo taj posao, a red čekanja se nastavlja; **Cancel generation** u preklopu prikaza i dalje zaustavlja posao koji se izvršava i odbacuje red čekanja. Ispod njih tab navodi neuspjele i odbijene operacije (uz svaku piše "see Issues"), neuspjeh koji nijedno stanje operacije ne bilježi, s cijelim uzrokom, te nedavne završetke: generisane i otkazane. Oznaka taba broji neuspjele i odbijene odvojeno, na primjer "Jobs 0 · 1 failed". Postprocesor koji se izvršava zauzima prvi red.

### Checks

Kartica Checks ima tri reda: **Collision**, **Machine travel** i **Fixture**. Svaki pokazuje da je provjera prošla, nije prošla ili nije izvršena. Provjera prolazi samo kada svaka operacija ima ažurnu putanju alata i ništa nije pronađeno; u suprotnom nije izvršena i navodi koliko. Bez mašine provjere hoda i stezne naprave nisu izvršene. Red Fixture broji svoja tijela. Ako ne pronađe nijedan sudar, a preskoči neko tijelo, prikazuje **partly checked** i "Not checked: ghost (no geometry to read)." (nije provjereno: nema geometrije za čitanje). Provjera koja nije prošla vidi se u nazivu kartice ("Checks · 1 failed"). Uslov za postprocesor i dalje važi.

### Oznaka Issues

Sklopite ili zatvorite karticu i ona postaje **Issues pill** (oznaka Issues) dolje lijevo u pogledu. Na oznaci piše "Issues", a zatim su simbol i brojevi u obliku teksta, na primjer "1 failed · 1 note". Otvoreni prozor **Post refused** broji se zasebno kao "refused" (odbijeno), pa je broj "failed" jednak broju neuspjelih i odbijenih operacija u oznaci preglednika. Jedan klik na oznaku ponovo otvara karticu. Dugme za zatvaranje na oznaci ne briše je ("Issues cannot be cleared"): problemi nestaju kada se otklone njihovi uzroci.

<a id="a-first-toolpath"></a>

## Prva putanja alata

1. **Uvezite model.** Kliknite {{ <icon name="folder-open" /> }} **Model** i odaberite STL, OBJ ili STEP datoteku. Ako uvezena mreža ima rupe, stranica modela ima **Repair mesh**, koji spaja vrhove, popunjava rupe i javlja šta je promijenio. Zatvorene STL i OBJ ljuske s orijentacijom prema unutra pri uvozu se okreću prema van, tako da njihove provjere tijela koriste vanjsku stranu dijela. Zatvorena STEP ljuska kojoj pri izradi mreže nedostaju stijenke može se učitati kao **Incomplete** za pregled i postavljanje stezanja. Njena stranica imenuje rupu; svaku operaciju na njoj postprocesor odbija. Ponovo izvezite ispravan model ili uvezite STL; povećanje budžeta faceta ne popravlja stijenke koje nedostaju.
2. **Zadajte pripremak.** Kliknite {{ <icon name="tree-stock" /> }} **Stock**. Pripremak je kvadar, valjak ili kopija modela.
3. **Postavite nultu tačku radnog predmeta.** Kliknite {{ <icon name="tree-wcs" /> }} **Origin** da zadate koordinatni sistem obratka (WCS) u kojem je program napisan.
4. **Dodajte alat.** Kliknite {{ <icon name="tools" /> }} **Tools**, zatim **New tool…**. Unesite vrstu i veličinu reznog alata, a zatim odaberite **Add tool**. Pogledajte [Alati i biblioteke alata](@/guide/set-up/tools.md) za držače alata, brojeve alata te uvoz i izvoz `.camtools` biblioteka.
5. **Dodajte operaciju.** Odaberite jednu iz grupe operacija, na primjer {{ <icon name="op-face" /> }} **Face** na kartici **2D**. Njena stranica otvara se s karticama: Geometry, Heights, Passes, Lead in / Lead out (prilaz alata / odmicanje alata), Feeds (posmaci), a za nekoliko vrsta i Machine. Pojedina vrsta prikazuje samo kartice za koje ima postavke.
6. **Generišite.** Kliknite {{ <icon name="act-generate" /> }} **Generate** na dnu stranice. **Apply** potvrđuje izmijenjene postavke bez generisanja; **Clear toolpath** uklanja putanju, ali zadržava operaciju.
7. **Provjerite.** Koristite {{ <icon name="act-simulate" /> }} **Simulate** da pokrenete program na pripremku, a {{ <icon name="tree-stock" /> }} **Deviate** da uporedite obrađeni pripremak s modelom.
8. {{ <icon name="device-floppy" /> }} **Save** projekat (`.cc`) i {{ <icon name="act-post" /> }} obradite ga [postprocesorom](@/guide/check-and-post/posting.md).

Više zadataka: [Uobičajeni tokovi rada](@/guide/getting-started/workflows.md).

Kompletni prvi dijelovi, svaki na jednoj mašini: [Vaš prvi dio na CNC ruteru](@/guide/getting-started/first-router-part.md) (posao na ruteru s pločastim materijalom) i [Vaš prvi dio s 4 ose](@/guide/getting-started/first-4axis-part.md) (indeksirana 3+1 obrada na mašini Tormach 770MX s microARC 4). Na istoj mašini, [Vaš prvi program s kontinuiranom obradom u 4 ose](@/guide/getting-started/first-continuous-4axis-part.md) obrađuje postprocesorom i izvršava u praznom hodu program koji okreće osu A tokom kretanja posmakom.

## Poništavanje

Svaka izmjena dokumenta je naredba, pa Ctrl+Z i Ctrl+Y (Cmd+Z i Cmd+Y na macOS-u) prolaze korak po korak kroz uvoze, pripremak, alate, postavke operacija i stezanja. Promjene teme, pomjeranje pogleda, prelazak pokazivačem i trenutni položaj reprodukcije simulacije nisu dio historije.

Prije uvoza modela pročitajte [Jedinice i koordinate](@/guide/reference/units-and-coordinates.md): STL ili OBJ datoteka nema jedinicu, a grešku od 25.4 puta lako je previdjeti.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
