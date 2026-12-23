+++
title = "Komennot ja kumoaminen"
description = "Jokainen dokumentin muutos on komento, jonka voi kumota."
weight = 2
+++

> **Työ on kesken.** Tämä on käännöksen esikatselu, ei virallinen dokumentaatio. Varsinainen dokumentaatio on osoitteessa <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> Tämä sivu on konekäännös. Yksikään äidinkielinen puhuja ei ole vielä tarkistanut sitä. Jos se poikkeaa englanninkielisestä sivusta, englanninkielinen sivu on oikeassa.

## Kaikki on komentoja

Käyttöliittymä ei koskaan muuta dokumenttia kirjoittamalla suoraan kenttään. Muutos on **komento**: arvo, joka osaa toteuttaa itsensä ECS-maailmaan ja kumota itsensä täsmälleen.

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

Historia (`History` tiedostossa `crates/app/src/commands/mod.rs`) on suoritettujen komentojen lineaarinen kumoamis- ja uudelleentekopino, ja se on ainoa totuuden lähde sille, mitä kumoaminen (Ctrl+Z, macOS:ssä Cmd+Z) ja uudelleen tekeminen (Ctrl+Y, macOS:ssä Cmd+Y) voivat tehdä. Uuden komennon suorittaminen tyhjentää uudelleentekopinon. Historia pitää kirjaa myös viimeisimmän tallennuksen aikaisesta syvyydestä, joten kumoaminen takaisin tallennettuun kohtaan tekee dokumentista jälleen muuttumattoman.

Esimerkkejä: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`. Näkymän lyhytaikainen tila (osoittimen kohdistus, kamera, vetämisen esikatselut, simuloinnin toistokohta) on välittömän tilan (immediate mode) tietoa, eikä sitä voi kumota.

## Tarkistus luontivaiheessa

Komento tarkistaa syötteensä, kun se luodaan, ei silloin, kun se suoritetaan. Virheellinen aihio, tyhjä asetuksen nimi tai muutos, joka ei muuta mitään, hylätään `CommandError`-virheellä, joka nimeää ongelman, joten virheellinen syöte ei koskaan päädy historiaan, ja `apply` / `invert` ovat pelkkiä kirjoituksia, jotka eivät voi epäonnistua kesken suorituksen.

## Komentojen mukana toimitetaan MCP-työkalu

`camcraft-cli mcp` käynnistää Model Context Protocol -palvelimen, jonka avulla tekoälyagentti voi käyttää CamCraftia; sen työkalut (hakemistossa `crates/app/src/mcp/`) kutsuvat samoja kumottavia komentoja, joita graafinen käyttöliittymä käyttää. Ohjeet sen käynnistämiseen ja käyttöön ovat [tekoälyagenttien (MCP) oppaassa](@/guide/automate/mcp.md). Pull request, joka lisää käyttäjälle näkyvän komennon, lisää myös sen MCP-työkalun tai kirjaa sitä varten jatkotehtävän (issue).

## Poistaminen vapauttaa kaiken

Entiteetin poistaminen vapauttaa kaikki siihen liitetyt resurssit, esimerkiksi poistetun työvaiheen välimuistiin tallennetut työstöradan ja jäännösmateriaalin hilaverkot. Muistivuotoa pidetään kriittisenä virheenä.

---

**Ehdota muutosta:** [korjaa käännöstä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28fi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) tai [korjaa englanninkielistä tekstiä](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28fi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=fi&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
