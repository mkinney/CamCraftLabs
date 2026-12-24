+++
title = "Kvalita povrchu a tolerance"
description = "Boční krok a výška hřebínků, přídavek na dokončování, nastavení tolerance a dodržení rozměru mezi upnutími."
weight = 6
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

## Zásady

**Výška hřebínků.** Kulový nástroj nebo nástroj se zaobleným čelem, který postupuje bočními kroky po zakřivené ploše, zanechává mezi průchody hřebínek. Pro kulový nástroj o poloměru `R` a boční krok `s` je výška hřebínku `h = R - sqrt(R^2 - (s/2)^2)`, přibližně `s^2 / (8R)`. Pro dosažení cílové výšky je boční krok přibližně `sqrt(8 R h)`. Zmenšením bočního kroku na polovinu klesne výška hřebínku na čtvrtinu, ale doba řezu je dvojnásobná. Na rovném dně obráběném čelně plochou stopkovou frézou nezanechá boční krok žádný hřebínek, ale sousední průchody se přesto musí překrývat.

**Přídavek na dokončení.** Pro dokončovací průchod ponechte malou, rovnoměrnou vrstvu a obrobte ji řezem s lehkým a stálým zatížením. Je-li vrstva příliš malá, dokončovací nástroj na nerovnoměrném povrchu po hrubování jen tře; je-li příliš velká, nástroj se prohýbá.

**Tolerance modelu a tolerance dráhy nástroje.** Model má rozměrové tolerance (co dovoluje výkres). Dráha nástroje má vlastní toleranci: největší chybu vzniklou aproximací křivek krátkými pohyby. Toleranci dráhy nástroje udržujte s dostatečnou rezervou uvnitř tolerance součásti, například jako její zlomek. Přísnější hodnota znamená větší programy a pomalejší pohyb na stroji.

**Dodržení tolerance mezi upnutími.** Každé opětovné upnutí přidává chybu polohy. Prvky, které musí mít vůči sobě přesný vztah, je nejlepší obrobit řezem v jednom upnutí nebo je ustavit od společné základny, například od otvoru obrobeného vyvrtáváním nebo od obrobené plochy.

## Co dělá CamCraft

- **Cusp height** je nastavení u operací frézování. U druhů 3D finish představuje cílovou hodnotu dokončení: rozteč drah a úrovní se odvozuje od ní, takže výška hřebínků přibližně odpovídá hodnotě cusp height (při hrubší hodnotě cusp height je o něco větší). Je-li boční krok nastaven na **Auto**, CamCraft ho vypočítá z hodnoty cusp height a nástroje podle vztahu pro výšku hřebínků; zadaný boční krok má před ním přednost.
- **Chord tolerance** je k dispozici u vzorů 3D finish, které nabízejí proložené přímky a oblouky. Omezuje tětivovou chybu, když tyto pohyby sledují model. **Auto** používá čtvrtinu hodnoty cusp height. Tím se řídí aproximace křivek, nezávisle na výšce hřebínků mezi průchody.
- **Kontrola hřebínků** u 3D dokončování hlásí hřebínek, který přesahuje toleranci. Zobrazí se a uvede u operace, ale je to jen upozornění na kvalitu a nikdy neblokuje výstup z postprocesoru (není to ani zaříznutí, ani kolize).
- **Stock to leave** je přídavek na dokončení.
- **Setups** přenášejí polotovar a posunutí počátku mezi upnutími (**Carry stock and WCS over**) a pozdější upnutí vidí materiál, který zanechalo dřívější. Viz [Upnutí](@/guide/set-up/setups.md).

CamCraft nenačítá tolerance z modelu a nekontroluje naprogramovaný rozměr proti výkresu. Program je dráha směřující ke geometrii modelu; zda součást odpovídá výkresu, se rozhodne jejím změřením. Přesnost upnutí při opětovném upínání závisí na vašem upínání obrobku a nastavení nuly dotykem, CamCraft ji ověřit nemůže.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
