+++
title = "ინსტალაცია"
description = "ჩამოტვირთეთ თქვენი კომპიუტერისთვის საჭირო ერთი ფაილი და დააინსტალირეთ, ნაბიჯ-ნაბიჯ."
weight = 1
aliases = ["guide/install/"]
+++

> **მუშაობა მიმდინარეობს.** ეს თარგმანის საცდელი ვერსიაა და არა ოფიციალური დოკუმენტაცია. ნამდვილი დოკუმენტაციისთვის გადადით მისამართზე <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> ეს გვერდი მანქანური თარგმანია. ის ჯერ არცერთ მშობლიურ ენაზე მოლაპარაკეს არ შეუმოწმებია. თუ ის განსხვავდება ინგლისური გვერდისგან, სწორია ინგლისური გვერდი. ამ ენის საამქრო ტერმინები ნაკლებად სანდოა, ვიდრე სხვა ენებისა.

CamCraft არის 1.0-მდელი პროგრამული უზრუნველყოფა ტესტირებისთვის. ლითონის ჭრამდე შეამოწმეთ ყოველი პროგრამა თქვენი დაზგის საკუთარ სიმულაციაში და საცდელად გაუშვით (dry run) გამორთული შპინდელითა და აწეული Z-ით.

ჩამოსატვირთად GitHub ანგარიში არ გჭირდებათ. გახსენით [უახლესი რელიზი](https://github.com/NeoTech/Camcraft/releases/latest), ჩადით **Assets** სიამდე და დააწკაპუნეთ ერთ ფაილზე. უგულებელყავით ორი ფაილი, სახელად **Source code**: ისინი პროგრამისტებისთვისაა.

## რომელი ფაილი ჩამოვტვირთო?

| თქვენი კომპიუტერი | ჩამოტვირთეთ ეს ფაილი | შემდეგ |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, მაგალითად `camcraft-0.30.0-win-x64-setup.exe` | ორჯერ დააწკაპუნეთ მასზე და მიჰყევით ინსტალატორს. |
| Mac Apple Silicon-ით (M1 ან უფრო ახალი) | `camcraft-<version>-macos-arm64.dmg`, მაგალითად `camcraft-0.30.0-macos-arm64.dmg` | გახსენით და CamCraft გადაათრიეთ Applications საქაღალდეში. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, მაგალითად `camcraft-0.30.0-linux-x86_64.AppImage`, ან `.deb` Ubuntu-სა თუ Debian-ზე | იხილეთ Linux-ის ნაბიჯები ქვემოთ. |

`<version>` აღნიშნავს რელიზის ნომერს, მაგალითად `0.30.0`. თქვენი ფაილის სახელში ეს ნომერი წერია.

Intel Mac-ები: მზა ჩამოსატვირთი ფაილი ჯერ არ არის; იკითხეთ [Discord](https://discord.gg/bBWjkAgX5)-ზე.

## Windows

1. ჩამოტვირთეთ `camcraft-<version>-win-x64-setup.exe`.
2. ორჯერ დააწკაპუნეთ მასზე. ის ინსტალირდება მხოლოდ თქვენი მომხმარებლისთვის და ადმინისტრატორის პაროლს არ ითხოვს.
3. Windows-მა შეიძლება აჩვენოს ლურჯი **Windows protected your PC** (SmartScreen) ფანჯარა, რადგან ინსტალატორი ახალია და ფართოდ ჩამოტვირთული არ არის. დააწკაპუნეთ **More info**, შემდეგ **Run anyway**. გაუშვით მხოლოდ იმ შემთხვევაში, თუ CamCraft-ის რელიზების გვერდიდან ჩამოტვირთეთ.
4. გაუშვით **CamCraft** Start მენიუდან.

თუ აპლიკაცია გაშვებისას იხურება, ეკრანი იყინება ან პრობლემის შესახებ შეტყობინება გჭირდებათ, იხილეთ [Windows-ის პრობლემების მოგვარება](@/guide/reference/windows-troubleshooting.md).

## macOS

1. ჩამოტვირთეთ `camcraft-<version>-macos-arm64.dmg`. ის განკუთვნილია Apple Silicon Mac-ებისთვის (M1 ან უფრო ახალი).
2. გახსენით და `CamCraft.app` გადაათრიეთ Applications საქაღალდეში.
3. გახსენით CamCraft Applications საქაღალდიდან. თუ macOS გაცნობებთ, რომ აპლიკაციის შემოწმება არ შეუძლია, ან დაბლოკავს მას, ჯერ ერთხელ სცადეთ აპლიკაციის გახსნა. თუ ჩამოტვირთულ ფაილს ენდობით, გადადით **System Settings → Privacy & Security**-ში, ჩადით ქვემოთ და აირჩიეთ **Open Anyway**. იხილეთ [Apple-ის ინსტრუქცია პირველი გაშვებისთვის](https://support.apple.com/en-us/102445).

Developer ID სერტიფიკატით აგებული რელიზები ხელმოწერილი და ნოტარიზებულია. სხვა ანაწყობები ad hoc ხელმოწერას იყენებს, ამიტომ macOS 15-მა ან უფრო ახალმა შეიძლება ზემოთ აღწერილი ნაბიჯი მოითხოვოს.

## Linux

AppImage (ნებისმიერი დისტრიბუცია; არაფერი ინსტალირდება):

1. ჩამოტვირთეთ `.AppImage` ფაილი.
2. ფაილების მენეჯერში დააწკაპუნეთ მასზე მარჯვენა ღილაკით, აირჩიეთ **Properties**, შემდეგ **Permissions** და დართეთ ნება ფაილის პროგრამად გაშვებას (ფორმულირება სამუშაო გარემოს მიხედვით განსხვავდება). ტერმინალში ფაილზე `chmod +x` იმავეს აკეთებს.
3. ორჯერ დააწკაპუნეთ ფაილზე ან გაუშვით ტერმინალიდან.

Ubuntu ან Debian: ჩამოტვირთეთ `.deb`, გახსენით პროგრამების ინსტალატორით (ან დააინსტალირეთ პაკეტების ინსტრუმენტით), შემდეგ გაუშვით **CamCraft** აპლიკაციების მენიუდან ან შეასრულეთ `camcraft`.

## სხვა ფორმატები

- **Windows-ის პორტატული zip:** ამოაარქივეთ სადმე და გაუშვით `camcraft-ui.exe`.
- **Linux DEB ან RPM:** დააინსტალირეთ პაკეტი და გაუშვით **CamCraft** აპლიკაციების მენიუდან ან შეასრულეთ `camcraft`.
- **Linux TAR.GZ:** ამოაარქივეთ და ამოარქივებული საქაღალდიდან გაუშვით `./camcraft-ui`.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, შემდეგ გაუშვით `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, შემდეგ `flatpak run io.github.NeoTech.Camcraft`. Freedesktop-ის runtime გარემო პირველ ჯერზე ცალკე ჩამოიტვირთება.
- **Arch Linux:** დააინსტალირეთ `pkg.tar.zst` რელიზიდან, ან ააგეთ რეცეპტი რეპოზიტორიის `aur/` საქაღალდეში `makepkg -si` ბრძანებით.
- **macOS ZIP:** DMG-ის გამოყენების ნაცვლად ამოაარქივეთ ის. აპლიკაცია ეშვება `CamCraft.app/Contents/MacOS/camcraft-ui`-დან, ხოლო ბრძანების ხაზის ინსტრუმენტი (`camcraft-cli`) და პოსტპროცესორი (`post`) იმავე `MacOS` საქაღალდეშია. ფაილია `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` შეიცავს თითოეული ფაილის საკონტროლო ჯამს, თუ გსურთ ჩამოტვირთული ფაილის შემოწმება.

## რა არის არქივებში

პორტატული არქივები შეიცავს დესკტოპ აპლიკაციას (`camcraft-ui`), ბრძანების ხაზის ინსტრუმენტს (`camcraft-cli`), დამოუკიდებელ პოსტპროცესორს (`post`) და აპლიკაციისთვის საჭირო რესურსებს: პოსტპროცესორებს, დაზგების აღწერებს, ხატულებს, შრიფტებსა და თემებს. თითოეულ არქივში `TESTING.md` ჩამოთვლის ხელით ტესტირების შემოწმებებს.

## აგება საწყისი კოდიდან

გჭირდებათ Rust 1.95 ან უფრო ახალი.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

ბრძანების ხაზი, გასაშვები მაგალითებით, აღწერილია აქ: [ბრძანების ხაზი](@/guide/automate/cli.md).

შემდეგი: თქვენი პირველი დეტალი, [პირველი გაშვება](@/guide/getting-started/first-run.md).

---

**შემოგვთავაზეთ ცვლილება:** [გაასწორეთ თარგმანი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ka%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ან [გაასწორეთ ინგლისური ტექსტი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ka%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
