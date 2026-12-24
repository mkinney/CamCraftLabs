+++
title = "अक्सर पूछे जाने वाले प्रश्न"
description = "झटपट उत्तर और मदद कहाँ मिलेगी।"
weight = 7
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

## CamCraft Windows पर शुरू नहीं होता, या मेरा PC फ़्रीज़ हो जाता है। मुझे क्या आज़माना चाहिए?

[Windows समस्या निवारण](@/guide/reference/windows-troubleshooting.md) से शुरू करें। इसमें ग्राफ़िक्स बैकएंड के विकल्प, फ़्रीज़ होने वाले PC की जाँचें, और समस्या रिपोर्ट में क्या शामिल करना है, यह बताया गया है। अगर CamCraft कोई अस्वीकृति संदेश दिखाता है, तो उसे [समस्या निवारण](@/guide/reference/troubleshooting.md) में खोजें।

## मेरा पोस्ट किया हुआ प्रोग्राम किसी ऑनलाइन G-code व्यूअर में गलत दिखता है

पहले प्रोग्राम की तुलना CamCraft के टूलपाथ व्यू से करें। अगर टूलपाथ व्यू सही दिखता है, तो पोस्ट का बग रिपोर्ट करने से पहले अपने व्यूअर की सेटिंग जाँचें:

- **लेथ या डायमीटर मोड**: मिलिंग प्रोग्राम के लिए लेथ/डायमीटर मोड बंद करें (उदाहरण के लिए, NC Viewer में **Diameter Mode (Lathe)** X के मान आधे कर देता है और आर्क को बिगाड़ देता है)।
- **इकाइयाँ**: व्यूअर की इकाइयाँ (`mm` या `inch`) अपने पोस्ट आउटपुट के अनुसार रखें।
- **आर्क सेंटर मोड**: `G90.1` (एब्सोल्यूट) या `G91.1` (इन्क्रीमेंटल) को पोस्ट के आउटपुट के अनुसार रखें।

अगर वे सेटिंग जाँचने के बाद भी प्रोग्राम गलत दिखता है, तो अपनी बग रिपोर्ट में पोस्ट का नाम, प्रोजेक्ट फ़ाइल और पोस्ट किया हुआ G-code शामिल करें।

<a id="support-camcraft"></a>

## CamCraft को सहयोग दें

[GitHub Sponsors](https://github.com/sponsors/NeoTech) के ज़रिए CamCraft को सहयोग दें या [Ko-fi पर दान](https://ko-fi.com/camcraft) करें।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
