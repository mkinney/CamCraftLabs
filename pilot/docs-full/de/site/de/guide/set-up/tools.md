+++
title = "Werkzeuge und Werkzeugbibliotheken"
description = "Werkzeuge erstellen, Werkzeughalter und Werkzeugnummern festlegen und CamCraft-Werkzeugbibliotheken austauschen."
weight = 3
aliases = ["guide/tools/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

<a id="create-and-edit-a-tool"></a>

## Ein Werkzeug erstellen und bearbeiten

Öffnen Sie {{ <icon name="tools" /> }} **Tools** links im Menüband. Wählen Sie **New...**, dann **New tool…**, geben Sie dem Werkzeug einen eindeutigen Namen und wählen Sie seinen Typ aus. Geben Sie die Werte für Schneidteil, Spannut, Schaft, Werkzeughalter, Drehzahl und Vorschub ein. Wählen Sie **Add tool**, um es zu speichern.

**Tools** öffnet das separate Fenster **Tool library**, keinen angedockten Bereich. Sie können es neben dem Ansichtsfenster geöffnet lassen, während Properties ein anderes Objekt zeigt. Die alte angedockte Registerkarte der Werkzeugbibliothek gibt es nicht mehr. **View > Tool library…** öffnet das Fenster ebenfalls. Wählen Sie unter **Cutting tools** die Option **Document** für die Werkzeuge des Auftrags oder **Catalog** für integrierte Werkzeuge. Die Filter für Werkzeugtyp und Name gelten für beide Quellen. **My library** zeigt Ihre eigenen Werkzeugkomponenten (siehe [Werkzeugkomponenten und Zusammenbauten](#tool-components-and-stacks)).

Das Fenster hat auf jeder Seite eine Kopfzeile und eine Fußzeile. Die Kopfzeile enthält den Weg zurück, den Namen der Seite und die Registerkarten **Cutting tools** und **Holders**. Die Fußzeile zeigt einen Hinweis und die Schaltflächen der Seite: **Close** bei einer Liste oder **Duplicate**, **More**, **Revert** und **Apply** bei einem geöffneten Werkzeug. Ein neues Werkzeug hat dort **Cancel** und **Add tool**.

**Duplicate** ist deaktiviert, solange der Editor einen Entwurf enthält, den Sie noch nicht übernommen haben: die Werkzeugfelder, eine Auswahl des Werkzeughalters oder eine Kontur eines benutzerdefinierten Werkzeughalters, einen importierten oder neu platzierten Körper oder einen Komponentenstapel, der vom gespeicherten abweicht. Der Hinweistext beim Überfahren mit der Maus nennt jeden Entwurf mit nicht übernommenen Änderungen. **Apply** übernimmt alle. Ein Klick auf die deaktivierte Schaltfläche bewirkt nichts und behält den Entwurf. Nachdem Sie den Entwurf übernommen haben, funktioniert Duplicate wieder. **Export…** und **Save to My tools** unter **More** warten aus demselben Grund: Sie schreiben das gespeicherte Werkzeug, nicht die Werte, die Sie eingegeben haben.

Die Werkzeugliste hat eine Kopfzeile mit einem Suchfeld, **Search tools**. Die Suche liest Name, Typ, Durchmesser, Werkzeughalter, Werkzeugnummer, Teilenummer und Hersteller. Die Kopfzeile zeigt "N of M tools" (N von M Werkzeugen). Die Leiste links zeigt jede Werkzeugkategorie. Die Liste hat eine Spalte **Recipes** und eine Spalte **in document**.

Klicken Sie auf einen Spaltenkopf, um die Liste zu sortieren: Der erste Klick sortiert von A bis Z, der nächste von Z bis A, und der dritte kehrt zur aufgeführten Reihenfolge zurück. Die Spaltenköpfe von **T** bis **Recipes** sortieren; die Spalten mit der Zeichnung und den Markierungen nicht. Die Sortierung ändert nur die Ansicht: Sie ändert kein Werkzeug und fügt Undo nichts hinzu.

In der Document-Liste gibt die Spalte **Holder** an, welchen Werkzeughalter ein Werkzeug hat:

| Werkzeughalter | Das Werkzeug hat | Werkzeuglänge |
|---|---|---|
| Einen Namen, zum Beispiel "BT40 ER32 x 115" | einen Werkzeughalter aus der Bibliothek | die Länge des Werkzeughalters ab der Bezugslinie der Arbeitsspindel plus die Auskraglänge |
| **Drawn** | ein gezeichnetes Werkzeughalterprofil | **Unknown** |
| **Body** und ein Dateiname | einen importierten Körper | **Unknown** oder ein Strich bei einem Körper für die Drehmaschine |
| **Assembly** | einen Bauteilstapel | ein Strich: Öffnen Sie das Werkzeug, um seinen Stapel zu sehen |
| **No holder** | keinen Werkzeughalter | ein Strich |

Ein gezeichnetes Profil und ein importierter Körper geben keine Bezugslänge des Werkzeughalters an, und CamCraft errät auch keine aus der Kontur. Zeigen Sie auf die Holder-Zelle, um zu sehen, was die Kollisionsprüfungen verwenden. Bei einem Werkzeug zum Fräsen mit **No holder** verwenden sie den Werkzeughalterzylinder aus der Bemaßung des Werkzeugs, und der Text gibt dessen Größe an.

Um in diesem Fenster ein Werkzeug des Dokuments zu ändern, wählen Sie es in der Liste Document aus und wählen **Edit...**. Das Werkzeug belegt das ganze Fenster, mit seiner Zeichnung neben den Feldern; **‹ List** führt zur Liste zurück. Die Felder stehen in den Abschnitten **Tool**, **Geometry**, **Holder**, **Cutting data** und **Details** (die Werkstoffgruppe und die Katalogangaben). Ändern Sie die Felder und wählen Sie **Apply**: Die Zahlen, der Werkzeughalter und der Name sind ein Rückgängig-Schritt. Wird einer davon abgelehnt, wird nichts gespeichert, und jeder eingegebene Wert bleibt erhalten. Wenn Sie das Werkzeug über **‹ List**, eine andere Seite oder **Close** verlassen, werden Ihre Änderungen ebenfalls übernommen. **Revert** verwirft sie. Das Fenster führt seinen eigenen Entwurf; Eingaben dort überschreiben nicht einen separaten Entwurf in Properties. Die Auswahl eines Werkzeugs im Fenster ändert nicht, worauf sich Properties bezieht.

Ein geöffnetes Werkzeug zeigt den Namen, die Werkzeugnummer, die Schneidenzahl, den Helixwinkel, den Werkstoff des Werkzeugs und die Zentrumsschneide. Es zeigt auch die Auskraglänge und die Werkzeuglänge, die sich daraus ergibt. Eine Prüfung des Spannbereichs meldet Ihnen, wenn der Schaft außerhalb des Spannbereichs des Werkzeughalters liegt. Die Auskraglänge folgt der Länge des Werkzeugs außerhalb des Werkzeughalters (Spannut und Schaft zusammen), bis Sie Ihr eigenes Maß eingeben. Sie kann nie länger als diese Länge sein: Die Seite weist darauf hin, wenn ein kürzeres Werkzeug sie verringert. Die Standardansicht ist eine Seitenzeichnung des Werkzeugs im Maßstab.

Wenn Sie auf einer Maschine mit reservierten Werkzeugplätzen ein Werkzeug hinzufügen, zeigt das Fenster dieselbe nächste Werkzeugnummer, die **Add tool** vergibt. Bei einer Maschine, deren Plätze für den Messtaster alle belegt sind, erhalten Sie eine Ablehnung, die angibt, was zu tun ist. Liegt die Drehzahl des Werkzeugs außerhalb des Bereichs der Arbeitsspindel der montierten Maschine, warnen das Fenster und das MCP-Werkzeug `add_tool` sofort. Die Maschinenprüfung nennt die Abhilfe: Ändern Sie die Drehzahl des Werkzeugs oder übernehmen Sie Schnittdaten.

Sie können weiterhin ein Werkzeug des Dokuments im Browser auswählen, um seine Einstellungen in Properties zu bearbeiten. **Edit tool shape** öffnet das vorhandene Formfenster; zeigt Properties ein anderes Werkzeug, wechselt es zuerst zu diesem Werkzeug, damit Sie dessen Form bearbeiten können. Änderungen und Importe werden in den Undo-Verlauf aufgenommen. Eine Änderung der Geometrie kann die Arbeitsgänge, die das Werkzeug verwenden, veralten lassen. Erzeugen Sie diese Arbeitsgänge vor der Ausgabe durch den Postprozessor neu.

Die Quelle **Catalog** im Fenster Tool library bietet integrierte Werkzeuge an. Wählen Sie **Add** neben einem verfügbaren Eintrag, um ihn in das Dokument zu kopieren. Die Kopie kann dann bearbeitet werden. Der Abschnitt **Details** des Editors speichert die Werkstoffgruppe, die Teilenummer, den Hersteller, die Beschichtung und Notizen; der Helixwinkel steht im Abschnitt **Geometry**. Sie werden zusammen mit dem Werkzeug in einem Projekt und in einer Bibliothek mitgeführt. Der Import ordnet Werkzeuge nach dem Namen zu, nicht nach der Teilenummer.

Ein Gewindebohrer speichert seine Schneidrichtung. Der Editor für Gewindebohrer hat ein Kontrollkästchen **Left-hand tap**. Der Hinweis in der Zeile besagt, dass ein Postprozessor, der `leftHandTapping` nicht deklariert, diesen Gewindebohrer bei der Ausgabe ablehnt. Ältere Werkzeuge sind rechtsschneidend. Der Haas-Postprozessor gibt das starre Gewindebohren mit einem linksschneidenden Gewindebohrer als G74 unter M04 aus. Jeder andere integrierte Postprozessor schreibt keinen Bearbeitungszyklus für das Linksgewindebohren; deshalb lehnt CamCraft bei ihm einen linksschneidenden Gewindebohrer bei der Ausgabe ab, bevor eine NC-Datei geschrieben wird. Die Meldung nennt den Arbeitsgang: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. Die Ausgabe für Rechtsgewinde ist unverändert. Die Schneidrichtung wird zusammen mit dem Werkzeug in Projekten, Werkzeugbibliotheken und beim Undo mitgeführt.

Auch ein Fräswerkzeug speichert seine Schneidrichtung. Jede Werkzeugart, die eine Arbeitsspindel dreht, hat eine Zeile **Left-hand cutter (M4)**. Bei einem linksschneidenden Werkzeug gibt der Postprozessor `M4` aus. Ein Postprozessor, der die Arbeitsspindel nicht umkehren kann, lehnt ein linksschneidendes Werkzeug beim Anlegen und bei der Ausgabe ab und nennt es dabei beim Namen. Eine Änderung der Schneidrichtung lässt die Arbeitsgänge, die das Werkzeug verwenden, veralten. Ein Projekt mit einem linksschneidenden Werkzeug benötigt die Projektdateiversion 83 oder höher.

Wählen Sie **Edit tool shape**, um `Tool shape: <name>` zu öffnen. Zuerst kommt die Werkzeughalterbibliothek, danach folgen die Registerkarten **Body** und **Profile**. Körperimporte und gezeichnete Profile werden dort bearbeitet; Properties behält die Einstellungen des Werkzeugs. **Close** schließt das Formfenster und behält das Werkzeug.

Die Seitenvorschau zeichnet die Werkzeughalterabschnitte, die die Kollisionsprüfung verwendet. Bei einem Standard-Werkzeughalter der Maschine, den Sie nicht geändert haben, enthält sie den vorsichtig bemessenen Parameterzylinder als Untergrenze, die die Prüfungen verwenden. Die 3D-Ansicht des Körpers erscheint, während eine Pick-Schaltfläche zum Wählen einer Spitze oder Achse aktiviert ist.

Die 3D-Vorschau des Fensters Tool library zeichnet wendelförmige Spannuten an jedem Werkzeug mit einem schneidenden Teil: an Schaft-, Kugel- und Torusfräsern, am Kegelfräser (Fasenfräser), an Passfedernut-, T-Nut-, Schwalbenschwanz- und Lollipop-Fräsern, am Formfräser, an den Gewindefräsern, am Spiralbohrer und am Gewindebohrer. Die Schneidenzahl und der Helixwinkel stammen vom Werkzeug. Drehwerkzeuge, der Messtaster, die Elektrode sowie die Strahl- und Drahtwerkzeuge behalten ein einfaches Rotationsmodell. Die Spannuten sind nur eine Darstellung: Die Prüfungen auf Kollision und Konturverletzung, die Verify-Prüfungen, die Simulation und die Werkzeugbahnen behalten den vollen Rotationshüllkörper des Werkzeugs bei. Ein Theme färbt den Werkzeughalter, den Schaft und die Spannuten über die Schlüssel `tool_model_holder`, `tool_model_shank` und `tool_model_flute`.

Eine **Waterjet nozzle** ist eine Werkzeugart für Wasserstrahlmaschinen (siehe [Maschinentypen](@/guide/check-and-post/machines.md)).

**T-Nut-, Passfedernut- und Schwalbenschwanzfräser** erzeugen eine Hinterschneidung, mit einem Arbeitsgang [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut). Der Durchmesser ist der des Kopfes, die Span-Nutlänge ist die Höhe des Kopfes, und Schaftdurchmesser und Schaftlänge sind die des Halses. Ein Schwalbenschwanzfräser hat außerdem einen **Flank angle**, den Winkel zwischen seiner unteren Fläche und seiner Flanke, und einen **Corner radius**, den Radius seiner Spitzenecke. Der Kopf ist am Äquator dieser Ecke am breitesten, einen Eckenradius über der Spitze; ein Eckenradius von 0 ist eine scharfe Ecke. Die Geometrie der Hinterschneidung, die Prüfungen auf Konturverletzung und die Rohteilsimulation lesen den Eckenradius, und der Werkzeugeditor zeigt ihn an.

Ein **Lollipop cutter** hat einen Kugelkopf auf einem schmaleren Hals. Der Durchmesser ist der der Kugel. Die Span-Nutlänge gibt an, wo der Hals die Kugel verlässt, nicht die Höhe der Kugel: Die Kugel reicht bis einen Durchmesser über die Spitze. Eine 10 mm große Kugel mit einem 4 mm dicken Hals lässt eine Span-Nutlänge von 5 mm bis etwa 9.583 mm zu; eine Span-Nutlänge von 10 mm wird abgelehnt. Schaftdurchmesser und Schaftlänge sind die des Halses, und das angegebene Werkzeug muss die ganze Kugel enthalten. Die Prüfungen auf Konturverletzung und die Rohteilsimulation bewerten die ganze Kugel.

**Centre cutting** gibt an, ob das Werkzeug in das Material eintauchen kann. Stellen Sie dies nach der Spezifikation des realen Werkzeugs ein. Werkzeuge zum Drehen haben außerdem Einstellungen für die Orientierung oder die angetastete Ecke. Diese beschreiben den an der Maschine angetasteten Punkt; siehe [Drehen](@/guide/operations/operations-turning.md).

### Drehwerkzeuge aus dem Katalog

Die fünf Drehwerkzeuge des integrierten Katalogs (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` und `TD-1732-60`) geben Hartmetall als Werkstoff des Werkzeugs an, sodass die Schnittdatenvorschläge für sie Ergebnisse liefern. `TN-1600-0R8` beginnt mit 2500 rpm, was innerhalb der Drehzahlgrenze der Arbeitsspindel der Tormach 15L Slant-PRO liegt, sodass der Postprozessor einen ersten Arbeitsgang zum Plandrehen auf dieser Maschine ausgibt.

## Schnittdaten für Holz und Kunststoffe

Öffnen Sie auf der Registerkarte **Feeds** eines Arbeitsgangs **Cutting data** und wählen Sie **Workpiece material**. Zur Auswahl stehen unter anderem **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** und **HDPE**. Die Liste enthält auch das Metall **Copper (C11000)** mit eigenen Zeilen für Schnittdaten. Geben Sie auch **Tool material** und **Flutes** des Werkzeugs an. Der Vorschlag zeigt Schnittgeschwindigkeit, Zahnvorschub, Drehzahl der Arbeitsspindel in rpm und Vorschub. **Apply suggestion** schreibt die Drehzahl der Arbeitsspindel und den Vorschub als eine rückgängig zu machende Änderung; übernehmen oder verwerfen Sie zuerst alle anderen Änderungen auf der Seite des Arbeitsgangs.

Wählen Sie zum Beispiel für eine Tasche in Sperrholz mit einem Hartmetall-Schaftfräser Plywood, Carbide und die tatsächliche Anzahl der Spannuten des Fräsers. Lesen Sie vor dem Anwenden die vorgeschlagene Drehzahl, den Vorschub und etwaige Hinweise zu Maschinengrenzen. Die Werkstofftabellen für Oberfräsen wählen den Zahnvorschub anhand des Fräserdurchmessers. Eine Grenze der Arbeitsspindel ändert die vorgeschlagene Drehzahl und berechnet den Vorschub bei dieser Drehzahl neu, damit der Zahnvorschub erhalten bleibt; die Anzeige weist darauf hin, wenn dies geschieht. Dies sind Startvorschläge: Prüfen Sie sie anhand der Angaben zum Fräser und zur Maschine.

Fehlen der Werkstoff, der Werkzeugwerkstoff oder die Anzahl der Spannuten, erscheint **No suggestion** mit der Begründung. Geben Sie die genannte Angabe ein; CamCraft errät sie nicht. Die Gruppe **Cutting data** des Werkzeugeditors hat außerdem **Add material row**, um für jeden Werkstoff eine eigene Drehzahl und einen eigenen Vorschub zu speichern. **Apply** speichert diese Zeilen. Ein doppelt vorhandener Werkstoff oder eine nicht positive Drehzahl oder ein nicht positiver Vorschub wird unter Nennung des Werkzeugnamens abgelehnt. Die Zeilen und die Werkstoffauswahl werden mit dem Projekt mitgeführt.

## Rezepte

Im Fenster der Werkzeugbibliothek enthält der Abschnitt **Cutting data** eines geöffneten Werkzeugs ein Rezept für jeden Werkstoff. Ein Rezept besteht aus der Spindeldrehzahl und dem Vorschub des Werkzeugs für diesen Werkstoff. Der Abschnitt erklärt dies oben. Die Zeile des Rohteilwerkstoffs hat einen Stern. Jede Zeile zeigt außerdem die Schnittgeschwindigkeit und den Zahnvorschub, die sich aus ihrer Drehzahl und ihrem Vorschub ergeben.

- **Add material…** fügt eine Zeile für einen Werkstoff hinzu, für den das Werkzeug noch keine Zeile hat.
- **Suggest feeds and speeds** füllt eine Zeile aus den Schnittdatentabellen; dabei werden Vorschübe und Drehzahlen vorgeschlagen.
- **Copy recipes from tool…** kopiert die Zeilen eines anderen Werkzeugs.

Wählen Sie **Apply**, um die Zeilen zu behalten. Prüfen Sie jeden vorgeschlagenen Wert anhand der Angaben zum Fräser und zur Maschine.

<a id="holders-and-profiles"></a>

## Werkzeughalter und Profile

Ein Werkzeug zum Fräsen ohne eigenen Körper verwendet den Werkzeughalter-Zylinder, der durch seinen Durchmesser und seine Länge angegeben ist. Die Registerkarte **Profile** des Editors bietet **Draw holder** und **Draw cutter**. Ein eigenes Werkzeughalterprofil ist eine Tabelle aus axialen Positionen, Radien und optionalen Bogenradien. Wählen Sie **Apply profile**, um es zu speichern. **Draw cutter** bearbeitet den Umriss von Fräser, Hals und Schaft; wählen Sie **Apply cutter**, um diesen Umriss zu speichern.

Die **Holder library** unter dem Werkzeughalterprofil bietet integrierte BT30-, BT40-, CAT40-, Tormach-TTS- und Zylinderschaft-Werkzeughalter. Wählen Sie **Library holder**, legen Sie die Messlänge des Werkzeughalters und die Auskraglänge fest und wählen Sie **Apply holder**. Die Messlänge reicht von der Messlinie der Arbeitsspindel bis zur Nase des Werkzeughalters. Die Auskraglänge reicht von der Werkzeugspitze bis zur Nase des Werkzeughalters. Die Auswahl prüft, ob der Werkzeugschaft in die gewählte Spannung passt. Das Werkzeug speichert den angewendeten Werkzeughalter unter seinem Bibliotheksnamen, und Properties zeigt den Werkzeughalterdurchmesser und die Länge dieses Eintrags. Die Profiltabelle zeigt seinen Umriss. Wenn Sie einen Punkt bearbeiten und **Apply profile** wählen, wird der Werkzeughalter zu einem eigenen Profil.

Der Bibliotheks-Werkzeughalter ist ein Verweis: Sein Eintragsname, die Messlänge des Werkzeughalters und die Auskraglänge werden mit dem Werkzeug mitgeführt. Ein korrigierter Bibliothekseintrag wirkt sich daher auf die Werkzeuge aus, die ihn nennen. Ein unbekannter Eintrag oder eine ungültige Passung wird unter Nennung des Namens abgelehnt; CamCraft setzt keinen anderen Werkzeughalter ein. Wird ein unveränderter Umriss angewendet, bleibt der Verweis erhalten. Wird ein Punkt bearbeitet, wird daraus ein eigenes Profil.

**Inkompatible Dateiänderung:** Werkzeughalter-Verweise erfordern das Projektformat in Version 70 oder höher und `.camtools` in Version 4 oder höher. Ältere Programmstände, die nur Projektversion 69 oder Werkzeugbibliotheksversion 3 unterstützen, lehnen diese neueren Dateien ab. Eine ältere gezeichnete Kopie wird als eigenes Profil mit demselben Umriss geladen. Ein älterer Werkzeughalter-Zylinder behält seine eigenen Abmessungen; keines von beiden wird stillschweigend in einen Bibliotheksverweis umgewandelt.

Die Werkzeughalterbibliothek hat jetzt mehr Kegel und Werkzeughalter:

- Werkzeugaufnahmen HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 und ISO30 für Oberfräsen, jeweils mit ER-Spannzangenfuttern und Weldon-Aufnahmen mit seitlicher Klemmschraube. Jeder HSK-Kegel ist auch eine Aufnahme an der Arbeitsspindel, die eine Maschinendatei nennen kann.
- BT50- und CAT50-Werkzeughalter mit ER- und Weldon-Nasen.
- SK50-Werkzeughalter (ER16 bis ER50, Weldon) sowie ER50-Spannzangenfutter an den Kegeln BT40, CAT40, SK40, BT50, CAT50 und SK50.
- Schrumpffutter nach DIN 69882-8 an jedem Kegel außer TTS, HSK-A125 und HSK-E25. Die Auswahl fasst sie zu jeweils einem Eintrag "<taper> Shrink" zusammen, zum Beispiel "HSK-A100 Shrink".
- Hydraulik-Dehnspannfutter an HSK-A63 für Bohrungen von 6 bis 32 mm. Die Auswahl zeigt eine Zeile, "HSK-A63 Hydraulic". Der Körper wird als ein gerader Zylinder gezeichnet, der breiter als das reale Spannfutter ist, sodass die Prüfung auf der sicheren Seite liegt.
- Integrierte ER-Spannzangen von ER11 bis ER40. Ein integriertes ER-Spannfutter, eine Spannzange und ein integriertes Vollwerkzeug (einteilig, ohne Wendeschneidplatten) bilden einen Werkzeugaufbau.

Die Registerkarte **Holders** des Fensters der Werkzeugbibliothek öffnet die Seite **Holders**. Ihr Suchfeld, **Search taper, clamp, size or name**, durchsucht den Kegel, die Spannung, eine Größe und den Namen. Die Bibliotheks-Werkzeughalter stehen in je einem aufklappbaren Abschnitt pro Kegel; Ihre eigenen Werkzeughalter stehen in einer eigenen Liste. Klicken Sie auf einen Werkzeughalter oder drücken Sie auf der fokussierten Zeile die Eingabetaste oder die Leertaste, um seine Daten und die Werkzeuge zu sehen, die ihn verwenden. Ein integrierter Werkzeughalter kann nicht bearbeitet werden. Wählen Sie **Copy as user holder**, um einen Werkzeughalter zu erstellen, den Sie bearbeiten können. Ein Benutzer-Werkzeughalter wird in einem Formular geöffnet: Kegel, Spannung, Spannbereich, Messlänge des Werkzeughalters und Durchmesser. Eine Zeichnung zeigt die Spindelnase und den Schaftbereich. **Apply** aktualisiert in einem einzigen Rückgängig-Schritt jedes Werkzeug, das den Werkzeughalter verwendet. CamCraft lehnt eine Änderung ab, die die Passung eines Werkzeugs aufhebt, und nennt das Werkzeug.

Im Formular ist **Body diameter** der breiteste Stahl des Körpers unterhalb des Flansches. Nur bei einem Schrumpffutter-Werkzeughalter wird dieser Wert bearbeitet: Ein ER- oder Weldon-Körper ist so breit wie seine Nase, bearbeiten Sie dort also **Nose diameter**. **Largest diameter** ist schreibgeschützt und zeigt den Wert der Zeichnung: den Flansch oder den Körper, je nachdem, was breiter ist. Ein Schrumpffutter-Werkzeughalter, dessen Körper vom Flansch verdeckt wird, kann nicht mit einem Körper wieder eingelesen werden, der kleiner als sein Stahl ist: Das Formular und das MCP-Werkzeug `edit_user_holder` lehnen ihn ab und nennen ihn beim Namen, oder der Werkzeughalter wird im Komponenteneditor geöffnet.

**Export…** schreibt die Benutzer-Werkzeughalter des Dokuments in eine Werkzeughalterdatei (`.camcomponents`). **Import…** liest eine solche Datei und fügt ihre Werkzeughalter in einem einzigen Rückgängig-Schritt als Benutzer-Werkzeughalter des Dokuments hinzu. Die MCP-Werkzeuge `export_holders` und `import_holders` tun dasselbe.

Das Formular eines Benutzer-Werkzeughalters kann den Umriss auch Punkt für Punkt bearbeiten. **Edit outline…** öffnet das Raster **Outline points**: eine Zeile für jeden Punkt mit seiner **Height** und **Radius** in mm sowie einem Papierkorb zum Entfernen. **Add point** fügt eine Zeile hinzu, und **Cancel outline** verwirft die Bearbeitung. Jede Zelle nimmt eine Länge von 0 bis 1000 mm an; ein Wert, der keine Länge ist oder außerhalb dieses Bereichs liegt, wird unter Nennung des Zellennamens abgelehnt (zum Beispiel "Point 3 radius must be from 0 to 1000 mm") und ändert nichts. Die zwei Punkte auf der Achse sowie jeder Punkt, nach dessen Entfernen weniger als drei übrig blieben, haben keinen Papierkorb. **Apply outline** übernimmt auch einen Wert, den Sie noch eingeben; dies ist ein einziger Rückgängig-Schritt und aktualisiert jedes Werkzeug, das den Werkzeughalter verwendet. **Import model (STEP)…** übernimmt den Umriss aus einer `.step`- oder `.stp`-Datei. Bei einem Werkzeughalter, der spannt (eine ER-Spannzange, eine Weldon-Bohrung oder eine Schrumpfbohrung), muss der Umriss den Werkzeughalter von der Nasenfläche bis zur Messlinie abdecken, und über diese Strecke muss sein Radius größer sein als der Radius des größten Schafts, den der Werkzeughalter spannt. Ein Umriss oder STEP-Körper, der innerhalb der Bohrung liegt, die er spannt, wird unter Nennung des Namens mit der Höhe und dem Radius abgelehnt, und nichts wird angewendet. Beide Schaltflächen sind deaktiviert, solange die Felder nicht angewendete Änderungen enthalten.

Prüfen Sie die Abmessungen anhand der realen Baugruppe. Ein Bibliothekseintrag misst nicht den an Ihrer Maschine eingebauten Werkzeughalter.

<a id="imported-and-modular-tool-bodies"></a>

## Importierte und modulare Werkzeugkörper

Fügen Sie das Werkzeug hinzu, bevor Sie einen Körper importieren. Wählen Sie unter **Body** **Import body…** und wählen Sie ein STEP-, STL- oder OBJ-Modell eines Werkzeughalters oder einer Baugruppe aus. Legen Sie für ein Werkzeug in der Arbeitsspindel **Tool axis (model direction, tip to spindle)** und **Tip offset (model origin above the tip)** fest. **Pick tip** und **Pick axis** können diese aus der Vorschau setzen. Wählen Sie **Apply body**, um die Platzierung zu speichern. Drehen, Zoomen und Auswählen ändern bis zum Anwenden nur die Vorschau.

Ein Werkzeughalter zum Drehen verwendet die radiale Richtung und die Richtung der Hauptspindel sowie einen Spitzenpunkt im Koordinatensystem der Drehbearbeitung. Bei einer Bohrstange kann das Koordinatensystem ihres Körpers gewählt werden. Prüfen Sie die Vorschau und etwaige Einstellungen der Schneidplattenzone, bevor Sie den Körper anwenden.

Ein importierter Körper kann mehrere modulare Teilstücke enthalten. Der Abschnitt **Assembly** listet jedes Teilstück und seine benannten Koordinatensysteme auf. Wählen Sie **Attach piece…**, um einen STEP-, STL- oder OBJ-Adapter oder eine Spanneinheit hinzuzufügen. Leere Felder **Target CSYS** und **Piece CSYS** fordern eine automatische Verknüpfung zwischen einem eindeutigen Paar aus `MCS` und `CSW` nach ISO 13399 an. Um eine mehrdeutige Verknüpfung aufzulösen, wählen Sie **Target piece** und geben Sie die beiden Namen der Koordinatensysteme ein. Die Liste der Teilstücke verwendet Indizes, die bei null beginnen. **Remove** entfernt ein Teilstück als Änderung, die rückgängig gemacht werden kann; das letzte Teilstück kann damit nicht entfernt werden.

STL und OBJ enthalten keine benannten STEP-Koordinatensysteme. Wenn der automatische Zusammenbau der Baugruppe keine geeigneten Koordinatensysteme findet, verwenden Sie geeignete benannte STEP-Modelle oder die expliziten Platzierungsoptionen, die über [MCP](@/guide/automate/mcp.md) verfügbar sind. CamCraft lehnt fehlende oder mehrdeutige Verknüpfungen ab, anstatt zu raten. Der zusammengesetzte Körper wird mit dem Projekt und der Werkzeugbibliothek gespeichert.

**Clear body** entfernt einen übernommenen Körper. Ein Werkzeug zum Fräsen verwendet dann wieder seinen Werkzeughalter-Zylinder. Ein Werkzeug zum Drehen ohne Körper hat keinen geprüften Werkzeughalter. Lesen Sie die Warnungen des Arbeitsgangs und die [Ablehnungen](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Werkzeugkomponenten und Stapel

Ein Werkzeug kann aus Komponenten aufgebaut werden: zum Beispiel aus einem Werkzeughalter, einer Spannzange und einem Fräserkörper oder aus einem Drehmaschinen-Werkzeughalter und einer Wendeschneidplatte. Die Liste der Komponenten, aus denen ein Werkzeug aufgebaut ist, ist sein Komponentenstapel. Das Dokument enthält eine Tabelle gemeinsam genutzter Komponenten. Eine Änderung an einer Komponente aktualisiert in einem einzigen Rückgängig-Schritt jedes Werkzeug, das sie verwendet, und die Arbeitsgänge dieser Werkzeuge werden Stale. CamCraft lehnt das Löschen einer Komponente, die ein Werkzeug verwendet, und einen Stapel, dessen Teile nicht zusammenpassen, ab und nennt dabei das Betroffene beim Namen.

CamCraft liest Wendeschneidplatten-Codes nach ISO 1832 und Werkzeughalter-Codes nach ISO 5608. Es prüft, ob eine Wendeschneidplatte in den Sitz eines Werkzeughalters passt und ob ein Schaft in eine Kupplung passt. Jede Unstimmigkeit hat eine benannte Ursache.

Im Fenster Werkzeugbibliothek:

- Die Registerkarte **Tool** zeigt den **Component stack** des Werkzeugs. **Apply stack** übernimmt ihn als einen Rückgängig-Schritt. **Detach to standalone tool** behält das Werkzeug ohne seine Verknüpfungen zu den Komponenten.
- Der Stapel zeigt die Werkzeuglänge, den Schneidendurchmesser und den Eckenradius des gesamten Stapels. **Swap** setzt in einem einzigen Rückgängig-Schritt ein passendes Teil an die Stelle eines Teils.
- Die Quelle **My library** zeigt Ihre Komponentenbibliothek und die Komponententabelle des Dokuments. **Show compatible parts** zeigt nur die Teile, die zum ausgewählten Teil passen.
- Der Komponenteneditor bearbeitet den Namen, den Wendeschneidplatten-Code und die Bezugslänge des Werkzeughalters. Sein **Apply** aktualisiert in einem einzigen Rückgängig-Schritt jedes Werkzeug, das aus dem Teil aufgebaut ist.

Planfräser und Schaftfräser mit mehreren Sitzen für Wendeschneidplatten übernehmen ihren gesamten Werkzeugdatensatz aus den Komponenten des Dokuments: Schneidenzahl, Span-Nutlänge, Zentrumsschnitt, Werkstoff des Werkzeugs und Schnittdatenzeilen. Eine Änderung an der gemeinsam genutzten Wendeschneidplatte aktualisiert jedes dieser Werkzeuge.

Eine Bohrstange in einer VDI-Hülse mit runder Bohrung oder Weldon-Bohrung ergibt ebenfalls ein Werkzeug zum Drehen. Der Stapel sitzt auf der axialen Station, die Orientierung wird aus der Ausführung (rechts oder links) des Sitzes und der Wendeschneidplatte abgeleitet, und die Stange liegt an dem Bohrungsanschlag an, den die Hülse angibt, oder steht mit ihrer angegebenen Auskraglänge heraus. Die Auskraglänge ist der Wert **Stick-out** in der Zeile der Stange: der Abstand von der Stirnfläche der Bohrung zum Schneidpunkt. Dies funktioniert auch in einer Durchgangsbohrung ohne Anschlag; ein angegebener Anschlag begrenzt dann nur, wie tief die Stange eingeschoben werden kann. Eine angegebene Auskraglänge hat Vorrang vor dem Bohrungsanschlag, und auch ein Adapter in einer Bohrung kann eine angeben. Die Werte des Stapels zeigen die Auskraglänge und ihr Verhältnis zum Durchmesser der Stange. Die Bänder für den Sicherheitsabstand werden an den Körpern des gesamten Stapels, Hülse und Stange zusammen, ermittelt, wobei sich die Stange auf ihrer angegebenen Auskraglänge befindet. Eine Auskraglänge, die 0 oder kleiner ist, die keinen Schaft in der Bohrung lässt oder die den Schaft über den Bohrungsanschlag hinausschiebt, wird mit einer Meldung abgelehnt, die sie nennt. Eine Bohrung, die nicht entlang der Achse der Hülse verläuft, ein VDI-Block und ein Stapel, in dem eine Komponente einen Drehmaschinen-Körper hat und eine andere keinen, werden mit einer Meldung abgelehnt, die das Betroffene nennt; siehe [Eine Ablehnung lesen](@/guide/reference/refusals.md).

CamCraft warnt außerdem, ohne etwas zu blockieren, wenn eine Stange oder ein Adapter in einer runden Bohrung oder Weldon-Bohrung mehr als 4 x den Schaftdurchmesser (D) herausragt oder wenn weniger als 3 x D des Schafts in der Bohrung gespannt sind. Dies sind die empfohlenen Grenzen, die CamCraft für eine Bohrstange aus Stahl angibt. Der Stapel zeigt die Warnung (zum Beispiel "overhang 4.6 x D exceeds 4 x D"), und die MCP-Antwort von `get_tool_assembly` liefert für diesen Sitz eine Liste `warnings`. Ein Schaft ohne bekannten Durchmesser erhält keine Warnung. Prüfen Sie für Ihre Stange die tatsächlichen Grenzen des Stangenherstellers.

Ein Werkzeug zum Drehen kann aus einem Drehmaschinen-Werkzeughalter oder einer Bohrstange und einer Wendeschneidplatte aufgebaut werden. Der **Component stack** bietet die Drehmaschinen-Werkzeughalter und die dazu passenden Wendeschneidplatten an. Er zeigt den Eckenradius, die Orientierung und den Inkreis. Der Stapel liefert die auf den Mittelpunkt des Eckenradius bezogene Schneidenecke, die Orientierung (1 bis 8), den Eckenradius und einen einzigen Körper für die Prüfung des Sicherheitsabstands für den gesamten Stapel. Eine Änderung an der Wendeschneidplatte aktualisiert jedes Werkzeug, das sie verwendet.

Das Projekt speichert seine Komponententabelle und den Komponentenstapel jedes Werkzeugs (Projektdateiversion 84). Ihre eigenen Komponenten befinden sich in der Komponentenbibliothek des Benutzers, `components.camcomponents`, neben den integrierten Werkzeughaltern und Startwerkzeugen. **Save to My library** fügt ihr eine Komponente hinzu. Eine Änderung in der Bibliothek gelangt nur dann in ein Projekt, wenn Sie **Sync from library** wählen; dies ist ein Rückgängig-Schritt. Das Öffnen eines Projekts übernimmt niemals von selbst eine Änderung der Bibliothek.

Die Komponentenbibliothek speichert außerdem als optionale Einträge die Angaben einer Komponente zum Werkzeug für das Fräsen und die Einsatzdaten einer Wendeschneidplatte. **Sync from library** kopiert die Werte, die der Bibliothekseintrag angibt, in das Dokument, und zwar über dieselbe Komponentenänderung und in einem einzigen Rückgängig-Schritt mit den Werkzeugen, die davon abhängen. Ein älterer Bibliothekseintrag, in dem ein Feld fehlt, behält den Wert des Dokuments bei. Die Bibliothek lehnt weiterhin einen Drehmaschinen-Körper und einen Netz-Datensatz ab.

**My library** meldet "My library is empty" und nennt den Pfad, unter dem das erste Speichern die Datei anlegt, bis diese Datei existiert. **Change location…** in dieser Zeile öffnet eine Ordnerauswahl und verschiebt **My library** in einen Ordner Ihrer Wahl; **Default location** wechselt zurück. Die Wahl bleibt nach einem Neustart erhalten. CamCraft prüft zuerst den neuen Ordner: Ein relativer Pfad, ein fehlender Ordner oder eine dort liegende Bibliotheksdatei, die sich nicht lesen lässt, wird mit "My library location not changed: ..." abgelehnt, und der alte Speicherort bleibt bestehen. Ein neuer Ordner ohne Bibliotheksdatei erhält eine Kopie Ihrer eigenen Einträge; die alte Datei wird nicht verändert.

**Body from file…** im Komponenteneditor legt den Körper einer Komponente aus einer STEP-, STL- oder OBJ-Datei fest, als einen Rückgängig-Schritt, in dem jedes aus der Komponente aufgebaute Werkzeug neu abgeleitet wird. Wählen Sie, wie der Körper geprüft wird: Spindle oder Lathe. Eine STEP-Datei bringt ihre eigenen ISO 13399-Koordinatensysteme mit; für eine STL- oder OBJ-Datei nimmt die Gruppe **Mesh body** für jedes Koordinatensystem einen Namen, einen Ursprung, eine Z-Achse und eine X-Achse auf (**Add frame**, **Remove frame**). Die Gruppe zeigt den gespeicherten Dateinamen und die Koordinatensysteme als schreibgeschützten Text. Eine Ablehnung erscheint in der Fehlerzeile des Editors mit dem Präfix "mesh body not set:". Eine manuelle Änderung des Körpers verwirft den Datensatz der Datei. In der Browser-Version ist die Schaltfläche deaktiviert, ebenso wie **Attach piece…**.

Agenten verwenden dieselben Befehle über `list_tool_components` und die anderen Werkzeuge von [MCP](@/guide/automate/mcp.md).

## Rezepte für Plasmabrenner

Ein Plasmabrenner kann Schnittdaten-Rezepte für einen Werkstoff und eine genaue Plattendicke enthalten. Ein Rezept speichert Schnittvorschub, Schnittfugenbreite und optionale Daten zum Lochstechen und zur Höhe. Projekte, Werkzeugbibliotheken und MCP-Werkzeugdefinitionen behalten diese Zeilen bei. Die Werkzeugseite behält sie bei, zeigt sie aber nicht als einfache Werkstoffzeilen an und bietet noch keinen Rezepteditor.

Das gespeicherte Rezept ändert den Arbeitsgang oder das ausgegebene NC-Programm noch nicht. Die Felder, die Validierung und die derzeitigen Grenzen finden Sie unter [Gespeicherte Brennerrezepte](@/guide/operations/operations-plasma.md#stored-torch-recipes).

## Import und Export

**Export library…** schreibt alle Werkzeuge des Dokuments in eine `.camtools`-Datei, eine Tormach PathPilot-Werkzeugtabelle im Format `.csv` oder eine Hurco WinMax-Bibliothek im Format `.TCM` (ausgewählt über den Speicherfilter oder die Dateiendung). Hat der gewählte Dateiname keine Endung, fügt CamCraft `.camtools` hinzu. Das native Format ist JSON mit `format: "camcraft-tools"`, einem Feld `version`, `units: "mm"` und einem Array `tools` aus Datensätzen der Form `{name, definition}`. Beim Schreiben wird die Version gewählt, die die gespeicherten Werkzeugdaten erfordern; eine Bibliothek mit Verweisen auf Werkzeughalter erfordert mindestens Version 4. Eine Bibliothek mit einem linksschneidenden Fräser erfordert Version 7. Version 8 enthält Werkzeugkomponenten und Werkzeugstapel. Der Import fügt die Werkzeugkomponenten im selben Rückgängig-Schritt hinzu und verwendet eine Komponente mit gleichem Inhalt wieder. Er lehnt eine abweichende Komponente mit derselben ID ab. Längen in `.camtools` bleiben Millimeter, auch wenn die Anzeige Zoll verwendet. Die Werkzeugnummern der Steuerung gehören zum Dokument und werden nicht in den Definitionen in `.camtools` gespeichert.

**Import library…** akzeptiert `.camtools`- oder `.json`-Dateien in diesem nativen Format, Tormach PathPilot-Werkzeugtabellen zum Fräsen im Format `.csv` und Hurco WinMax-Werkzeugbibliotheken im Format `.TCM`. Akzeptiert wird auch ein reines JSON-Array aus Datensätzen der Form `{name, definition}`, etwa die von MCP `get_job` aufgelisteten Werkzeuge. Die Endung `.json` allein macht eine Herstellerbibliothek nicht kompatibel. Die Bibliotheksformate von Fusion und HSMWorks werden nicht unterstützt.

Wählen Sie den Importmodus, bevor Sie die Datei öffnen:

| Modus | Wirkung |
| --- | --- |
| **Add (rename duplicates)** | Vorhandene Werkzeuge behalten. Ein identisches Werkzeug überspringen. Ein abweichendes Werkzeug mit bereits verwendetem Namen in `Name (2)` umbenennen, danach mit dem nächsten freien Suffix. |
| **Update same-named** | Werkzeuge mit übereinstimmenden Namen an Ort und Stelle aktualisieren. Ihre Nummern in der Steuerung und die Verweise der Arbeitsgänge behalten. Neue Namen hinzufügen. |
| **Replace library** | Übereinstimmende Namen aktualisieren und neue Namen hinzufügen. Werkzeuge des Dokuments entfernen, die in der Datei fehlen, sofern kein Arbeitsgang sie verwendet. |

**Import tool holders** (unter **Settings > Tools and import**; das Menü **Import…** enthält einen Link dorthin) legt fest, ob importierte Körper zusammen mit den Werkzeugen übernommen werden. Die Option ist standardmäßig aktiviert und wird als Benutzereinstellung gespeichert. Im Modus Add werden bei deaktivierter Option reine Werkzeugdatensätze hinzugefügt. Im Modus Update oder Replace bleibt bei deaktivierter Option ein im Dokument vorhandener Werkzeughalter erhalten; auch bei einer Datei ohne Körper bleibt dieser Werkzeughalter erhalten. Der beibehaltene Werkzeughalter muss zum eingehenden Werkzeug passen. Eine Änderung des importierten Körpers kann Arbeitsgänge veralten lassen.

Derselbe Abschnitt der Desktop-App enthält eine Zeile **cadmpeg program**: den vollständigen Pfad des cadmpeg-Konverters für native CAD-Dateien. Lassen Sie das Feld leer, um in PATH zu suchen. Ein Pfad muss absolut sein; ein abgelehnter Pfad wird in der Statuszeile genannt und ändert nichts. Noch wird kein natives Format darüber konvertiert.

Die gesamte Datei und der geplante Import werden vor jeder Änderung geprüft. Ein Import ist ein einziger Rückgängig-Schritt. Das Ergebnis gibt an, welche Werkzeuge hinzugefügt, umbenannt, übersprungen, aktualisiert, ersetzt oder entfernt wurden und welche Werkzeughalter hinzugekommen sind. Siehe [CLI](@/guide/automate/cli.md) und [MCP](@/guide/automate/mcp.md) für den Austausch ohne grafische Oberfläche.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Werkzeugtabellen der Maschine (Tormach PathPilot und Hurco WinMax)

CamCraft importiert und exportiert Werkzeugtabellen der Steuerung, sodass die Werkzeugnummern und Durchmesser in Ihrem Job mit Ihrer Maschine oder Ihrem Simulator übereinstimmen, ohne dass Sie jede Zeile neu eingeben müssen.

### Tormach PathPilot (.csv)

**Werkzeuge von PathPilot nach CamCraft übernehmen:**

1. Öffnen Sie an der PathPilot-Steuerung (oder im PathPilot Hub) die Registerkarte **Offsets** und wählen Sie **Export**.
2. Geben Sie einen Dateinamen ein und speichern Sie die `.csv`-Datei. An einer Maschine kopieren Sie die Datei über die Registerkarte **File** auf ein USB-Laufwerk.
3. Stimmen Sie in CamCraft die Dokumenteinheiten (**mm** oder **Inches**) auf die Einheiten Ihrer PathPilot-Maschine ab (oder übergeben Sie `"units"` in MCP-/Skriptaufrufen).
4. Öffnen Sie **Tool library**, wählen Sie einen Importmodus (verwenden Sie **Replace library**, wenn Sie einen vorhandenen Werkzeugsatz ersetzen, der dieselben `T`-Nummern verwendet), und wählen Sie **Import library…**, um die `.csv`-Datei auszuwählen.

CamCraft liest aus jeder ausgefüllten Zeile die Werkzeugnummer (1–1000), den Durchmesser, die Beschreibung und optionale Kennungen (`R:` Eckenradius, `loc:` Span-Nutlänge, `<n>FL` Anzahl der Spannuten, Werkstoff und Tormach-Nummer `[part]`). Es übernimmt die PathPilot-Spalte `Description` als Werkzeugnamen und überspringt leere Werkzeugplätze. Die PathPilot-Werte `Z offset` sind Platzhalter der Maschine und werden nicht als Auskraglänge des Werkzeugs behandelt; negative Werte bei `Max RPM` (etwa `-2.0` bei einem Messtaster) sind Markierungen, keine Spindeldrehzahlen. Ergänzen Sie in CamCraft fehlende Felder wie Schneidenzahl, Span-Nutlänge, Drehzahlen/Vorschübe und die Geometrie des Werkzeughalters, bevor Sie Werkzeugbahnen erzeugen.

**CamCraft-Werkzeuge an den PathPilot Hub oder die Maschine senden:**

1. Weisen Sie jedem Werkzeug die Steuerungsnummer zu, die der Postprozessor ausgeben soll (`1`–`1000`). Bei der Ausgabe durch den Postprozessor schreibt CamCraft diese Werkzeugnummern der Steuerung als `T<n>` (und `H<n>` als Werkzeuglängenkorrekturen).
2. Wählen Sie in **Tool library** den Befehl **Export library…** und speichern Sie mit der Erweiterung `.csv` (mit den Dokumenteinheiten, die zum Profil Ihrer PathPilot-Maschine oder Ihres Hubs passen). CamCraft schreibt die erforderliche Kopfzeile `Mill Tool Table` und die Spalten `Tool number,Description,Z offset,Diameter,...` mit auf null gesetzten Werkzeugkorrekturen.
3. Öffnen Sie in PathPilot oder im PathPilot Hub die Registerkarte **Offsets**, wählen Sie **Import** und wählen Sie die exportierte `.csv`-Datei aus, damit der Simulator oder die Maschine dieselben Werkzeugnummern und Durchmesser enthält wie Ihr vom Postprozessor ausgegebenes `.nc`-Programm. Vor dem Zerspanen müssen Sie die Werkzeuge ankratzen oder die Z-Werkzeugkorrekturen an der Steuerung eingeben.

### Hurco WinMax (.TCM)

**Import library…** liest auch XML-Werkzeugbibliotheken `.TCM` von Hurco WinMax und übernimmt dabei Werkzeugnummern, Namen, Durchmesser, Anzahl der Spannuten, Span-Nutlängen/Werkzeuglängen, Winkel, Spitzenradien, Gewindesteigungen, Herstellernamen und `AbsoluteGaugeLength` (als Bezugslänge (Gauge Length) des Werkzeughalters). Die Hurco-Codes `ToolType` werden streng den CamCraft-Werkzeugarten zugeordnet; jeder WinMax-Werkzeugtyp, für den CamCraft keine passende Art hat (etwa Scheibennutfräser, Schwalbenschwanzfräser, Fräser für die Eckenrundung oder Rückwärtssenker), wird nicht erraten, sondern unter Nennung seines Namens abgelehnt.

**Export library…** mit der Erweiterung `.TCM` schreibt UTF-8-XML mit BOM und CRLF-Zeilenenden, das nur die von CamCraft verwalteten Felder zur Werkzeuggeometrie enthält. Zustandsdaten der CNC-Steuerung (`UsedTime`, `Flags`, `GeometryFlags` und die Versatzindizes des Messtasters) werden weggelassen, sodass der Import in WinMax weder Werkzeugstandzeiten noch Messtasterdaten zurücksetzt. Ob eine CNC-Steuerung mit WinMax 9.01 exportierte unvollständige `.TCM`-Dateien annimmt, muss noch an der Maschine überprüft werden.

Was die Datei als `AbsoluteGaugeLength` angibt, hängt vom Werkzeughalter des Werkzeugs ab:

| Werkzeughalter | `AbsoluteGaugeLength` |
| --- | --- |
| Kein Körper für den Werkzeughalter | Die Werkzeughalterlänge, wie beim Werkzeug eingetragen |
| Werkzeughalter aus der Bibliothek (ausgewählt oder Standard der Maschine) | Die Werkzeuglänge (Gauge Length) aus der Bibliothek |
| Körper eines Werkzeughalters zum Drehen (eine Bohrstange) | Die Werkzeughalterlänge, wie beim Werkzeug eingetragen |
| Gezeichnetes Werkzeughalterprofil, importierter Werkzeughalterkörper, Komponentenstapel | Keine Datei: Der Export lehnt das Werkzeug ab |

Ein gezeichneter oder importierter Werkzeughalter oder ein Komponentenstapel gibt keine Werkzeuglänge an, und was eine WinMax-CNC-Steuerung mit einem Werkzeug macht, dem das Element fehlt, ist nicht bekannt. Der Export lehnt ein solches Werkzeug ab, nennt es beim Namen und schreibt keine Datei. Exportieren Sie es nach `.camtools`; dieses Format behält den Werkzeughalter vollständig.

Der Export lehnt auch ein Werkzeug ab, dessen Werkzeughalterdurchmesser die Datei nicht abbilden kann: Beim Import erhält ein Werkzeug mit einer Werkzeuglänge (Gauge Length) einen Werkzeughalter mit dem doppelten Schaftdurchmesser, mindestens 20 mm. Ein breiterer Werkzeughalter, etwa einer aus der Bibliothek, wird unter Nennung seines Namens abgelehnt; verwenden Sie `.camtools`, um ihn zu behalten.

## Werkzeugnummerierung

**Tool number** legt die Nummer in der Steuerung der Maschine fest. Null bedeutet die Position des Werkzeugs in der Werkzeugliste des Dokuments, beginnend bei eins. Eine explizite Nummer muss zwischen 1 und 99999 liegen. Eine Maschine kann eine kleinere Grenze der Steuerung angeben (`tooling.max_tool_number`, siehe [Maschinen](@/guide/check-and-post/machines.md)); jeder Postprozessor lehnt eine Werkzeugnummer darüber ab. Die Werkzeugnummer liefert das vom Postprozessor ausgegebene `T`-Wort und die Nummer der Längenkorrektur, sofern dieser Postprozessor eine verwendet. Werkzeuge, die aus einer PathPilot-Tabelle `.csv` oder einer Hurco-Tabelle `.TCM` importiert werden, behalten die Steuerungsnummern aus ihrer Datei (`T<n>`), und der Import ist ein einziger Schritt, der rückgängig gemacht werden kann.

Zwei verschiedene Werkzeuge können nicht dieselbe explizite Nummer verwenden. Eine spätere Prüfung des Postprozessors erkennt auch einen Konflikt zwischen einer expliziten Nummer und einer automatischen Nummer aus der Listenposition. Die Prüfung gilt für die auf jeder Maschine verwendeten Werkzeuge, einschließlich der Werkzeuge, die von verschiedenen Aufspannungen auf dieser Maschine verwendet werden. Weisen Sie vor der Ausgabe durch den Postprozessor eindeutige Nummern zu, die mit der Werkzeugtabelle der realen Maschine übereinstimmen.

## Häufige Ablehnungen

| Meldung oder Bedingung | Aktion |
| --- | --- |
| `the document has no tools to export` | Fügen Sie vor dem Export ein Werkzeug hinzu. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, nicht unterstützte Version oder nicht unterstützte Einheiten | Verwenden Sie eine gültige `.camtools`-Datei, PathPilot-Datei `.csv` oder Hurco-Datei `.TCM`. Lassen Sie Zeile 1 der PathPilot-Datei unverändert. |
| Ein Werkzeug kommt doppelt vor, hat keinen Namen oder hat ungültige Größen | Korrigieren Sie den genannten Datensatz. Größen müssen endlich und für den Werkzeugtyp gültig sein. |
| Der Hurco-Werkzeugtyp hat keine CamCraft-Werkzeugart | Entfernen oder konvertieren Sie den genannten, nicht unterstützten Hurco-Werkzeugtyp (zum Beispiel Scheibennutfräser, Schwalbenschwanzfräser oder Rückwärtssenker). |
| `tool number T<n> is already '<other>'s` | Verwenden Sie den Modus **Replace library** oder nummerieren Sie zuerst das in Konflikt stehende Werkzeug im Dokument um. |
| `nothing to import` | Jedes importierte Werkzeug stimmt bereits mit dem Dokument überein. Es ist keine Änderung nötig. |
| `replace would remove tool` | Behalten Sie dieses Werkzeug in der Bibliothek oder weisen Sie dem genannten Arbeitsgang ein anderes Werkzeug zu. |
| Ein beibehaltener oder importierter Körper passt nicht | Korrigieren Sie die Abmessungen oder die Platzierung von Werkzeug und Körper. Der Import übernimmt nichts. |
| Eine Verknüpfung fehlt oder ist mehrdeutig | Stellen Sie die erforderlichen Bezugssysteme bereit und wählen Sie die genannten Koordinatensysteme von Ziel und Teilstück aus. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Verwenden Sie den Haas-Postprozessor, der einen Gewindebohrer für Linksgewinde als G74 schreibt. Verwenden Sie bei jedem anderen Postprozessor einen Gewindebohrer für Rechtsgewinde oder stellen Sie das Gewinde auf andere Weise her. |
| `would both post as T` | Geben Sie den beiden genannten Werkzeugen unterschiedliche Nummern in der Steuerung. |

Diese Prüfungen ersetzen weder das Messen noch eine korrekte Werkzeugtabelle der Maschine noch das [Einfahren des Programms](@/guide/fundamentals/proving-out.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=de&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
