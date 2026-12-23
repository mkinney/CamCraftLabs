> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/solidcraft-camcraft-mcp.md>.

# Driv SolidCraft och CamCraft med en extern agent

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

En extern MCP-klient, till exempel Claude Code, kan ansluta till båda skrivbordsapparna i ett samtal. SolidCraft gör detaljen. CamCraft importerar den sparade geometrin och programmerar skärbearbetningen av den. Detta är inte CamCrafts inbyggda AI Chat som agerar som en SolidCraft-klient.

Den här guiden använder lokala filer och två synliga skrivbordsfönster. Den stannar vid programvaruverifiering. Den kör inte en maskin, och den etablerar inte maskinsäkerhet. Kommandoexemplen kontrollerades mot källa och hjälp, och de kördes inte som en fullständig session med två appar. Använd verktygsschemana för dina installerade versioner.

## Anslut båda fönstren

Installera först båda skrivbordsapparna och deras matchande CLI:er. Lägg CLI:erna på `PATH`, eller använd deras fullständiga sökvägar till körfilerna nedan. Skapa en särskild lokal mapp för det här exemplet. Mappen måste finnas innan SolidCraft startar. Ersätt `/home/USER/cad-cam-demo` med dess absoluta sökväg överallt nedan. Ge inte en agent åtkomst till hela din hemmapp.

Starta apparna i separata terminaler:

```sh
solidcraft --control 7878
camcraft-ui --mcp-port 7879
```

Det här är två olika loopback-portar, inte HTTP-URL:er. Håll dem lokala. Vidarebefordra dem inte till en annan dator och exponera dem inte publikt. SolidCraft läser kontrolltoken från den fil som dess app skriver för den porten. Kopiera inte token till en chatt eller klientkonfiguration. Se dess publika [MCP-dokumentation](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/docs/mcp.md) för sandlådepaket och upptäckt av tokenfil.

För Claude Code, foga in de här posterna i projektets `.mcp.json`. Bevara alla befintliga poster. Ersätt namn på körbara filer med fullständiga sökvägar om det behövs. I Windows, escapa omvända snedstreck i JSON-sökvägar som `\\`.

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

Starta om klienten och godkänn de två serverposterna. Varje server mot klienten talar MCP över stdio. Varje CLI bryggar till sitt eget appfönster. För en annan MCP-klient, använd dess konfigurationsformat för stdio-server med samma kommandon och argumentarrayer. `.mcp.json` gäller bara Claude Code. Registrera inte de här portarna som Streamable HTTP-ändpunkter.

Använd klientens verktygslista för att bekräfta båda anslutningarna. Fråga SolidCraft efter `version {}` och `inspect_design {}`. Fråga CamCraft efter `get_job {}`. Bekräfta att svaren beskriver de avsedda fönstren innan du gör ändringar. Klienten kan sätta ett servernamn som prefix före verktygsnamnen. I den här guiden identifierar **SolidCraft** och **CamCraft** servern. Namnen i koden är de verktyg som varje server publicerar, före klientspecifika prefix.

Utan `--connect` skapar CamCraft ett separat huvudlöst dokument. Dess fönster kommer inte att visa de ändringarna. Dess huvudlösa server registrerar modellänkar men kör inte fönstrets filbevakare.

## Exempel: en platta med ett genomgående hål

Använd tomma exempeldokument, inte ett befintligt jobb. Spara eventuellt befintligt arbete innan du börjar. Säg till agenten:

> Använd SolidCraft för att göra en platta i millimeter, 40 gånger 30 gånger 10, med ett genomgående hål på 6 mm vid X20 Y15. Spara den lokalt. Importera den till CamCraft och förbered en borroperation på ett fördimensionerat ämne. Generera och verifiera, men posta inte. Fråga före ändringar av maskin eller post. Stanna vid varje fel eller oväntat mått. Skicka inte skärmbilder eller CAD-data till en molnleverantör utan mitt uttryckliga tillstånd.

### 1. Gör och spara detaljen i SolidCraft

Kontrollera att SolidCrafts dokumentenheter är millimeter. Använd dess `describe_command`-verktyg med `{"id":"solid.box"}` och `{"id":"solid.hole"}` för att kontrollera de installerade kommandokontrakten. Den publika [modelleringsreferens](https://github.com/tangency-labs/solidcraft/blob/69ac4646de58dc64befd804157e95120a1622803/skills/solidcraft-modeling/reference.md) dokumenterar de här kommandoformerna. Skicka varje rad till **SolidCraft**, i ordning:

| Verktyg | Argument |
|---|---|
| `execute` | `{"command":"solid.box","params":{"length":40,"width":30,"height":10,"corner":[0,0,0],"body_name":"Plate"}}` |
| `execute` | `{"command":"solid.hole","params":{"position":[20,15,10],"diameter":6}}` |
| `measure` | `{}` |
| `inspect_design` | `{}` |
| `save` | `{"path":"/home/USER/cad-cam-demo/plate.sc"}` |

Boxen börjar i sitt lägsta hörn, inte i sitt centrum. Ett hål utan `depth` går genomgående genom allt. Kontrollera att det finns en slutlig kropp, gränser från [0,0,0] till [40,30,10] och hålet genom den övre ytan. Granska fel i modellens funktioner innan du sparar. Behåll den nativa modellcachen aktiverad när du sparar `.sc`. Behandla inte ett verktygs lyckade meddelande som bevis för formen.

CamCraft läser `.sc`- och `.solidcraft`-behållare, men bara deras cachade slutgeometri. Den återspelar inte SolidCrafts parametrar, skisser eller funktionshistorik. Den aktuella läsaren kräver:

- en slutlig B-rep-kropp, inte flera kroppar, en kropp av gallernät eller en sammanställningsinstans;
- en kropp i konstruktionens rot, inte en kropp i en komponent. CamCraft avvisar vid namn en kropp i en länkad konstruktion, en placerad kopia eller en flyttad komponent. Den tillämpar inte komponentens placering ännu (#6707).
- dokumentenheter `mm`, `cm`, `m`, `in` eller `ft` (modellen har sin verkliga storlek i var och en);
- en giltig cache vars SHA-256-sammandrag för dokument och nyttolast stämmer överens;
- en layout för behållare/cache som stöds och `SCBREP05`-kroppskodning.

De aktuella cachelayouterna är `solidcraft-model-cache/8` och `solidcraft-model-cache/10`, med producent `solidcraft-truck-adapter/4`. En nyare sparning från SolidCraft kan vara inkompatibel även när filändelsen är `.sc`. Läs ett avvisande. Kringgå det inte och byt inte namn på filändelsen.

Om den nativa importen avvisas, använd **SolidCraft** `export` med `{"path":"/home/USER/cad-cam-demo/plate.step","format":"step"}`. Använd sedan den STEP-sökvägen för CamCraft-importen och länken nedan. Exportera bara den avsedda detaljen när konstruktionen har andra kroppar. Använd SolidCrafts exportfilter `bodies` med de faktiska kroppsnamnen. STEP är en geometriöverlämning, inte en parametrisk historiköverföring eller en historiköverföring mellan appar. En STEP-kopia av en konstruktion med komponenter (en länkad konstruktion, en placerad kopia eller en flyttad komponent) är en STEP-fil för en sammanställning. CamCraft avvisar den vid namn när sammanställningen flyttar, vrider eller upprepar en detalj, eftersom den ännu inte tillämpar sammanställningens placeringar (#6707).

### 2. Importera och granska länken i CamCraft

Skicka dessa anrop till **CamCraft**. Tillåt bara läsningen av just den filen i fönstret när du uppmanas:

| Verktyg | Argument |
|---|---|
| `import_model` | `{"path":"/home/USER/cad-cam-demo/plate.sc","name":"Plate"}` |
| `get_job` | `{}` |
| `list_features` | `{"model":"Plate"}` |

En import från en fil länkar redan modellen. I `get_job`, granska `models[].source`: den registrerar `path` och `sha256`. Bekräfta måtten och orienteringen i fönstret. Ett namn som redan används av en modell uppdaterar den modellen, så återanvänd inte `Plate` för en orelaterad detalj.

För att uttryckligen länka en befintlig modell, använd **CamCraft** `set_model_link` med `{"model":"Plate","path":"/home/USER/cad-cam-demo/plate.sc"}`. Detta registrerar det aktuella filsammandraget. Det importerar **inte** filen. Använd `import_model` för att synkronisera annan geometri innan du sätter en länk. För att sluta bevaka, använd `{"model":"Plate","path":null}` med samma verktyg. `set_model_link` finns i registret som `tools.rs::all()` sätter ihop. `LinkWatch` är en intern fönstertjänst, inte ett MCP-verktyg att anropa.

### 3. Gör borroperationen i CamCraft

Det här exemplet börjar med ett ämne som redan är dimensionerat till plattans yttre låda. Det gör ingen planfräsning av detaljämnet och ingen fräsning av dess utsida. Granska och godkänn maskinvalet i exemplet manuellt först. Det är en programvarumall, inte en bekräftad definition av din fysiska maskin.

| Verktyg | Argument |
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

Bekräfta att `DR-0600` är en 6 mm borr i den installerade katalogen. Kontrollera dess räckvidd, verktygshållare, matningar, spindelvarvtal, hålkoordinater, djup, genombrott, detaljämne och arbetsstyckskoordinatsystem före generering. Arbetsstyckskoordinatsystemet här är plattans övre hörn. `detect_holes` fyller en befintlig operation för borr, urborrning eller gänga. Dess argument är operationens `name`, inte modellen. Kontrollera att den hittade exakt det avsedda hålet. Fortsätt inte med en tom eller oväntad hållista.

För en detalj med fickor i stället listar **CamCraft** `detect_pockets` med `{"model":"Plate"}` igenkända fickor och spår utan att skapa en operation. Efter granskning, anropa den med den returnerade funktionens `index` som `create`, ett kompatibelt dokument-`tool` och en operation `name`. Till exempel är `{"model":"Plate","create":0,"tool":"EM-0400-2FL","name":"Pocket1"}` giltigt bara efter att det verktyget har lagts till och funktion 0 har bekräftats. Plattan med det genomgående hålet kräver inte en fickfräsning. Igenkänningen använder geometri, inte ett löfte om att varje CAD-funktion motsvarar en CAM-operation.

### 4. Generera, verifiera och spara i CamCraft

| Verktyg | Argument |
|---|---|
| `generate` | `{"name":"Drill1"}` |
| `verify` | `{}` |
| `save_project` | `{"path":"/home/USER/cad-cam-demo/plate.cc"}` |

Läs varje genereringsanteckning och verifieringsfynd. `verify` rapporterar `ok`, `held_by`, fynd för operationer och en `gate` på programnivå. Ett lyckat MCP-utbyte är inte en godkänd verifiering. Stanna vid ett avvisande, en inaktuell verktygsbana, en blockerande varning eller en underkänd grind. Rätta orsaken och verifiera igen. Ta inte bort en säkerhetskontroll för att få godkänt. Godkänn skrivningen av projektet när du uppmanas. Håll det sparade `.cc`-projektet skilt från CAD-filen.

## Ändra CAD-filen utan att i tysthet ändra programmet

Spara en avsiktlig geometriändring i SolidCraft till samma `.sc`-sökväg. För STEP-reserven, exportera STEP igen till samma länkade STEP-sökväg. Att spara `.sc` ensamt ändrar inte den STEP-filen.

Medan CamCrafts projekt är öppet i skrivbordsfönstret kontrollerar `LinkWatch` länkade filer ungefär en gång i sekunden. Den kontrollerar sammandraget efter en ändring av storlek eller ändringstid. En ny SHA-256 köar en återimport under samma modellnamn via `UpdateModel`. Berörda operationer blir **Stale**. Detaljämne gjort från den modellen uppdateras också. Ingenting regenereras eller postas av sig självt. En saknad eller oläsbar källa lämnar den gamla modellen kvar och rapporterar problemet. Vänta tills importen är klar och granska modellens och operationens tillstånd med `get_job` innan du fortsätter.

Kontrollera funktionsvalen igen och kör `detect_holes` igen efter en redigering av ett hål. För en redigering av en ficka, granska `detect_pockets` igen och gå igenom operationens geometri och djup. Generera och verifiera sedan uttryckligen igen. Huvudlös CamCraft har ingen automatisk bevakare: upprepa `import_model` själv med samma modellnamn. Absoluta sökvägar undviker tvetydighet. Fönsterrelativa länkar löses mot det sparade projektets mapp.

## Ytval följer SolidCraft-namn

En SolidCraft-`.sc`-konstruktion (modellcacheformat 10) behåller SolidCraft-namnet för varje yta bredvid modellens fasetter. En format-10-fil vars namn inte passar fasetterna importeras som tidigare, med en anteckning.

Vid en återimport av modellen följer ett yt- eller patchval i en operation sin yta med SolidCraft-namnet. Ett val följer bara när namnen inte lämnar något tvivel: exakt en ny yta av samma slag har samma namn. Följandet är en del av uppdateringens ångrasteg.

En operation med ett följt val får en granskningsrad. Granskningsraden spärrar posten tills du markerar operationen som granskad. Varje val som inte kan följa namnges i återimportmeddelandet och i `picks`-nyckeln i `import_model`-resultatet. Välj de ytorna igen. Projektfilen sparar modellens post för källyta under den valfria nyckeln `source_faces`.

## Ångra, godkännande och integritetsgränser

- **Två ångra-stackar:** CamCraft `undo {}` ändrar bara CamCrafts historik. SolidCraft `undo {}` ändrar bara SolidCrafts historik. En konversation är inte en distribuerad transaktion. CamCrafts AI Chat **Undo Turn** ångrar inte en extern klients SolidCraft-ändringar. Granska båda apparna innan du ångrar. En person kan ha gjort ändringar mellan agentens anrop.
- **Filer är separata:** att ångra en import ångrar inte en SolidCraft-sparning. Fönsterövervakaren tillämpar inte omedelbart samma filsammandrag igen efter en ångring; en annan filändring kan utlösa en annan import. Spara återställd CAD-geometri uttryckligen om det är det avsedda delade tillståndet.
- **Manuell bekräftelse:** håll den externa klientens godkännandefunktioner påslagna. Kräv uttrycklig bekräftelse för `post`, `load_machine` och `edit_machine`, med exakta argument synliga. CamCrafts spärr för live-fönstret godkänner aldrig de anropen automatiskt. Ändringar av filer och gränser kan också ge en fråga. När ett spärrat anrop körs mot live-fönstret öppnar CamCraft en `"Approve <tool>?"`-dialogruta i CamCraft-fönstret och avvisar anropet tills du godkänner det där, och därefter måste klienten skicka samma anrop igen med samma argument (om en annan CamCraft-dialogruta är öppen, stäng den först och försök igen). En headless-server tillhandahåller inte det här godkännandegränssnittet i fönstret; utgå inte från att den gör det. Den här genomgången gör inget `post`-anrop. Före varje senare post måste en person bekräfta maskinen, styrsystemet, post, fastspänningsdon, verktyg, offset och utmatningssökvägen. Programvaruverifiering kan inte certifiera en maskin.
- **Molnintegritet:** en lokal MCP-anslutning gör inte den externa agenten lokal. Verktygsargument och svar kan skicka CAD-parametrar, namn, mått, filsökvägar och skärmbilder till dess modellleverantör. Inhämta uttryckligt tillstånd för de uppgifterna innan en molnmodell används. Använd annars en genuint lokal/offline agent och modell. Kontrollera den klientens egna inställningar för nätverk, loggning och kvarhållning. Håll CAD-överlämningsfiler på lokal disk; klistra inte in deras råa byte i konversationen.
- **Ingen ärvd integritetsgrind:** CamCrafts `ai_offline_only` i appen, omkopplare för markering/skärmbild och svarsgränser från leverantören styr inte en extern klient. Anta inte att den tar bort bildblock eller tillämpar en föreslagen molnpolicy per server. Inaktivera verktyg som returnerar bilder i den externa klienten om de inte är godkända. Granska även skrivskyddade anrop: att läsa en konstruktion kan avslöja den även när ingen fil ändras.

## Källor och vidare läsning

CamCraft-kontrakt kontrollerade vid `034e91b8b78fa64989d18e1d5d17344531c4762c`:

- [Verktygsregister och scheman](../../crates/app/src/mcp/tools.rs), dess [modellänksverktyg](../../crates/app/src/mcp/model_link_tools.rs) och den [genererade verktygsreferensen](../agents/mcp-tools.md).
- [CLI-brygga](../../crates/app/src/mcp/bridge.rs), [startalternativ](start-options.md) och [live-godkännandegrind](../../crates/app/src/mcp/live.rs).
- [Nativ SolidCraft-läsare](../../crates/kernel/src/solidcraft/mod.rs), [cachebegränsningar](../../crates/kernel/src/solidcraft/cache.rs) och [övervakare för fönsterlänk](../../crates/ui/src/model_link_watch.rs).

SolidCrafts offentliga MCP-dokumentation och modelleringsreferens är länkade ovan vid `69ac4646de58dc64befd804157e95120a1622803`. Läs dem för ändringar i installerad version. Dessa är gränssnittsreferenser, inte bevis för att den här genomgången kördes på båda programmen.

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28sv%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20solidcraft-camcraft-mcp.md%20%28sv%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fsolidcraft-camcraft-mcp.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
