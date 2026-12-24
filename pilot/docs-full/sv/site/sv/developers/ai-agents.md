+++
title = "Bidra med AI-agenter"
description = "Kom igång med Claude Code för arbete på CamCraft-projektet, flödet från issue till merge och vad vi har lärt oss av att köra agenter på flera maskiner."
weight = 5
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/ai-agents.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

De flesta ändringar i CamCraft skrivs av AI-kodningsagenter (Claude Code, Codex och andra) som bidragsgivare kör på sina egna maskiner. Den här sidan tar upp den praktiska sidan: hur man börjar, hur arbetet går från en issue till `main` och vilka fallgropar vi har stött på. Själva reglerna finns i [`AGENTS.md`](https://github.com/NeoTech/Camcraft/blob/main/AGENTS.md); där den här sidan och `AGENTS.md` skiljer sig åt är det `AGENTS.md` som gäller.

Frågor och samordning sker på [CamCrafts Discord](https://discord.gg/bBWjkAgX5).

## Din första timme

1. **Säg hej** på [CamCrafts Discord](https://discord.gg/bBWjkAgX5): vilken CNC-maskin du har och vad du skulle vilja arbeta med.
2. **Det här behöver du:**
   - ett GitHub-konto och [GitHub CLI](https://cli.github.com/) inloggat (`gh auth login`) – agenter använder det för att läsa issues och öppna PR:ar;
   - [Rust](https://rustup.rs/) i stabil version och `git`; på Linux kräver GUI-bygget även `pkg-config`, `libwayland-dev`, `libxkbcommon-dev` och `libx11-dev` (namnen i Debian/Ubuntu);
   - en AI-kodningsagent. Claude Code kräver ett betalt Claude-abonnemang eller API-krediter; ett Pro-abonnemang räcker för att börja, tyngre användning kräver ett Max-abonnemang. Andra agenter (Codex och liknande) fungerar också – de läser samma `AGENTS.md`;
   - ledigt diskutrymme: cirka 30 GB till att börja med, mer för varje extra worktree (se nedan).
3. **Forka, klona, bygg:** forka `NeoTech/Camcraft` på GitHub, klona din fork, lägg till originalet som `upstream` och se sedan programmet köra:

   ```sh
   cargo run --release -p camcraft-ui -- examples/first-part.camproj  # the app, with a sample part
   cargo xtask gate quick                                            # the tests your change touches
   ```

   Det första bygget tar en stund; de senare går snabbt. Skillen `/fork-sync` håller din forks `main` och processfiler i fas med projektet.
4. **Hitta en första issue:** öppna, opaxade buggar med en etikett för liten arbetsinsats – [P3/P7-buggar, låg eller medelstor insats](https://github.com/NeoTech/Camcraft/issues?q=is%3Aopen+label%3Abug+-label%3Aclaimed+-label%3Ain-review+label%3Aeffort%3Alow%2Ceffort%3Amedium). Läs issuen och dess kommentarer och paxa den sedan med en kommentar.
5. **Be din agent göra det:** i Claude Code kör `/work-issue <number>` hela flödet nedan. Läs dess PR-utkast innan du markerar det som klart.

## Kom igång med Claude Code

1. Installera [Claude Code](https://claude.com/claude-code) och en stabil Rust-toolchain, forka sedan och klona repositoryt.
2. Starta Claude Code i klonen. Det läser `AGENTS.md` automatiskt, och projektets skills i `.claude/skills/` är tillgängliga som snedstreckskommandon:
   - `/work-issue` – paxa en issue, skapa en gren från senaste `main`, åtgärda den med ett fastlåsande test, kör den snabba gaten, öppna ett PR-utkast.
   - `/gh-issues` – läs, skapa och uppdatera issues på det sätt som projektet förväntar sig.
   - `/gate` – kör en nivå av testgaten.
3. Valfritt: CamCraft har en MCP-server (`camcraft-cli mcp`), så att en agent kan styra ett CAM-dokument utan grafiskt gränssnitt för att återskapa en bugg eller kontrollera ett resultat ([AI och automatisering](@/guide/automate/ai.md)).

En bra första uppgift är en `P3`- eller `P7`-issue med `effort:low` eller `effort:medium`. Buggar (`P1`-`P3`) är alltid mest välkomna.

## Från issue till `main`

1. **Titta först på vad som är öppet.** Innan du börjar, sök bland öppna PR:ar och issues efter samma ändring: ett annat nummer för samma bugg, eller en PR som ändrar samma filer (`gh pr list --state open --json number,title,files`). Om någon redan har den, kommentera där i stället för att påbörja en andra kopia – två PR:ar för en ändring kan inte båda komma in.
2. **Välj och paxa.** Öppna issues utgör arbetslistan, ordnad efter prioritet (`P1` först; `P?` är pausad, låt den vara). Paxa en issue genom att kommentera `claimed: <who> · <plan>` – en kommentar är en paxning. Läs kommentarerna först: om någon annan har en aktiv paxning är issuen upptagen.
3. **Skapa en gren från senaste `main`**, en issue per gren, helst en git-worktree per issue.
4. **Åtgärda med ett fastlåsande test** – ett test som misslyckas före åtgärden och går igenom efter den. Kör den snabba gaten: `cargo xtask gate quick --base main`.
5. **Öppna ett PR-utkast.** Beskrivningen kontrolleras av granskare, så ta med allt redan första gången:
   - vad som har ändrats, mätvärdena (siffror, före och efter), namnen på de fastlåsande testerna och vad som *inte* har provkörts;
   - `Changelog:` med en rad (eller `none` för dokumentation/tester);
   - `Fixes #N` (eller `Refs #N` för delvis utfört arbete);
   - `Process change: yes` om du har rört en processfil (`AGENTS.md`, `.claude/`, `xtask/`, gate-skripten);
   - **skärmbilder före och efter** för varje synlig ändring i gränssnittet, som bilder på en gren i din fork som bara innehåller bilder (aldrig i själva PR-grenen);
   - en motivering för varje ny testbinär på översta nivån (eller lägg till testet i en befintlig testsvit).
6. **Markera den som klar** när gaten är grön och beskrivningen är komplett.
7. **Granskning.** Projektets granskare kontrollerar den: de bygger den sammanslagen med `main`, kör de tester den berör och läser den mot projektets regler. Ändringar som kan påverka postad G-kod, kollisioner, simulering eller geometri får en djupare säkerhetsgranskning. Anmärkningar kommer tillbaka som en PR-kommentar; åtgärda dem på samma gren med en vanlig push (aldrig force-push).
8. **Merge.** När granskningen är utan anmärkningar slår de ansvariga ihop den. Om `main` har flyttats och din PR har konflikter, slå ihop `main` in i din gren när du blir ombedd – du behöver inte jaga varje merge.

**En serie börjar med sin form.** Om en funktion kräver flera PR:ar staplade på varandra, öppna den första först och säg att den inleder en serie. När den fastställer en form som andra bygger på (en typ, ett filformat, ett API, ett fält i projektfilen) får den en designgranskning innan de senare delarna kommer in – det är billigare än att göra om fem PR:ar.

Saknade uppgifter (skärmbilder, `Process change:`, `Changelog:`) är den vanligaste orsaken till en andra granskningsrunda. Tio sekunder på beskrivningen sparar en timmes omgranskning.

## Tips och fallgropar

- **Disk.** Varje worktree har sin egen `target/`: 10-25 GB för ett normalt bygge och 150-200 GB när de tunga testspåren i release-läge har körts i den. Ta bort en worktree när dess PR har slagits ihop (`git worktree remove`), och håll koll på ledigt utrymme om du kör flera agenter.
- **Kompileringscache.** [sccache](https://github.com/mozilla/sccache) gör en ny worktree billig: `cargo xtask gate` använder det automatiskt när det finns i `PATH`. Ange aldrig `CARGO_TARGET_DIR` (det förstör cachen mellan worktrees och blandar ihop crates mellan samtidiga byggen). Om byggen hänger sig kan en sccache-server ha låst sig: `sccache --stop-server` och bygg igen.
- **En gate per utcheckning.** Gör inte pull och byt inte gren i en utcheckning medan en gate körs där; ge varje samtidigt jobb en egen worktree.
- **Långa kommandon.** Byggen och gater tar flera minuter. Kör dem i bakgrunden (eller i en underagent) i stället för att blockera sessionen.
- **Fel som inte är dina.** Om ett tungt test misslyckas, kontrollera det först på enbart `main`: ett fel som också uppstår på `main` blockerar inte din PR.
- **Windows.** Repositoryt låser radsluten till LF (`.gitattributes`). GPU-tester av gränssnittet kan vara opålitliga på bärbara datorer med hybrid-GPU (två grafikkort).
- **macOS.** Standardvolymen i APFS skiljer inte på versaler och gemener: tester som skapar filer vars namn bara skiljer sig i versaler och gemener beter sig annorlunda där.

## Mer än en dator

Agenter skalar bra över flera maskiner om var och en kör sin egen lilla jobbpool:

- **En kö per maskin.** En textfil med jobb (`work N`, `review N`, `fixup N`) och ett högsta antal samtidiga jobb; en loop startar nästa jobb när en plats blir ledig. En samordnande session fyller på köerna via SSH.
- **En worktree och en `target/` per jobb.** Delade byggkataloger förstör för varandra.
- **Undvik dubbelarbete.** Innan du köar en granskning eller en åtgärd, kontrollera att ingen annan maskin redan kör en för samma PR och commit. Två granskare i en worktree skriver över varandra.
- **Anpassa jobbet efter maskinen.** Stora PR:ar (gater med 1,000+ teststeg, alltså tusen eller fler) hör hemma på de snabbaste maskinerna; små granskningar kan köras var som helst.
- **Hushålla med abonnemangen.** Ge varje AI-abonnemang en veckobudget och fördela den över veckan, så att en hektisk dag inte tömmer den; skicka billigt arbete (sortering av ärenden, genomgångar av issues, efterforskningar) till billigare modeller.

## Använda underagenter

- Låt **subagenter** köra grindar, granskningar och efterforskningar medan huvudsessionen fortsätter att planera; deras resultat kommer tillbaka som en kort sammanfattning.
- **Granska aldrig din egen ändring** med agenten som skrev den – en oberoende granskare hittar det som upphovsagentens kontext döljer.
- Använd den **starkare modellen för säkerhetskritiskt arbete** (verktygsbanor, postprocessorer, simulering, geometri) och billigare modeller för formaliakontroller och triage.
- Håll instruktionerna till subagenter specifika: ärendets eller PR:ens nummer, vad som ska kontrolleras och vad som inte får röras.

## Programmerar du inte? Så kan du hjälpa till utan en agent

### Ärendena är vår att göra-lista

Allt arbete med CamCraft finns som ett öppet [GitHub-ärende](https://github.com/NeoTech/Camcraft/issues): buggar, funktioner, efterforskningar, dokumentation. Det finns ingen separat färdplan. Det betyder att det är i ärendelistan som hjälpen gör nytta, även utan att du skriver kod:

- **Läs och kommentera.** "Jag ser det här också, på <machine>, i version X" eller en modell som visar problemet gör ett ärende lättare att åtgärda och flyttar upp det.
- **Skriv bra ärenden.** Använd mallarna (bugg, verktygsbana, UI/UX, funktion). En bra buggrapport innehåller: vad du gjorde, vad som hände, vad du förväntade dig, CamCraft-versionen, din maskin och ditt kontrollsystem samt projektfilen (`.cc`) eller modellen om du kan dela den. Ett problem per ärende.
- **Kontrollera rättningar.** När det står "fixed in PR #N" (rättat i den PR:en) i ett ärende är det verklig hjälp att prova rättningen på din maskin och kommentera resultatet.

### Bidra med konstruktioner

Testdetaljer är värdefulla: verkliga former hittar verkliga buggar. Om du konstruerar detaljer (i SolidCraft eller något annat CAD-program):

- Dela **dina egna** modeller, eller sådana vars licens tillåter det, i det ärende där de visar ett problem (bifoga en STEP-fil eller `.cc`-projektet med modellen).
- En detalj som "borde vara enkel, men CamCraft vägrar eller skär den fel" är den bästa sorten. Skriv vad du förväntade dig skulle hända.
- Ladda inte upp leverantörers CAD-filer eller nedladdade modeller vars licens förbjuder delning; beskriv formen i stället.

## Jag har en CNC-maskin – hur får jag den att fungera i CamCraft?

1. **Kontrollera vad som finns.** CamCraft levereras med maskinfiler i [`assets/machines/`](https://github.com/NeoTech/Camcraft/tree/main/assets/machines) och postprocessorer (G-kodsdialekter) i [`assets/posts/`](https://github.com/NeoTech/Camcraft/tree/main/assets/posts): Mach3, Mach4, LinuxCNC, grbl/grblHAL, Tormach PathPilot, Fanuc, Haas, Heidenhain, Sinumerik, Mazak med flera. Om ditt kontrollsystems dialekt finns där, välj en liknande maskinfil och ställ in ditt rörelseområde – du kan börja redan i dag.
2. **Om din CNC-maskin saknas**, öppna ett ärende (eller fråga på Discord) med titeln `Machine: <make model>` och ange:
   - kontrollsystemet och dess version (till exempel "Mach3", "LinuxCNC 2.9", "Fanuc 0i-MF");
   - rörelseområde i X, Y och Z, och tum eller mm;
   - spindelvarvtalets område, verktygsväxlare eller manuella verktygsbyten, kylmedel, sond;
   - vilka nollpunktsförskjutningar du använder (G54...);
   - ett kort program som man vet att kontrollsystemet accepterar och som du har skrivit för hand eller hämtat ur kontrollsystemets manual.
3. **Det första skäret är ett tomskär.** Kör varje nytt program ovanför detaljen (eller i kontrollsystemets simulator) innan du skär i metall eller trä, och rapportera vad kontrollsystemet gjorde – larm, raden där det stannade, allt oväntat.

## Renrum: vad vi får och inte får använda

CamCraft är ett renrumsprojekt: det byggs enbart på offentliga standarder, manualer för kontrollsystem och maskiner, allmän kunskap om skärande bearbetning och våra egna tester – aldrig på kod eller utdata från någon annan CAM-produkt. Det gör att projektet förblir fritt att använda och dela. I praktiken:

- **Välkommet:** dina egna modeller och projektfiler; program som du har skrivit för hand; manualer för kontrollsystem och maskiner; offentliga referenser för G-kod (RS-274, ISO 6983); mätningar och foton från din egen maskin.
- **Skicka inte:** G-kod eller postprocessorer som har producerats av ett annat CAM-program (till exempel Fusion 360 eller HSMWorks), deras verktygsbibliotek, skärmbilder av deras dialogrutor eller text som kopierats från deras hjälp. Inte ens som exempel på "så här borde det se ut" kan vi läsa det. Beskriv i stället det beteende du vill ha med egna ord.

## Din agent hjälper till med mer än kod

Fråga den, med vanliga ord, så snart något står i vägen:

- **Förklara ett steg.** "Vad ber den här granskningskommentaren mig att göra?", "Vad betyder det här felet?", "Gå igenom det här ärendet med mig."
- **Skärmbilder.** Den kan beskära en skärmbild till det område som är viktigt, eller rendera en CamCraft-panel utan fönster med hjälp av testramverket för användargränssnittet – praktiskt för de före- och efterbilder som en ändring i gränssnittet kräver.
- **Skriv ner det.** Gör om det du såg till en tydlig buggrapport, en PR-beskrivning eller en kommentar, med de uppgifter som granskarna letar efter.
- **Läsa manualen åt dig.** Hitta det avsnitt i kontrollsystemets manual som är viktigt, eller kontrollera ett kort G-kodsprogram rad för rad.
- **Kontrollera innan du skickar.** "Innehåller min PR-text allt som granskarna vill ha?"

## Om något är oklart

1. Fråga din agent först – den har läst projektets regler.
2. Fråga på [CamCrafts Discord](https://discord.gg/bBWjkAgX5). Ingen fråga är för liten.
3. Om den här sidan eller guiden är otydlig är det en bugg: säg till på Discord eller öppna ett ärende. Vi rättar hellre dokumentationen än förlorar en hjälpare.

## Vi är alla volontärer

Alla här bidrar med sin egen tid, och varje liten insats hjälper: en kommentar, ett test på din maskin, ett rättat stavfel, en modell som visar en bugg, en PR. Ha tålamod – en granskning kan ta några timmar eller en dag. Var vänlig – utgå från goda avsikter, tacka människor och låt återkopplingen handla om arbetet, inte om personen. Nya hjälpare är alltid välkomna.

## Vanliga frågor

**Jag kan inte Rust. Kan jag ändå hjälpa till?** Ja. Agenten skriver Rust-koden; du styr den, läser vad den säger att den har gjort och kontrollerar att resultatet gör det som ärendet begär. Mycket hjälp kräver ingen kod alls: att testa ett bygge på din riktiga maskin och ditt riktiga kontrollsystem, skicka en modell och G-koden som blev fel, kontrollera en postprocessor mot kontrollsystemets manual, prova en utgåva och berätta vad som förvirrade dig, eller förbättra guiden.

**AGENTS.md är lång. Måste jag läsa den?** Nej – din agent läser den. Börja med "Din första timme" ovan. När en granskning begär något framgår det av kommentaren vad och varför.

**Jag är orolig för att jag ska ha sönder något.** Du kan inte ha sönder `main`: varje ändring går via en PR, en granskning och testerna, och ingenting når en maskin utan det. Ett PR-utkast som inte leder någonstans kostar ingenting; stäng det och prova ett annat ärende.

**Min agent gick åt fel håll.** Stoppa den, titta på vad den har ändrat (`git diff`) och styr den antingen tillbaka eller börja om på en ny gren. Håll ärendena små: en bugg, en PR.

**Hur mycket kostar det, och hur lång tid tar det?** En liten rättning är vanligtvis en agentsession och en eller två timmar av din uppmärksamhet, utspridda över en dag (granskningen sker medan du gör annat). Välj till att börja med ärenden märkta `effort:low` eller `effort:medium`; de förbrukar minst av din AI-prenumeration.

**Min dator är liten eller långsam.** Arbeta med ett ärende i taget i ett enda worktree, installera sccache och ta bort worktrees när deras PR:er har slagits ihop. Att testa och rapportera hjälper lika mycket som kod.

**Jag har en CNC-maskin men ingen utvecklingsmiljö.** De som äger CNC-maskiner är några av de mest användbara hjälparna: riktiga kontrollsystem fångar det som tester inte kan. Se "Jag har en CNC-maskin" ovan och berätta på Discord vad du har; vi skickar små program att kontrollera (kör alltid tomskär eller torrkörning först).

**Det känns övermäktigt. Var ska jag ens börja?** Säg hej på Discord och berätta vad du har och vad du tycker om att göra. Någon kommer att visa dig en liten sak att börja med. Alla som bidrar här började med ett litet ärende.

## Var vi pratar

- [CamCrafts Discord](https://discord.gg/bBWjkAgX5) – frågor, testmaskiner, samordning.
- [craftydevs.org](https://www.craftydevs.org/) – CamCraft och SolidCraft, CAM- och CAD-paret med öppen källkod, med länkar till varje projekts webbplats, GitHub och statuspanel.

Tack till SolidCrafts guide för bidragsgivare, vars idéer "titta först på vad som är öppet", "igång på några minuter" och "första PR:en i en serie" vi har anpassat här (Apache-2.0).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fai-agents.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fai-agents.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fai-agents.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
