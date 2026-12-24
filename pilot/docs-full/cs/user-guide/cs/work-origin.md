> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/work-origin.md>.

# Kde je počátek obrobku a jak ho změnit

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

Každé upnutí má jeden počátek souřadného systému obrobku (WCS). Je to bod, který program označuje jako X0 Y0 Z0, a bod, který na stroji odměřujete dotykem. Pokud počátek stroje a počátek v CamCraft nejsou tentýž bod, program provede řez na nesprávném místě, například řez naprázdno ve vzduchu nad součástí. Zkontrolujte to před prvním řezem.

## Kde CamCraft uvádí, kde je počátek

- **Stránka WCS** pro souřadný systém obrobku (klikněte v prohlížeči na řádek **WCS** daného upnutí). Řádek pod nadpisem slovně uvádí, kde je počátek, například `G54 origin: top of stock, front-left corner - the program's zero point`.
- **Seřizovací list** má stejný slovní popis na svém řádku `origin:`, pod číselnými hodnotami souřadného systému obrobku.
- **Grafické okno** vykresluje počátek jako trojici os souřadného systému obrobku.

Slovní popis udává polohu počátku vůči kvádru polotovaru, nebo vůči mezím modelu, když polotovar není. Vlevo a vpravo se určuje podél X, vpředu a vzadu podél Y (stojíte vpředu, na straně -Y) a dole a nahoře podél Z. Počátek, který neleží v rohu, ve středu hrany ani ve středu kvádru, se místo toho udává jako vzdálenosti od levé strany, přední strany a horní strany kvádru.

Slovní popis vždy popisuje polotovar tak, jak leží na stole stroje, při pohledu zepředu na stroj. To platí i u upnutí, jehož součást je vyrovnaná nebo přepnutá (převrácená nebo otočená), a u otočeného počátku obrobku: kvádr polotovaru je umístěn na stole a otočením počátku se mění osy programu, nikoli roh, na kterém leží počátek.

Počátek nového upnutí leží v počátku globálního souřadného systému, dokud jej neumístíte.

## Jak jej změnit

Na stránce WCS pro souřadný systém obrobku buď:

- klikněte na jeden z devíti bodů **Anchor on** (po zvolení jeho úrovně v Z), čímž se počátek ihned umístí; nebo
- zadejte **X / Y / Z origin** a úhly a potom klikněte na **Set origin** v dolní části stránky, vedle **Close**. Tlačítko je zašedlé, dokud žádná zadaná hodnota nečeká na použití.

Dokud zadané hodnoty nejsou použity, zápatí zobrazuje **Origin not applied**. Zavřením stránky se nepoužijí. Otočení o čtvrt otáčky a **Level** se použijí ihned.

Rozevírací seznam posunutí počátku (G54-G59) pod stránkou pouze volí slovo, které zapíše postprocesor. Počátek neposouvá.

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20work-origin.md%20%28cs%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20work-origin.md%20%28cs%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fwork-origin.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
