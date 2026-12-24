+++
title = "एजेंट से सब कुछ दोबारा जनरेट करें"
description = "MCP के ज़रिए प्रोग्राम का हर टूलपाथ एक ही अनडू स्टेप में दोबारा बनाएँ।"
weight = 4
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/automate/mcp-regenerate-all.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

[MCP सर्वर](@/guide/automate/mcp.md) से जुड़ा एजेंट पूरा प्रोग्राम दोबारा बना सकता है, जैसे ऐप में **Regenerate all** करता है:

```
generate { "all": true }
```

- प्रोग्राम का हर ऑपरेशन प्रोग्राम के क्रम में दोबारा जनरेट होता है, चाहे वह पहले से अद्यतन हो या नहीं।
- पूरी कॉल एक ही अनडू स्टेप है: एक `undo` पहले के सभी परिणाम लौटा देता है।
- अस्वीकार हुआ ऑपरेशन कॉल को नहीं रोकता। त्रुटि संदेश हर अस्वीकार ऑपरेशन का नाम एक-एक लाइन में देता है, फिर जनरेट हुए ऑपरेशनों के साथ `generated: A, B` देता है।
- `all` को `name` के साथ नहीं दिया जा सकता। `all: false` सादे `generate` जैसा ही है, जो पहले से अद्यतन ऑपरेशनों को छोड़ देता है।

**हेडलेस** मोड (`camcraft-cli mcp`) में कॉल बैकग्राउंड वर्कर पर चलती है, एक समय में एक ऑपरेशन, और आखिरी ऑपरेशन पूरा होने तक कुछ नहीं लिखती:

- कॉल के लिए `notifications/cancelled` डॉक्यूमेंट को जैसा था वैसा ही छोड़ देता है।
- कॉल चलते समय कोई एडिट या अनडू पूरी कॉल को रद्द कर देता है (`generate: regenerate all discarded: the document changed while it ran - nothing was written; run it again`)।
- इसके चलते समय दूसरा `generate` अस्वीकार कर दिया जाता है।

अटैच्ड मोड (`--connect`) में कॉल सिंक्रोनस रूप से चलती है।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fautomate%2Fmcp-regenerate-all.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fautomate%2Fmcp-regenerate-all.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
