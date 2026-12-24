+++
title = "टेस्ट गेट"
description = "गेट के तीन स्तर, cargo xtask gate से स्थानीय रूप से चलाए जाते हैं।"
weight = 3
+++

> **काम जारी है।** यह अनुवाद का पूर्वावलोकन है, आधिकारिक दस्तावेज़ नहीं। असली दस्तावेज़ों के लिए <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md> पर जाएँ।
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> यह पेज मशीनी अनुवाद है। किसी मूल भाषी ने अभी तक इसकी जाँच नहीं की है। यदि यह अंग्रेज़ी पेज से अलग है, तो अंग्रेज़ी पेज सही है।

टेस्ट स्थानीय रूप से, किसी भी OS पर, वर्कस्पेस के `xtask/` क्रेट की एक ही कमांड से चलते हैं: `cargo xtask gate <tier>`। तीन स्तर हैं, इसलिए कोई परिवर्तन असंबंधित टेस्टों के घंटों के कारण कभी नहीं अटकता। रिव्यू के लिए एक अलग हल्की लेन है।

| स्तर | कब | क्या चलाता है | लक्ष्य |
|---|---|---|---|
| `quick` | हर परिवर्तन | केवल वे टेस्ट बाइनरी और टेस्ट फ़ंक्शन जिन्हें diff छूता है, debug में | 5 मिनट या कम |
| `batch` | कमिट के एक बैच से पहले | धीमे सूट छोड़कर हर debug सूट, UI सूट, और clippy | 20 मिनट या कम |
| `release` | रिलीज़ कट पर | सब कुछ, ignore की गई भारी लेन सहित, release मोड में | जितना समय लगे |

`cargo xtask gate light` भारी टेस्टों के हल्के जुड़वाँ संस्करण (छोटे टेस्ट डेटा या घटाए हुए सेट) release मोड में, रिव्यू और मर्ज के समय चलाता है।

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

लॉग `gate-logs/<tier>-<timestamp>/` में जाते हैं। स्क्रिप्ट `scripts/gate.ps1` (PowerShell) और `scripts/gate.sh` (bash) पतले रैपर हैं जो काम `cargo xtask gate` को सौंपते हैं। `cargo xtask gate` कमांड खुद Windows, macOS और Linux पर एक जैसी है।

## परिवर्तन को टेस्ट करें, हर चीज़ को नहीं

किसी फ़िक्स को वे टेस्ट साबित करते हैं जो उसे पक्का करते हैं, और वे एक-एक करके चलाए जाते हैं। पूरा सूट तभी चलता है जब परिवर्तन उस सूट के दायरे वाली चीज़ को छूता है; हर सूट के हेडर में उसके दायरे के मॉड्यूल के नाम होते हैं (उसका गेट मैप), और `quick` इन्हीं मैप से सूट चुनता है।

## टेस्ट कहाँ रहते हैं

- `crates/app/tests/`: ऐप और कमांड के टेस्ट, जिनके साझा फ़िक्सचर `tests/common/` में हैं।
- `crates/ui/tests/`: UI टेस्ट जो असली ऐप शुरू करते हैं; इन्हें वर्किंग डायरेक्टरी `crates/ui` के साथ चलाएँ।
- बाकी हर क्रेट के अपने टेस्ट होते हैं। टूलपाथ और G-code के गोल्डन आउटपुट `tests/golden/` के अंदर रहते हैं।
- debug में लगभग एक मिनट से अधिक लेने वाले टेस्टों पर `#[ignore]` लगाया जाता है, उनकी भारी लेन के नाम के साथ, और वे release स्तर में चलते हैं।
- UI पिक्सेल स्नैपशॉट केवल release स्तर में चलते हैं। पुल रिक्वेस्ट किसी स्नैपशॉट PNG को कभी नहीं बदलता; स्ट्रक्चरल टेस्ट हर स्नैपशॉट जिस चीज़ की रक्षा करता है उसे ऐसे टेक्स्ट के रूप में जाँचते हैं जो हर OS पर सही रहता है।

## GitHub Actions

Actions के मिनट बजट में बँधे हैं, और पुल रिक्वेस्ट अपने-आप कोई रन शुरू नहीं करता। `main` पर हर push एक self-hosted रनर पर batch स्तर चलाता है (`post-merge.yml`)। `release.yml` किसी `vX.Y.0` टैग से रिलीज़ (और यह साइट) बिल्ड और प्रकाशित करता है। किसी ब्रांच पर हाथ से शुरू किया गया सादा रन जाँच के तौर पर बिल्ड करता है और कुछ प्रकाशित नहीं करता; `vX.Y.0` टैग पर हाथ से शुरू किया गया रन प्रकाशित करता है, जैसा `cut.yml` का tag चरण करता है। `site/*` ब्रांच से `site_only` रन बिना रिलीज़ के साइट को डिप्लॉय करता है। कट वर्कफ़्लो (`cut.yml`) और पुल रिक्वेस्ट टेस्ट रनर (`pr-test.yml`) हाथ से शुरू किए जाते हैं और self-hosted रनर इस्तेमाल करते हैं।

---

**बदलाव का सुझाव दें:** [अनुवाद ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28hi%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218) या [अंग्रेज़ी पाठ ठीक करें](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28hi%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=hi&commit=7b82217c0dd57fa55c6a53235b818b4343225218)।
