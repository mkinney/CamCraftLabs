+++
title = "Vanliga frågor"
description = "Snabba svar och var du hittar hjälp."
weight = 7
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

## CamCraft startar inte i Windows, eller så fryser datorn. Vad ska jag prova?

Börja med [Felsökning i Windows](@/guide/reference/windows-troubleshooting.md). Där förklaras alternativen för grafikbackend, kontroller för en dator som fryser och vad en problemrapport ska innehålla. Om CamCraft visar ett vägransmeddelande, slå upp det i [Felsökning](@/guide/reference/troubleshooting.md).

## Mitt postprocessade program ser fel ut i en G-kodsvisare på nätet

Jämför först programmet med vyn av verktygsbanan i CamCraft. Om vyn av verktygsbanan ser rätt ut, kontrollera inställningarna i visaren innan du rapporterar ett fel i postprocessorn:

- **Svarv- eller diameterläge**: stäng av svarv-/diameterläget för program för fräsning (till exempel halverar **Diameter Mode (Lathe)** i NC Viewer X-värdena och förvränger bågar).
- **Enheter**: ställ in visarens enheter (`mm` eller `inch`) så att de stämmer med utdata från din postprocessor.
- **Läge för bågcentrum**: ställ in `G90.1` (absolut) eller `G91.1` (inkrementellt) så att det stämmer med det som postprocessorn skriver ut.

Om programmet fortfarande ser fel ut efter att du har kontrollerat de inställningarna, ange postprocessorns namn, projektfilen och den postprocessade G-koden i din felrapport.

<a id="support-camcraft"></a>

## Stöd CamCraft

Stöd CamCraft via [GitHub Sponsors](https://github.com/sponsors/NeoTech) eller ge en [donation på Ko-fi](https://ko-fi.com/camcraft).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
