+++
title = "इंस्टॉल करें"
description = "अपने कंप्यूटर के लिए एक फ़ाइल डाउनलोड करें और उसे चरण-दर-चरण इंस्टॉल करें।"
weight = 1
aliases = ["guide/install/"]
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

CamCraft परीक्षण के लिए 1.0 से पहले का सॉफ़्टवेयर है। धातु काटने से पहले, हर प्रोग्राम को अपनी मशीन के अपने सिमुलेशन में जाँचें और स्पिंडल बंद रखकर और Z ऊपर उठाकर उसका ड्राई-रन करें।

डाउनलोड करने के लिए आपको GitHub खाते की आवश्यकता नहीं है। [नवीनतम रिलीज़](https://github.com/NeoTech/Camcraft/releases/latest) खोलें, नीचे **Assets** सूची तक स्क्रॉल करें और एक फ़ाइल पर क्लिक करें। **Source code** नाम वाली दो फ़ाइलों को अनदेखा करें: वे प्रोग्रामरों के लिए हैं।

## मैं कौन-सी फ़ाइल डाउनलोड करूँ?

| आपका कंप्यूटर | यह फ़ाइल डाउनलोड करें | फिर |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, उदाहरण के लिए `camcraft-0.30.0-win-x64-setup.exe` | इस पर डबल-क्लिक करें और इंस्टॉलर के निर्देशों का पालन करें। |
| Apple Silicon वाला Mac (M1 या बाद का) | `camcraft-<version>-macos-arm64.dmg`, उदाहरण के लिए `camcraft-0.30.0-macos-arm64.dmg` | इसे खोलें और CamCraft को Applications में ड्रैग करें। |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, उदाहरण के लिए `camcraft-0.30.0-linux-x86_64.AppImage`, या Ubuntu अथवा Debian पर `.deb` | नीचे दिए गए Linux के चरण देखें। |

`<version>` रिलीज़ संख्या के स्थान पर लिखा गया है, जैसे `0.30.0`। आपकी फ़ाइल के नाम में यह संख्या होती है।

Intel Mac: अभी कोई तैयार डाउनलोड उपलब्ध नहीं है; [Discord](https://discord.gg/bBWjkAgX5) पर पूछें।

## Windows

1. `camcraft-<version>-win-x64-setup.exe` डाउनलोड करें।
2. इस पर डबल-क्लिक करें। यह केवल आपके उपयोगकर्ता के लिए इंस्टॉल होता है और एडमिनिस्ट्रेटर पासवर्ड नहीं माँगता।
3. Windows एक नीला **Windows protected your PC** (SmartScreen) बॉक्स दिखा सकता है, क्योंकि इंस्टॉलर नया है और अभी अधिक डाउनलोड नहीं हुआ है। **More info** पर क्लिक करें, फिर **Run anyway** पर। इसे तभी चलाएँ जब आपने इसे CamCraft के रिलीज़ पेज से डाउनलोड किया हो।
4. Start मेनू से **CamCraft** शुरू करें।

यदि ऐप शुरू होते समय बंद हो जाता है, डिस्प्ले फ़्रीज़ हो जाता है, या आपको किसी समस्या की रिपोर्ट करनी है, तो [Windows समस्या-निवारण](@/guide/reference/windows-troubleshooting.md) देखें।

## macOS

1. `camcraft-<version>-macos-arm64.dmg` डाउनलोड करें। यह Apple Silicon वाले Mac (M1 या बाद के) के लिए है।
2. इसे खोलें और `CamCraft.app` को Applications में ड्रैग करें।
3. Applications से CamCraft खोलें। यदि macOS कहता है कि वह ऐप की जाँच नहीं कर सकता या उसे ब्लॉक करता है, तो पहले एक बार ऐप खोलने का प्रयास करें। यदि आपको डाउनलोड पर भरोसा है, तो **System Settings → Privacy & Security** पर जाएँ, नीचे स्क्रॉल करें और **Open Anyway** चुनें। [पहली बार लॉन्च करने के लिए Apple के निर्देश](https://support.apple.com/en-us/102445) देखें।

Developer ID क्रेडेंशियल से बनाई गई रिलीज़ साइन और नोटराइज़ की हुई होती हैं। अन्य बिल्ड ad hoc साइनिंग का उपयोग करते हैं, इसी कारण macOS 15 या बाद का संस्करण ऊपर बताया गया चरण माँग सकता है।

## Linux

AppImage (कोई भी डिस्ट्रीब्यूशन; कुछ भी इंस्टॉल नहीं होता):

1. `.AppImage` फ़ाइल डाउनलोड करें।
2. अपने फ़ाइल मैनेजर में इस पर राइट-क्लिक करें, **Properties** चुनें, फिर **Permissions** चुनें, और फ़ाइल को प्रोग्राम के रूप में चलाने की अनुमति दें (डेस्कटॉप के अनुसार शब्द अलग हो सकते हैं)। टर्मिनल में फ़ाइल पर `chmod +x` चलाने से भी यही होता है।
3. फ़ाइल पर डबल-क्लिक करें, या इसे टर्मिनल से चलाएँ।

Ubuntu या Debian: `.deb` डाउनलोड करें, इसे अपने सॉफ़्टवेयर इंस्टॉलर से खोलें (या अपने पैकेज टूल से इंस्टॉल करें), फिर एप्लिकेशन मेनू से **CamCraft** शुरू करें, या `camcraft` चलाएँ।

## अन्य फ़ॉर्मेट

- **Windows पोर्टेबल zip:** इसे कहीं भी अनज़िप करें और `camcraft-ui.exe` चलाएँ।
- **Linux DEB या RPM:** पैकेज इंस्टॉल करें और एप्लिकेशन मेनू से **CamCraft** शुरू करें, या `camcraft` चलाएँ।
- **Linux TAR.GZ:** इसे एक्सट्रैक्ट करें और एक्सट्रैक्ट किए गए फ़ोल्डर से `./camcraft-ui` चलाएँ।
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, फिर `camcraft` चलाएँ।
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, फिर `flatpak run io.github.NeoTech.Camcraft`। पहली बार Freedesktop रनटाइम अलग से डाउनलोड होता है।
- **Arch Linux:** रिलीज़ से `pkg.tar.zst` इंस्टॉल करें, या रिपॉज़िटरी के `aur/` फ़ोल्डर में दी गई रेसिपी को `makepkg -si` से बिल्ड करें।
- **macOS ZIP:** DMG का उपयोग करने के बजाय इसे एक्सट्रैक्ट करें। ऐप `CamCraft.app/Contents/MacOS/camcraft-ui` से चलता है, और कमांड-लाइन टूल (`camcraft-cli`) तथा पोस्ट प्रोसेसर (`post`) उसी `MacOS` फ़ोल्डर में होते हैं। फ़ाइल `camcraft-<version>-macos-arm64.zip` है।
- यदि आप डाउनलोड को सत्यापित करना चाहें, तो `SHA256SUMS.txt` में हर फ़ाइल का चेकसम दिया गया है।

## आर्काइव में क्या है

पोर्टेबल आर्काइव में डेस्कटॉप ऐप (`camcraft-ui`), कमांड-लाइन टूल (`camcraft-cli`), स्टैंडअलोन पोस्ट प्रोसेसर (`post`) और ऐप के लिए आवश्यक एसेट होते हैं: पोस्ट प्रोसेसर, मशीन परिभाषाएँ, आइकन, फ़ॉन्ट और थीम। हर आर्काइव की `TESTING.md` में हाथ से किए जाने वाले परीक्षणों की जाँच-सूची है।

## सोर्स से बिल्ड करें

आपको Rust 1.95 या उससे नया संस्करण चाहिए।

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

कमांड लाइन का वर्णन, चलाए जा सकने वाले उदाहरणों के साथ, [कमांड लाइन](@/guide/automate/cli.md) में दिया गया है।

आगे: आपका पहला पार्ट, [पहली बार चलाना](@/guide/getting-started/first-run.md) में।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
