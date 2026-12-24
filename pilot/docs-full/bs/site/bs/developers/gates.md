+++
title = "Testne kapije"
description = "Tri nivoa kapija, koji se pokreću lokalno pomoću cargo xtask gate."
weight = 3
+++

> **Rad je u toku.** Ovo je pregledna verzija prevoda, a ne službena dokumentacija. Za pravu dokumentaciju idite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Ova stranica je mašinski prevod. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, tačna je engleska stranica. Radionički termini ovog jezika manje su pouzdani od termina drugih jezika.

Testovi se izvršavaju lokalno, na bilo kojem operativnom sistemu, jednom naredbom iz cratea `xtask/` u radnom prostoru: `cargo xtask gate <tier>`. Postoje tri nivoa, tako da izmjena nikada ne čeka satima na nepovezane testove. Za pregled koda postoji zasebna lagana traka.

| Nivo | Kada | Šta se izvršava | Cilj |
|---|---|---|---|
| `quick` | svaka izmjena | samo testni binarni programi i testne funkcije koje diff dotiče, u debug režimu | 5 minuta ili manje |
| `batch` | prije grupe commitova | svi debug skupovi testova osim sporih, skupovi testova korisničkog interfejsa i clippy | 20 minuta ili manje |
| `release` | pri izradi izdanja | sve, uključujući ignorisane teške trake testova u release režimu | koliko god bude potrebno |

`cargo xtask gate light` izvršava lagane parnjake teških testova (s manjim testnim podacima (fixtures) ili smanjenim skupovima) u release režimu, pri pregledu koda i spajanju.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Dnevnici se zapisuju u `gate-logs/<tier>-<timestamp>/`. Skripte `scripts/gate.ps1` (PowerShell) i `scripts/gate.sh` (bash) su tanki omotači koji prosljeđuju poziv na `cargo xtask gate`. Sama naredba `cargo xtask gate` ista je na sistemima Windows, macOS i Linux.

## Testirajte izmjenu, a ne sve

Ispravka se dokazuje testovima koji je potvrđuju, pokrenutim jedan po jedan. Cijeli skup testova pokreće se samo kada izmjena dotiče ono što taj skup pokriva; zaglavlje svakog skupa navodi module koje pokriva (njegovu mapu kapija), a `quick` bira skupove na osnovu tih mapa.

## Gdje se nalaze testovi

- `crates/app/tests/`: testovi aplikacije i naredbi, sa zajedničkim testnim podacima (fixtures) u `tests/common/`.
- `crates/ui/tests/`: testovi korisničkog interfejsa koji pokreću stvarnu aplikaciju; pokrećite ih s radnim direktorijem `crates/ui`.
- Svaki drugi crate ima vlastite testove. Referentni (golden) izlazi putanja alata i G-koda nalaze se u `tests/golden/`.
- Testovi koji u debug režimu traju duže od otprilike jedne minute označeni su s `#[ignore]`, uz naziv njihove teške trake, i izvršavaju se na release nivou.
- Pikselne snimke (snapshots) korisničkog interfejsa izvršavaju se samo na release nivou. Pull request nikada ne mijenja PNG datoteku snimke; strukturni testovi provjeravaju ono što svaka snimka štiti, u obliku teksta koji vrijedi na svakom operativnom sistemu.

## GitHub Actions

Minute za Actions ograničene su budžetom i pull request sam po sebi ne pokreće nijedno izvršavanje. Svaki push na `main` izvršava batch nivo na vlastitom (self-hosted) runneru (`post-merge.yml`). `release.yml` gradi i objavljuje izdanje (i ovu web stranicu) iz `vX.Y.0` taga. Obično izvršavanje pokrenuto ručno na grani gradi kao provjeru i ne objavljuje ništa; izvršavanje pokrenuto ručno na `vX.Y.0` tagu objavljuje, kao što to radi faza tag u `cut.yml`. Izvršavanje `site_only` s grane `site/*` postavlja web stranicu bez izdanja. Workflow za izradu izdanja (`cut.yml`) i izvršavanje testova za pull request (`pr-test.yml`) pokreću se ručno i koriste vlastite (self-hosted) runnere.

---

**Predložite izmjenu:** [ispravite prevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28bs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28bs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=bs&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
