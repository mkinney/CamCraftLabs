> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Stuur SolidCraft en CamCraft aan met één externe agent

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

Eén externe MCP-client, zoals Claude Code, kan in één gesprek verbinding maken met beide desktopapps. SolidCraft maakt het stuk. CamCraft importeert de opgeslagen geometrie en maakt het programma voor de sneden ervan. Dit is niet de ingebouwde AI Chat van CamCraft die als SolidCraft-client optreedt.

Deze gids gebruikt lokale bestanden en twee zichtbare desktopvensters. De gids stopt bij softwareverificatie. De gids laat geen machine draaien en toont niet aan dat de machine veilig is. De opdrachtvoorbeelden zijn gecontroleerd aan de hand van bron en help, niet uitgevoerd als een volledige sessie met twee apps. Gebruik de gereedschapsschema's van uw geïnstalleerde versies.

## Verbind beide vensters

Installeer eerst beide desktopapps en hun bijbehorende CLI's. Zet de CLI's op `PATH`, of gebruik hieronder de volledige paden naar hun uitvoerbare bestanden. Maak een eigen lokale map voor dit voorbeeld. De map moet bestaan voordat SolidCraft start. Vervang `/home/USER/cad-cam-demo` overal hieronder door het absolute pad ervan. Geef een agent geen toegang tot uw hele thuismap.

Start de apps in aparte terminals:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Dit zijn twee verschillende loopbackpoorten, geen HTTP-URL's. Houd ze lokaal; stuur ze niet door naar een andere computer en maak ze niet openbaar. SolidCraft leest het controletoken uit het bestand dat de app voor die poort schrijft. Kopieer het token niet naar een chat of een clientconfiguratie. Zie de openbare [MCP-documentatie](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) voor sandboxpakketten en het ontdekken van het tokenbestand.

Voeg voor Claude Code deze vermeldingen samen in het `.mcp.json` van het project. Behoud alle bestaande vermeldingen. Vervang namen van uitvoerbare bestanden door volledige paden indien nodig. Escap op Windows de backslashes in JSON-paden als `\\`.

```json
{
  "mcpServers": {
    "solidcraft": {
      "command": "solidcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7878", "--allow-path", "/home/USER/cad-cam-demo"]
    },
    "camcraft": {
      "command": "camcraft-cli",
      "args": ["mcp", "--connect", "127.0.0.1:7879"]
    }
  }
}
```

Start de client opnieuw en keur de twee serververmeldingen goed. Elke server aan de clientzijde spreekt MCP via stdio. Elke CLI vormt de brug naar het eigen appvenster. Gebruik voor een andere MCP-client het stdio-serverconfiguratieformaat daarvan met dezelfde opdrachten en argumentarrays; `.mcp.json` is specifiek voor Claude Code. Registreer deze poorten niet als Streamable HTTP-eindpunten.

Gebruik de gereedschapslijst van de client om beide verbindingen te bevestigen. Vraag SolidCraft om `version {}` en `inspect_design {}`. Vraag CamCraft om `get_job {}`. Bevestig dat de antwoorden de bedoelde vensters beschrijven voordat u wijzigingen aanbrengt. De client kan gereedschapsnamen een servernaam als voorvoegsel geven. In deze gids identificeren **SolidCraft** en **CamCraft** de server; de namen in de code zijn de gereedschappen die elke server publiceert, vóór clientspecifieke voorvoegsels.

Zonder `--connect` maakt CamCraft een apart headless document. Het venster toont die wijzigingen niet. De headless server registreert modelkoppelingen, maar laat de bestandsbewaker van het venster niet draaien.

## Voorbeeld: een dikke plaat met één doorlopend gat

Gebruik lege voorbeelddocumenten, geen bestaande opgave. Sla bestaand werk op voordat u begint. Zeg tegen de agent:

> Gebruik SolidCraft om één dikke plaat in millimeters te maken, 40 bij 30 bij 10, met één doorlopend gat van 6 mm op X20 Y15. Sla het lokaal op. Importeer het in CamCraft en bereid één boorbewerking voor op een vooraf op maat gemaakt werkstuk. Genereer en verifieer, maar post niet. Vraag vóór machine- of postwijzigingen. Stop bij elke fout of onverwachte maat. Stuur geen schermafbeeldingen of CAD-gegevens naar een cloudaanbieder zonder mijn uitdrukkelijke toestemming.

### 1. Maak en sla het stuk op in SolidCraft

Controleer dat de documenteenheden van SolidCraft millimeters zijn. Gebruik het gereedschap `describe_command` daarvan met `{"id":"solid.box"}` en `{"id":"solid.hole"}` om de geïnstalleerde opdrachtcontracten te controleren. De openbare [modelleerreferentie](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) documenteert deze opdrachtvormen. Stuur elke rij naar **SolidCraft**, op volgorde:

| Gereedschap | Argumenten |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

De box begint in de lage hoek, niet in het midden. Een gat zonder `depth` gaat door alles. Controleer op één definitief lichaam, grenzen van [0,0,0] tot [40,30,10], en het gat door het bovenvlak. Inspecteer kenmerkfouten vóór het opslaan. Houd de native modelcache ingeschakeld bij het opslaan van `.sc`. Behandel een succesmelding van een gereedschap niet als bewijs van de vorm.

CamCraft leest `.sc`- en `.solidcraft`-containers, maar alleen hun gecachte eindgeometrie. Het speelt de parameters, schetsen of kenmerkgeschiedenis van SolidCraft niet opnieuw af. De huidige lezer vereist:

- één definitief B-rep-lichaam, niet meerdere lichamen, een rasterlichaam of een instantie van een samenstelling;
- een lichaam van de root van het ontwerp, niet een lichaam in een component. CamCraft weigert bij naam een lichaam van een gekoppeld ontwerp, een geplaatste kopie of een verplaatste component. Het past de plaatsing van de component nog niet toe (#6707).
- documenteenheden `mm`, `cm`, `m`, `in` of `ft` (het model heeft zijn ware grootte in elk);
- een geldige cache waarvan de SHA-256-digests van het document en van de payload overeenkomen;
- een ondersteunde container/cache-indeling en `SCBREP05`-lichaamscodering.

De huidige cache-indelingen zijn `solidcraft-model-cache/8` en `solidcraft-model-cache/10`, met producent `solidcraft-truck-adapter/4`. Een nieuwere opslag van SolidCraft kan onverenigbaar zijn, zelfs wanneer de extensie `.sc` is. Lees een weigering; omzeil die niet en hernoem de extensie niet.

Als native import wordt geweigerd, gebruik dan **SolidCraft** `export` met `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Gebruik daarna dat STEP-pad voor de CamCraft-import en de koppeling hieronder. Exporteer alleen het bedoelde stuk wanneer het ontwerp andere lichamen heeft; gebruik het `bodies`-exportfilter van SolidCraft met de werkelijke namen van de lichamen. STEP is een overdracht van geometrie, geen parametrische geschiedenisoverdracht of geschiedenisoverdracht tussen apps. Een STEP-kopie van een ontwerp met componenten (een gekoppeld ontwerp, een geplaatste kopie of een verplaatste component) is een STEP-bestand van een samenstelling. CamCraft weigert het bij naam wanneer de samenstelling een stuk verplaatst, draait of herhaalt, omdat het de plaatsingen van de samenstelling nog niet toepast (#6707).

### 2. Importeer en inspecteer de koppeling in CamCraft

Stuur deze aanroepen naar **CamCraft**. Sta in het venster alleen het lezen van precies dat bestand toe wanneer daarom wordt gevraagd:

| Gereedschap | Argumenten |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

Een import uit een bestand koppelt het model al. Inspecteer `models[].source` in `get_job`: het legt `path` en `sha256` vast. Bevestig de maten en de oriëntatie in het venster. Een naam die een model al gebruikt, werkt dat model bij, dus gebruik `Plate` niet opnieuw voor een niet-verwant stuk.

Om een bestaand model expliciet te koppelen, gebruik **CamCraft** `set_model_link` met `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Dit legt de huidige bestandsdigest vast; het importeert het bestand **niet**. Gebruik `import_model` om andere geometrie te synchroniseren vóór het instellen van een koppeling. Gebruik `{"model":"Plate","path":null}` met hetzelfde gereedschap om het bewaken te stoppen. `set_model_link` staat in het register dat `tools.rs::all()` opbouwt. `LinkWatch` is een interne vensterservice, geen MCP-gereedschap om aan te roepen.

### 3. Maak de boorbewerking in CamCraft

Dit voorbeeld begint met een onbewerkt stuk dat al de maat van de buitenste doos van de dikke plaat heeft. Het vlakt het ruwmateriaal niet en freest de buitenkant ervan niet. Controleer eerst de machinekeuze van het voorbeeld en keur die handmatig goed. Het is een softwaresjabloon, geen bevestigde definitie van uw fysieke machine.

| Gereedschap | Argumenten |
|---|---|
| `load_machine` | `{"builtin":"VMC 3-axis"}` |
| `add_setup` | `{"name":"Top"}` |
| `fit_stock` | `{"shape":"box","margin":0}` |
| `set_wcs` | `{"origin":[0,0,10]}` |
| `list_tool_catalog` | `{}` |
| `list_operation_types` | `{"kind":"drill"}` |
| `add_tool` | `{"catalog":"DR-0600"}` |
| `add_operation` | `{"kind":"Drill","name":"Drill1","tool":"DR-0600","source":"Plate"}` |
| `detect_holes` | `{"name":"Drill1"}` |
| `get_job` | `{}` |

Bevestig dat `DR-0600` een boor van 6 mm is in de geïnstalleerde catalogus. Controleer vóór het genereren het bereik, de gereedschapshouder, de voedingssnelheden, het spiltoerental, de gatcoördinaten, de diepten, de doorbraak, het materiaal en het coördinatenstelsel. Het coördinatenstelsel is hier de bovenhoek van de dikke plaat. `detect_holes` vult een bestaande boorbewerking, boringbewerking of schroefdraadbewerking; het argument is de bewerking `name`, niet het model. Controleer dat het precies het bedoelde gat heeft gevonden. Ga niet verder met een lege of onverwachte gatenlijst.

Voor een stuk met pockets in plaats daarvan geeft **CamCraft** `detect_pockets` met `{"model":"Plate"}` een lijst van elke herkende pocket en gleuf, zonder een bewerking te maken. Roep het na inspectie aan met het teruggegeven kenmerk `index` als `create`, een compatibele `tool` van het document en een bewerking `name`. `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` is bijvoorbeeld alleen geldig nadat dat gereedschap is toegevoegd en kenmerk 0 is bevestigd. De dikke plaat met doorlopend gat vereist geen pocketbewerking. Herkenning gebruikt geometrie, niet een belofte dat elk CAD-kenmerk overeenkomt met een CAM-bewerking.

### 4. Genereer, verifieer en sla op in CamCraft

| Gereedschap | Argumenten |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Lees elke generatienotitie en elke verificatiebevinding. `verify` meldt `ok`, `held_by`, bewerkingsbevindingen en een `gate` op programmaniveau. Een succesvolle MCP-uitwisseling is geen geslaagde verificatie. Stop bij een weigering, een verouderde baan, een blokkerende waarschuwing of een mislukte gate. Corrigeer de oorzaak en verifieer opnieuw; verwijder geen veiligheidscontrole om een geslaagd resultaat te krijgen. Keur het schrijven van het project goed wanneer daarom wordt gevraagd. Houd het opgeslagen `.cc`-project gescheiden van het CAD-bestand.

## Wijzig het CAD-bestand zonder het programma stilzwijgend te wijzigen

Sla een bewuste geometriewijziging in SolidCraft op naar hetzelfde `.sc`-pad. Exporteer voor de STEP-terugval STEP opnieuw naar hetzelfde gekoppelde STEP-pad; alleen `.sc` opslaan wijzigt dat STEP-bestand niet.

Terwijl het project van CamCraft open is in het bureaubladvenster, controleert `LinkWatch` gekoppelde bestanden ongeveer eenmaal per seconde. Het controleert de digest na een wijziging van de grootte of de wijzigingstijd. Een nieuwe SHA-256 zet een herimport in de wachtrij onder dezelfde modelnaam via `UpdateModel`. Betrokken bewerkingen worden **Stale**; materiaal dat van dat model is gemaakt, wordt ook bijgewerkt. Niets wordt vanzelf opnieuw gegenereerd of gepost. Een ontbrekende of onleesbare bron laat het oude model staan en meldt het probleem. Wacht tot de import klaar is en controleer het model en de bewerkingsstatus met `get_job` voordat u verdergaat.

Controleer de kenmerkselecties opnieuw en voer `detect_holes` opnieuw uit na het wijzigen van een gat. Controleer bij een wijziging van een pocket `detect_pockets` opnieuw en beoordeel de geometrie en de diepten van de bewerking ervan. Genereer en verifieer daarna uitdrukkelijk opnieuw. Headless CamCraft heeft geen automatische bewaker: herhaal `import_model` zelf met dezelfde modelnaam. Absolute paden voorkomen dubbelzinnigheid; vensterrelatieve koppelingen worden opgelost ten opzichte van de map van het opgeslagen project.

## Vlakselecties volgen SolidCraft-namen

Een SolidCraft-`.sc`-ontwerp (modelcacheformaat 10) bewaart de SolidCraft-naam van elk vlak naast de facetten van het model. Een formaat-10-bestand waarvan de namen niet bij de facetten passen, wordt als voorheen geïmporteerd, met één notitie.

Bij een herimport van het model volgt een vlak- of patchselectie van een bewerking zijn vlak aan de hand van de SolidCraft-naam. Een selectie volgt alleen wanneer de namen geen twijfel laten: precies één nieuw vlak van dezelfde soort heeft dezelfde namen. Het volgen maakt deel uit van de stap voor ongedaan maken van het bijwerken.

Een bewerking met een gevolgde selectie krijgt een beoordelingsregel. De beoordelingsregel houdt de post tegen totdat u de bewerking als beoordeeld markeert. Elke selectie die niet kan volgen, wordt genoemd in het herimportbericht en in de sleutel `picks` van het resultaat van `import_model`. Selecteer die vlakken opnieuw. Het projectbestand bewaart het bronvlakrecord van het model onder de optionele sleutel `source_faces`.

## Ongedaan maken, goedkeuring en privacygrenzen

- **Twee stapels voor ongedaan maken:** CamCraft `undo {}` wijzigt alleen de geschiedenis van CamCraft. SolidCraft `undo {}` wijzigt alleen de geschiedenis van SolidCraft. Een gesprek is geen gedistribueerde transactie. CamCraft AI Chat **Undo Turn** maakt SolidCraft-wijzigingen van een externe client niet ongedaan. Controleer beide apps voordat u iets ongedaan maakt; een persoon kan tussen de aanroepen van de agent wijzigingen hebben aangebracht.
- **Bestanden zijn gescheiden:** het ongedaan maken van een import maakt een SolidCraft-opslag niet ongedaan. De vensterbewaker past diezelfde bestandsdigest niet meteen opnieuw toe na het ongedaan maken; een andere bestandswijziging kan een andere import activeren. Sla herstelde CAD-geometrie uitdrukkelijk op als dat de bedoelde gedeelde toestand is.
- **Handmatige bevestiging:** laat de goedkeuringsfuncties van de externe client aanstaan. Eis uitdrukkelijke bevestiging voor `post`, `load_machine` en `edit_machine`, met de exacte argumenten zichtbaar. De live-vensterpoort van CamCraft keurt die aanroepen nooit automatisch goed. Wijzigingen van bestanden en limieten kunnen ook een prompt geven. Wanneer een door de poort bewaakte aanroep op het live venster wordt uitgevoerd, opent CamCraft een dialoogvenster `"Approve <tool>?"` in het CamCraft-venster en weigert de aanroep totdat u die daar goedkeurt, waarna de client dezelfde aanroep opnieuw met dezelfde argumenten moet versturen (als er een ander CamCraft-dialoogvenster open is, sluit dat dan eerst en probeer het opnieuw). Een headless server levert deze goedkeurings-UI van het venster niet; ga er niet van uit dat hij dat wel doet. Deze stapsgewijze uitleg doet geen `post`-aanroep. Vóór elke latere post moet een persoon de machine, de besturing, de post, de werkstukopspanning, de gereedschappen, de nulpuntverschuivingen en gereedschapscorrecties en het uitvoerpad bevestigen. Softwareverificatie kan een machine niet certificeren.
- **Privacy in de cloud:** een lokale MCP-verbinding maakt de externe agent niet lokaal. Toolargumenten en antwoorden kunnen CAD-parameters, namen, maten, bestandspaden en schermafbeeldingen naar zijn modelaanbieder sturen. Vraag uitdrukkelijke toestemming voor die gegevens voordat u een cloudmodel gebruikt. Gebruik anders een agent en een model die echt lokaal/offline zijn. Controleer de eigen netwerk-, log- en bewaarinstellingen van die client. Bewaar CAD-overdrachtbestanden op een lokale schijf; plak hun ruwe bytes niet in het gesprek.
- **Geen overgenomen privacypoort:** `ai_offline_only` in de app van CamCraft, de schakelaars voor selectie/schermafbeelding en de antwoordlimieten van de aanbieder besturen een externe client niet. Ga er niet van uit dat hij afbeeldingsblokken weglaat of een voorgesteld cloudbeleid per server afdwingt. Schakel tools die afbeeldingen teruggeven uit in de externe client, tenzij dat is goedgekeurd. Beoordeel ook alleen-lezen-aanroepen: het lezen van een ontwerp kan het ontwerp prijsgeven, ook wanneer geen bestand wijzigt.

## Bronnen en verder lezen

CamCraft-contracten gecontroleerd op `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Toolregister en schema's](../../crates/app/src/mcp/tools.rs), zijn [tool voor modelkoppeling](../../crates/app/src/mcp/model_link_tools.rs), en de [gegenereerde toolreferentie](../agents/mcp-tools.md).
- [CLI-brug](../../crates/app/src/mcp/bridge.rs), [startopties](start-options.md), en [live goedkeuringspoort](../../crates/app/src/mcp/live.rs).
- [Native SolidCraft-lezer](../../crates/kernel/src/solidcraft/mod.rs), [cachebeperkingen](../../crates/kernel/src/solidcraft/cache.rs), en [bewaker van de vensterkoppeling](../../crates/ui/src/model_link_watch.rs).

De openbare MCP-documentatie en de modelleringsreferentie van SolidCraft zijn hierboven gekoppeld op `69ac4646de58dc64befd804157e95120a1622803`. Lees ze voor wijzigingen in de geïnstalleerde versie. Dit zijn interfacereferenties, geen bewijs dat deze stapsgewijze uitleg op beide toepassingen is uitgevoerd.

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28nl%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28nl%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
