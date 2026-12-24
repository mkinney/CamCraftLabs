+++
title = "Posada a prova d'un programa"
description = "Simulació, verificació i què volen dir els seus rebuigs, prova en buit, bloc a bloc i comprovació de la primera peça."
weight = 7
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/proving-out.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Els principis

Un programa és l'afirmació que una trajectòria és segura i elimina el material correcte. Demostreu-ho per etapes, cadascuna més barata que un xoc:

1. **Simulate** el tall del material en brut i compareu el resultat amb el model.
2. **Prova en buit** a la màquina, amb el capçal aturat i l'eina ben per sobre de la peça (per exemple, amb el decalatge Z augmentat), observant tota la trajectòria per detectar qualsevol cosa inesperada.
3. **Bloc a bloc** en els primers talls: una línia cada vegada, amb els correctors manuals d'avanç i d'avanç ràpid reduïts, una mà a l'aturada i vigilant la distància restant.
4. **Primera peça.** Feu el tall d'una sola peça, mesureu-la i només llavors executeu el lot.

El programari comprova les dades del model, del material en brut, de l'eina i de la màquina que se li han donat. No pot veure una brida que us heu oblidat d'introduir ni una longitud d'eina errònia.

## Què fa CamCraft

- **Simulate** executa el programa contra el material en brut. **Deviate** acoloreix les zones on queda material o on el programa ha fet un tall dins de la peça, i **Frame rest** i **Frame gouge** porten al pitjor punt de cada cas. **Paths** mostra juntes les trajectòries de l'eina desades a la memòria cau.
- **Verify** s'executa en fer **Post**. Només escriu el programa quan totes les operacions estan generades i actualitzades, cap no té un avís bloquejant i tot el programa supera la comprovació: cap tall no desitjat dins de la peça, cap moviment que colpegi un utillatge, cap avanç ràpid que travessi el material en brut i cap moviment que superi un límit declarat per la màquina muntada. Vegeu [Postprocessament](@/guide/check-and-post/posting.md).
- **Què vol dir un rebuig.** El missatge indica l'operació i el problema. Un rebuig per tall no desitjat dins de la peça vol dir que l'eina de tall simulada ha eliminat material del model; un rebuig per avís indica els moviments assenyalats, que estan marcats a la finestra gràfica. La taula de missatges habituals és a [Llegir un rebuig](@/guide/reference/refusals.md) i a [Resolució de problemes](@/guide/reference/troubleshooting.md).
- **Per què rebutjar en lloc d'avisar.** Un avís en un quadre de diàleg es passa per alt amb un clic i el programa es postprocessa igualment. Quan la sortida podria fer entrar l'eina dins de la peça o d'un utillatge, CamCraft no escriu res i deixa intacte qualsevol fitxer existent. Les notes orientatives es mostren a l'operació sense retenir la sortida del postprocessador. Alguns exemples són la qualitat de l'escaló entre passades, la distància de cerca del palpador, l'abast de la part tallant de l'eina, la tria de l'entrada i el contacte de l'eina amb el material. Llegiu aquestes notes abans de tallar; una nota no substitueix les comprovacions de col·lisió.
- **"Not judged" (sense avaluar) no és "fine" (correcte).** Una anàlisi de material ocult que esgota el seu límit de càlcul s'informa com a no avaluada i reté la sortida del postprocessador. Mai no compta com a zero material restant. Si la simulació del material en brut del programa no es pot completar, n'indica el motiu. El postprocessament només pot continuar quan les comprovacions actualitzades de les operacions cobreixen el programa i se superen les altres comprovacions obligatòries; en cas contrari, es rebutja. En el mode Envelope, un tall recte amb l'eina vertical (sense inclinar), fet amb fresa cilíndrica plana o fresa tòrica, es comprova contra el sòlid del model per detectar talls no desitjats dins de la peça; qualsevol tall en arc o amb l'eina inclinada fet amb aquestes eines es dona per fallit, per seguretat, com a tall no desitjat dins de la peça. Per a una operació 3D Finish Waterline amb aquestes eines de tall, Envelope mesura després el material en brut restant: les marques d'esglaó entre nivells apareixen com una nota d'escaló entre passades, i el material en brut que queda en un racó més tancat que l'eina de tall s'indica (tipus MCP `rest_unformed`) i reté la sortida del postprocessador. Per a qualsevol altre tall amb fresa plana o tòrica, Envelope no mesura el material en brut restant. Un cop acabada la comprovació geomètrica amb l'eina vertical, informa `flat or bull-nose rest unmeasured from move <n>` (tipus MCP `rest_unjudged`) i reté la sortida del postprocessador en lloc de considerar que el material en brut restant és zero. Un tall en arc o amb l'eina inclinada que no es pot avaluar informa, en canvi, d'un tall no desitjat dins de la peça, sense aquest avís de material restant. (3D Finish admet una fresa cilíndrica plana o una fresa tòrica només en el seu patró Waterline; les altres operacions de fresatge en mode Envelope encara requereixen freses de mitja bola.)
- **Material en brut que una bola no pot assolir.** En una passada de fresa de bola amb l'eina vertical (sense inclinar), el material en brut amagat sota el material de la mateixa peça (un forat transversal tancat, una contrasortida), que cap posició de la bola des de dalt no pot tocar sense tallar la peça que té a sobre, s'indica amb la seva profunditat i ubicació (tipus MCP `beyond_reach`) i no reté la sortida del postprocessador: l'ha de tallar una altra estacada o una eina de tall per a contrasortides. En una passada amb l'eina inclinada, aquest material en brut continua sent material en brut restant de la passada i reté la sortida del postprocessador; en una fresa de bola amb coll rebaixat, l'abast acaba al coll, de manera que el material en brut situat sota un sostre per sota del qual podria passar el coll també reté la sortida del postprocessador.
- **Els fulls d'estacada** llisten les eines de cada estacada en l'ordre de canvi, amb el temps estimat, per a l'operari.

Que la comprovació surti en verd no és cap garantia. Feu els passos anteriors de prova en buit, bloc a bloc i primera peça amb qualsevol programa nou.

## Simulació del material en brut a CamCraft

Aquests punts descriuen què fa la simulació del material en brut en aquesta versió:

- Quan la fila Stock (material en brut) de l'estacada activa està amagada al Browser, la línia de sota els controls de reproducció de la simulació diu: "The stock is hidden, so the material removal is not shown. Show the Stock row in the Browser to see it." (El material en brut està amagat, de manera que no es mostra l'eliminació de material. Mostreu la fila Stock al Browser per veure-la.)
- Quan el programa té més d'una estacada, la simulació mostra el material en brut sense mecanitzar. Això només és per a la visualització. La targeta de reproducció diu "Uncut stock shown (display only)" (es mostra el material en brut sense mecanitzar, només visualització), i la línia de sobre la vista indica el material en brut que fan servir les operacions, per exemple "the operations of Setup2 use what Setup1 leaves behind" (les operacions de la segona estacada fan servir el que deixa la primera). La pàgina de paràmetres d'una estacada així també ho diu.
- El motor de camp fa a trossos el tall de les passades llargues i de les penetracions profundes d'una eina ampla. Un moviment curt d'una eina ampla també talla. Abans, el motor de camp rebutjava moviments que el motor de columnes sí que tallava.
- Un costat del material en brut que és uns quants passos de coma flotant més llarg que un nombre enter de cel·les no rep cap columna, llosa ni cel·la de veredicte addicional.
- Un fons de tall situat sobre la retícula de mostreig genera, mitjançant marching tetrahedra, una malla que és un sòlid tancat vàlid, també quan les seves mostres donen valors minúsculs de tots dos signes.
- La comprovació de malla tancada rebutja una aresta compartida per quatre facetes o més, no només per un nombre senar. Una malla així es genera, com a alternativa, amb marching tetrahedra.
- L'exportació del material en brut escriu la malla del material en brut mecanitzat com un sòlid tancat, també quan els seus vèrtexs són més a prop entre si que la precisió de coma flotant del fitxer STL. Abans d'escriure, uneix i comprova els vèrtexs que es fusionen al fitxer.
- Es bloqueja un avanç ràpid vertical de fresatge que travessa la peça acabada. Les memòries cau d'acabat antigues s'han de tornar a generar.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fproving-out.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fproving-out.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
