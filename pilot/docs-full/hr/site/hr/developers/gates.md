+++
title = "Testne provjere"
description = "Tri razine provjere, koje se pokreću lokalno naredbom cargo xtask gate."
weight = 3
+++

> **Rad u tijeku.** Ovo je pretpregled prijevoda, a ne službena dokumentacija. Pravu dokumentaciju potražite na <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Ova je stranica strojno prevedena. Još je nije provjerio nijedan izvorni govornik. Ako se razlikuje od engleske stranice, točna je engleska stranica. Stručni izrazi iz radionice na ovom su jeziku manje pouzdani nego na drugim jezicima.

Testovi se pokreću lokalno, na bilo kojem operacijskom sustavu, jednom naredbom iz cratea `xtask/` u radnom prostoru: `cargo xtask gate <tier>`. Postoje tri razine, tako da promjenu nikad ne zadržavaju sati nepovezanih testova. Zasebna lagana traka služi za pregled.

| Razina | Kada | Što pokreće | Cilj |
|---|---|---|---|
| `quick` | svaka promjena | samo testni izvršni programi i testne funkcije koje diff dotiče, u debug načinu | 5 minuta ili manje |
| `batch` | prije skupine commitova | svi debug skupovi testova osim sporih, skupovi testova sučelja i clippy | 20 minuta ili manje |
| `release` | pri izradi izdanja | sve, uključujući zanemarene teške trake u release načinu | koliko god trajalo |

`cargo xtask gate light` pokreće lagane inačice teških testova (manji testni podaci ili smanjeni skupovi) u release načinu, pri pregledu i spajanju.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

Zapisnici se spremaju u `gate-logs/<tier>-<timestamp>/`. Skripte `scripts/gate.ps1` (PowerShell) i `scripts/gate.sh` (bash) tanki su omotači koji pozive prosljeđuju naredbi `cargo xtask gate`. Sama naredba `cargo xtask gate` jednaka je na sustavima Windows, macOS i Linux.

## Testirajte promjenu, a ne sve

Ispravak se dokazuje testovima koji ga učvršćuju, pokrenutima jedan po jedan. Cijeli skup testova pokreće se samo kada promjena dotiče ono što taj skup pokriva; zaglavlje svakog skupa navodi module koje pokriva (njegovu kartu provjere), a `quick` odabire skupove prema tim kartama.

## Gdje se nalaze testovi

- `crates/app/tests/`: testovi aplikacije i naredbi, sa zajedničkim testnim podacima u `tests/common/`.
- `crates/ui/tests/`: testovi sučelja koji pokreću stvarnu aplikaciju; pokrećite ih s radnim direktorijem `crates/ui`.
- Svaki drugi crate ima vlastite testove. Referentni (golden) izlazi putanja alata i G-koda nalaze se u `tests/golden/`.
- Testovi koji u debug načinu traju dulje od otprilike minute označeni su s `#[ignore]`, uz navedenu tešku traku, i pokreću se na razini release.
- Snimke piksela korisničkog sučelja provjeravaju se samo na razini release. Pull request nikad ne mijenja PNG snimke; strukturni testovi potvrđuju ono što svaka snimka štiti, u obliku teksta koji vrijedi na svakom operacijskom sustavu.

## GitHub Actions

Minute za Actions ograničene su proračunom, a pull request sam po sebi ne pokreće nijedno izvođenje. Svaki push na `main` pokreće razinu batch na vlastitom runneru (`post-merge.yml`). `release.yml` gradi i objavljuje izdanje (i ovo web-mjesto) iz taga `vX.Y.0`. Obično izvođenje ručno pokrenuto na grani gradi radi provjere i ništa ne objavljuje; izvođenje ručno pokrenuto na tagu `vX.Y.0` objavljuje, kao i faza tag u `cut.yml`. Izvođenje `site_only` s grane `site/*` postavlja web-mjesto bez izdanja. Tijek rada za izradu izdanja (`cut.yml`) i pokretač testova za pull requestove (`pr-test.yml`) pokreću se ručno i koriste vlastite runnere.

---

**Predložite izmjenu:** [ispravite prijevod](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28hr%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ili [ispravite engleski tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28hr%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=hr&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
