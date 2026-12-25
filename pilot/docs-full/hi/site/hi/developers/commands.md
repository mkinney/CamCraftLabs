+++
title = "कमांड और अनडू"
description = "दस्तावेज़ में हर बदलाव एक ऐसा कमांड है जिसे अनडू किया जा सकता है।"
weight = 2
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/commands.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

## हर चीज़ एक कमांड है

दस्तावेज़ में बदलाव कभी भी UI से किसी फ़ील्ड में सीधे लिखकर नहीं होता। वह एक **कमांड** होता है: एक ऐसी वैल्यू जो जानती है कि खुद को ECS world पर कैसे लागू करना है और खुद को ठीक-ठीक कैसे उलटना है।

```rust
pub trait Command {
    /// Forward effect.
    fn apply(&self, world: &World);
    /// Exact inverse of `apply`.
    fn invert(&self, world: &World);
}
```

हिस्ट्री (`crates/app/src/commands/mod.rs` में `History`) चलाए गए कमांड का एक रैखिक अनडू/रीडू स्टैक है, और अनडू (Ctrl+Z, macOS पर Cmd+Z) तथा रीडू (Ctrl+Y, macOS पर Cmd+Y) क्या कर सकते हैं, इसका यही एकमात्र प्रामाणिक स्रोत है। नया कमांड चलाने से रीडू स्टैक साफ़ हो जाता है। हिस्ट्री पिछली सेव के समय की गहराई भी याद रखती है, इसलिए सेव किए गए बिंदु तक अनडू करने पर दस्तावेज़ फिर से क्लीन (बिना बदलाव वाला) हो जाता है।

उदाहरण: `CreateOperation`, `DeleteOperation`, `ChangeTool`, `EditOperationParams`, `SetStock`, `SelectEntity`, `ActivateSetup`, `LoadMachine`, `SetUnits`। अस्थायी व्यू स्थिति (होवर, कैमरा, ड्रैग प्रीव्यू, सिमुलेशन की प्लेबैक स्थिति) इमीडिएट-मोड में होती है और उसे अनडू नहीं किया जा सकता।

## निर्माण के समय जाँच

कमांड अपना इनपुट बनते समय जाँचती है, चलते समय नहीं। गलत बना स्टॉक, खाली सेटअप नाम या कुछ न बदलने वाला परिवर्तन ऐसे `CommandError` के साथ अस्वीकार किया जाता है जो समस्या का नाम बताता है, इसलिए खराब इनपुट इतिहास में कभी नहीं पहुँचता, और `apply` / `invert` सीधे-सादे लेखन हैं जो बीच रास्ते में विफल नहीं हो सकते।

## कमांड के साथ MCP टूल भी आता है

`camcraft-cli mcp` एक Model Context Protocol सर्वर चलाता है जिससे कोई AI एजेंट CamCraft को चला सकता है; इसके टूल (`crates/app/src/mcp/` में) वही undo की जा सकने वाली कमांड बुलाते हैं जो GUI इस्तेमाल करता है। इसे चलाने और इस्तेमाल करने का तरीका [AI एजेंट (MCP) गाइड](@/guide/automate/mcp.md) में है। उपयोगकर्ता के लिए कमांड जोड़ने वाला पुल रिक्वेस्ट उसका MCP टूल भी जोड़ता है, या उसके लिए एक फ़ॉलो-अप इश्यू दर्ज करता है।

## हटाने पर सब कुछ मुक्त होता है

किसी एंटिटी को हटाने पर उससे जुड़ा हर संसाधन मुक्त हो जाता है, उदाहरण के लिए हटाए गए ऑपरेशन के कैश किए हुए टूलपाथ और रेस्ट-मटीरियल मेश। लीक को गंभीर बग माना जाता है।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcommands.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcommands.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcommands.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
