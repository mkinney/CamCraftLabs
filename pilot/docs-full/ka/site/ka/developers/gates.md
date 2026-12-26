+++
title = "სატესტო ბარიერები"
description = "ბარიერის სამი დონე, რომლებიც ლოკალურად cargo xtask gate ბრძანებით ეშვება."
weight = 3
+++

> **მუშაობა მიმდინარეობს.** ეს თარგმანის საცდელი ვერსიაა და არა ოფიციალური დოკუმენტაცია. ნამდვილი დოკუმენტაციისთვის გადადით მისამართზე <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> ეს გვერდი მანქანური თარგმანია. ის ჯერ არცერთ მშობლიურ ენაზე მოლაპარაკეს არ შეუმოწმებია. თუ ის განსხვავდება ინგლისური გვერდისგან, სწორია ინგლისური გვერდი. ამ ენის საამქრო ტერმინები ნაკლებად სანდოა, ვიდრე სხვა ენებისა.

ტესტები ლოკალურად ეშვება, ნებისმიერ ოპერაციულ სისტემაზე, workspace-ის `xtask/` crate-ის ერთი ბრძანებით: `cargo xtask gate <tier>`. არსებობს სამი დონე, ამიტომ ცვლილება არასოდეს ყოვნდება საათობით გაგრძელებული, მასთან დაუკავშირებელი ტესტების გამო. ცალკე მსუბუქი ნაკადი რევიუს ემსახურება.

| დონე | როდის | რას უშვებს | სამიზნე დრო |
|---|---|---|---|
| `quick` | ყოველი ცვლილებისას | მხოლოდ diff-ით შეხებული სატესტო ბინარული ფაილები და სატესტო ფუნქციები, debug რეჟიმში | 5 წუთი ან ნაკლები |
| `batch` | კომიტების პაკეტის წინ | ყველა debug ნაკრები ნელების გარდა, UI ნაკრებები და clippy | 20 წუთი ან ნაკლები |
| `release` | რელიზის ფორმირებისას | ყველაფერი, მათ შორის გამოტოვებული (ignored) მძიმე ნაკადები release რეჟიმში | რამდენი დროც დასჭირდება |

`cargo xtask gate light` უშვებს მძიმე ტესტების მსუბუქ ანალოგებს (უფრო მცირე სატესტო მონაცემები ან შემცირებული ნაკრებები) release რეჟიმში, რევიუსა და შერწყმის დროს.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

ჟურნალები იწერება `gate-logs/<tier>-<timestamp>/` საქაღალდეში. სკრიპტები `scripts/gate.ps1` (PowerShell) და `scripts/gate.sh` (bash) თხელი გარსებია, რომლებიც გამოძახებას `cargo xtask gate` ბრძანებას გადასცემს. თავად `cargo xtask gate` ბრძანება ერთნაირია Windows-ზე, macOS-სა და Linux-ზე.

## შეამოწმეთ ცვლილება და არა ყველაფერი

შესწორება მტკიცდება ტესტებით, რომლებიც მას აფიქსირებს და სათითაოდ ეშვება. მთელი ნაკრები მხოლოდ მაშინ ეშვება, როცა ცვლილება ამ ნაკრების მიერ დაფარულ ნაწილს ეხება; თითოეული ნაკრების თავსართში დასახელებულია მოდულები, რომლებსაც ის ფარავს (მისი ბარიერის რუკა), და `quick` ნაკრებებს ამ რუკების მიხედვით ირჩევს.

## სად ინახება ტესტები

- `crates/app/tests/`: აპლიკაციისა და ბრძანებების ტესტები, საერთო სატესტო მონაცემებით `tests/common/` საქაღალდეში.
- `crates/ui/tests/`: UI ტესტები, რომლებიც ნამდვილ აპლიკაციას უშვებს; გაუშვით ისინი სამუშაო საქაღალდით `crates/ui`.
- ყოველ სხვა crate-ს საკუთარი ტესტები აქვს. ინსტრუმენტის ტრაექტორიისა და G-კოდის ეტალონური შედეგები `tests/golden/` საქაღალდეში ინახება.
- ტესტები, რომლებიც debug რეჟიმში დაახლოებით ერთ წუთზე მეტხანს გრძელდება, მონიშნულია `#[ignore]` ატრიბუტით, მათი მძიმე ნაკადის დასახელებით, და release დონეზე ეშვება.
- UI-ის პიქსელური სნეპშოტები მხოლოდ release დონეზე ეშვება. pull request არასოდეს ცვლის სნეპშოტის PNG-ს; სტრუქტურული ტესტები ამოწმებს იმას, რასაც თითოეული სნეპშოტი იცავს, ტექსტის სახით, რომელიც ყველა ოპერაციულ სისტემაზე სწორია.

## GitHub Actions

Actions-ის წუთები ლიმიტირებულია და pull request თავისით არცერთ გაშვებას არ იწყებს. `main` ბრენჩში ყოველი push უშვებს batch დონეს საკუთარ სერვერზე განთავსებულ runner-ზე (`post-merge.yml`). `release.yml` აწყობს და აქვეყნებს რელიზს (და ამ საიტს) `vX.Y.0` ტეგიდან. ბრენჩზე ხელით დაწყებული ჩვეულებრივი გაშვება მხოლოდ შესამოწმებლად აწყობს და არაფერს აქვეყნებს; `vX.Y.0` ტეგზე ხელით დაწყებული გაშვება აქვეყნებს, ისევე როგორც `cut.yml`-ის ტეგის ეტაპი. `site/*` ბრენჩიდან `site_only` გაშვება საიტს რელიზის გარეშე განათავსებს. რელიზის ფორმირების workflow (`cut.yml`) და pull request-ების ტესტების გამშვები (`pr-test.yml`) ხელით ეშვება და საკუთარ სერვერზე განთავსებულ runner-ებს იყენებს.

---

**შემოგვთავაზეთ ცვლილება:** [გაასწორეთ თარგმანი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28ka%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) ან [გაასწორეთ ინგლისური ტექსტი](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28ka%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=ka&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
