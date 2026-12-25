<!-- provenance: result of the web check of the doubtful Korean words (CamCraftLabs#1244); our own text. -->
# Doubtful words checked on the web: Korean

**Not natively reviewed.** The readers are Claude models: one found the page and proposed the word, a second one opened the same
place and checked the sense. Rules: [web-sources.md](web-sources.md) and
[the decision](../../docs/decisions/1244-web-check.md). Questions for a native reader: [questions/ko.md](questions/ko.md)
(25 cards).

| Terms looked up | 83 |
|---|---|
| have a word from two publishers (`high`) | 2 |
| from one publisher (`medium`) | 16 |
| only a translated page, a near sense or a weak page (`low`) | 55 |
| nothing found | 10 |
| pages and documents cited | 69 |

## What changed in the older rows

No older row changed. One new row was lowered after the review of the first head (CamCraftLabs#1244): rank 92,
skim, 2차 가공, KO-KOREASCIENCE-13, was medium and is `low` now, a near sense: the second machining only; a skim
pass can be the third or a later one. The rule is in `1244-web-check.md`.

Every new word is in `ko-web.tsv`.

## The hints of the second model

29 hints: 0 right, 21 partly right, 7 wrong, 1 open. *Partly*: the pages have another word, but nothing showed that
ours is wrong, or only one publisher has the other word. *Wrong*: the pages use our word. *Open*: no usable page.
The verdict is that of the second reader; where the first one saw it in another way, the last column says so.

### Wrong: the hint, not our word

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| infeed | 진입 | 인피드 (low), 절입 (low), 진입 (low) | 진입 is in real use for this sense, so the hint is not borne out. The TNC 640 thread turning cycle has Q467 진입각 = 'angle of infeed' (PDF p. 631) and 진입 없는 에어컷 수 = 'air cuts without infeed' (PDF p. 633). This is a translated manual that also uses 인피드 and 절입; the Korean-written Samsung patent has 절입량, so 절입 is the better first word. (First reader: partly.) |
| profile | 프로필 | 윤곽 (low), 프로파일 (low), 프로필 (low) | 프로필 is used for a geometric profile in the TNC7 cycles manual (PDF p. 672, 프로필의 데이텀, 프로필 프로그램), so it does not only mean a person's profile. It is a translation about wheel dressing, and the same page also has 프로파일. 프로파일 and 윤곽 are better supported for the part outline. (First reader: partly.) |
| dwell | 정지 시간 | 드웰 (low), 정지 시간 (low) | the TNC 640 manuals use 정지 시간 for 'dwell time' at the hole bottom (cycles, PDF p. 77) and in the dwell function (Klartext, PDF p. 422). It names the time; for the G04 command itself one page has 휴지(드웰), though that page is a private blog. |
| ball-nose | 볼 커터 | 볼 엔드밀 (medium), 볼 커터 (low), 볼-노즈 커터 (low) | HEIDENHAIN's Korean manuals use 볼 커터 for just this tool (TNC7 programming PDF p. 428, English: ball cutter). 볼 엔드밀 is still the better first word, seen in a tool maker's patent and a Korean company article. (First reader: partly.) |
| mirror | 미러링 | 대칭 복사 (low), 미러링 (low) | 미러링 is used for reflection in the HEIDENHAIN TNC7 manual (PDF p. 309, 327), and the Onshape mirror page says 미러링할 면. For the CAD copy, 대칭 복사 is the feature name and the closer word. (First reader: partly.) |
| feeder | 피더 | 압탕 (medium) | A Korean page on casting mold parts lists 피더 (Feeder), also called 덧쇳물, for large or strongly shrinking castings, so the casting sense exists. That page is a private blog; 압탕 is far better supported, by two society papers. (First reader: partly.) |
| material left | 잔삭 | 미절삭 체적 (medium), 잔삭 (low), 잔여 재료 (low) | HEIDENHAIN uses 잔삭 for the material left in corners (TNC640 cycles PDF p. 309), and the Ildo patent says 잔삭 제거. The word is ambiguous, since the same patent and a paper also use it for the operation; 미절삭 체적 or 잔여 재료 is clearer. (First reader: partly.) |

### Partly right

| Term | Word the hint calls bad | Words found | What the pages show |
|---|---|---|---|
| offset | 공구 길이 보정 | 오프셋 (medium), 공구 길이 보정 (low) | The hint is right that the word means only tool length compensation: TNC7 programming manual PDF p. 61, 'tool length compensation' in the English edition. It is a real control word for one kind of stored tool correction, so too narrow as the main word rather than false. 오프셋 is shown for curve and path offset in two Korean papers. (First reader: right.) |
| joint | 관절 | - | The hint's reason is too strong: a Korean LG patent (KR100451158B1) uses 관절 for robot joints, so it is not only anatomical. No page I read uses it for a CAD assembly joint or a weld joint; there I saw 조인트 (KR101291596B1) and 이음 (KR101409365B1). |
| round | 둥글기 | 라운딩 (low), 필렛 (low) | The hint's reason does not hold on what I read: a Korean drafting page (153lab.com/146, no named publisher, so weak) says 모서리의 둥글기 = 라운드(Round) and 구석의 둥글기 = 필렛(Fillet). So it can name an edge round, but alone it covers both convex and concave. 라운드 is the clearer word. The page of the Korean standard on this did not load. |
| flank | 이면 | 플랭크 (medium) | No page opened uses 이면 for a flank, and none shows that it is wrong or that it means the back of a workpiece. The pages do support the better words: 여유면(flank) in KR100673555B1, 여유면 in KR101029675B1, 플랭크 마모 in a KSPE paper title. 여유면 should lead. |
| balloon | 항목 번호 기호 | 부품 번호 (low), 풍선 (low) | No page opened uses 항목 번호 기호, so it has no support here, but nothing read shows it is wrong. Onshape's Korean help calls the symbol 설명선(풍선) or 풍선 and uses 항목 번호 for the number in the BOM table; the 153LAB page calls it 부품 번호 (Balloon). The proposed 품번기호 and 벌룬 were not met on these pages either. |
| engagement | 공구 물림 | 절입율 (low), 접촉각 (low) | 공구 물림 was not met in the Korean manuals searched or on the pages opened, so nothing shows its sense. The sources read use 공구 접촉각 (angle) and 절입율 (ratio); 절삭 접촉 was not seen. |
| construction line | 보조 직선 | 보조선 (low) | Onshape uses 보조선 throughout for exactly this meaning, so 보조선 is better supported. 보조 직선 was not met, which does not prove it wrong; 구성선 was not met either. |
| center mark | 중심 마크 | 센터마크 (low), 중심표시 (low) | The Onshape page itself uses 중심마크 once, next to 센터마크, 중심표시 and the more frequent 중심표식. So the word is not wrong, but the others are better supported. |
| multi-axis | 다중 축 | 다중 축 가공 (low), 다축 가공 (low), 다축가공 (low) | HEIDENHAIN writes 다중 축 가공 in a heading and in text, so the claim that 다축 is always used is false. 다축가공 is the chapter title there and Cimatron has 다축 가공, so 다축 is the better choice. |
| section view | 단면 보기 | 단면도 (low) | 단면도 is confirmed for this meaning by Onshape and a definition on itwiki. 단면 보기 was not met, but no page read shows that it is wrong. |
| smoothing | 평활 | 스무딩 (medium), 평활화 (low) | HEIDENHAIN uses 윤곽 평활 for contour smoothing in turning, so it is not only an electrical word, but that is another meaning. For the toolpath the Korean paper uses 스무딩, and 평활화 for the tool orientation. (First reader: right.) |
| outside diameter | 외부 직경 | 외경 (low), 외부 직경 (low) | Never used is false: HEIDENHAIN has Q542 외부 직경? and 외경(외부 직경), for a gear. 외경 is the main word in the same manual and on the Creallo page, so 외경 is better. |
| metric | 미터식 | 메트릭 (low), 미터법 (low) | All sources read say 미터법, some also 메트릭; 미터식 was not met. That favours 미터법 but does not show 미터식 to be wrong. |
| shut-off | 맞닿음면 | - | 맞닿음면 was not met, and neither were 터치면, 맞댐면 or 차단면. The only word read is 습합면 for the touching face of core and cavity, without a hole in the part. |
| sprue plate | 스프루 플레이트 | 고정측 설치판 (low), 상고정판 (low) | The articles name the nozzle-side plate 고정측 설치판 or 상고정판, but do not define it as the plate with nozzle seat and sprue. 스프루 플레이트 and 고정측 취부판 were not met. |
| flow leader | 유동 리더 | 플로리더 (low) | 플로우 리더 is confirmed with a clear explanation in a patent, and a blog has 플로리더. 유동 리더 and 유동 유도 리브 were not met; nothing read shows 유동 리더 to be wrong. |
| pour spout | 주입 깔때기 | - | The patent KR900000004Y1 does treat a funnel (깔대기) as a separate thing used as pouring cup, but its 주입컵 is a separate part too. The proposed 주입구 means the ingate in KR900009093B1, so it is ambiguous. |
| porosity | 기공률 | 기공 (medium) | 기공 is confirmed for the holes themselves (title and keyword 기공 결함 = porosity defect). 기공률 was not met on any page read, so its sense was not checked, but 기공 is the safe word. |
| flood coolant | 습식 절삭유 공급 | 일반 쿨런트 분사 (low) | 습식 절삭유 공급 was not met, and neither were 플러드 쿨런트 or 플러드 절삭유. The pages have only descriptions: 다량의 절삭유 and 일반 쿨런트 분사. (First reader: open.) |
| relation | 관계 | 관계식 (medium), 수식 (low) | The CAD magazine and the Creo course list use 관계식, and a CATIA blog uses 수식 for the formula and 연관관계 for the link. So 관계식 is better supported, but no page read shows that bare 관계 is wrong or that it means geometric constraints. |
| control dialect | 컨트롤러별 G코드 방언 | NC 구문 (low) | 방언 was not found in the Korean HEIDENHAIN manuals searched or in the G-code sentences reported from the one article opened, but not meeting it does not prove it wrong. No page read supports the proposed 형식 or 규격 in this sense either. (First reader: open.) |

### Open

jet lag (*제트 지연*).

## Texts of the guides to redo

None: no segment of the translated guides has a word that both readers call wrong and a better one with a source.

## Nothing found

joint, flute, skin, flush, start hole, parting, gauge length, shut-off, pour spout, jet lag.

These terms have no row: no usable page, or only a word that the page uses in another sense. A word can still exist.

## Notes

- The sentences that the readers saw are not committed, only the word and its place.
- Rows that are `low` because the word is narrower than the term, or one spelling of it, and would be the only word that the
  check accepts: nose *노오즈* (the other spelling is 노즈), spark gap
  *방전갭* (the other spelling is 방전 갭). Each was read in one paper title.
- No row rests on a site that refuses automated readers. The robots.txt files were compared after the reading: some pages of
  such sites had been opened by then. Their claims were removed, and the sites are named below.
- The text of a maker in several languages is mostly a translation. Such a page alone is `low`; it counts only as the second
  publisher beside a page written in the language. This holds for the free HEIDENHAIN and RÖHM manuals too, which were read
  beside their English editions.
- Claims of the first reader without a row, because the second one did not find the word there or could not open the page: 1.
- Left out: `capa.ai`, *와이어 가공(와이어 컷 방전가공)에 대해 궁금하신가요?*: robots.txt refuses automated reading.
- Left out: `decreyellow.co.kr`, *UG NX 평면 밀링 지오메트리·공구·절삭 패턴 설정법, 자동차 금형 CAM 입문자부터 실무자까지*: robots.txt refuses automated reading.
- Left out: `idmetal.co.kr`, *와이어컷팅과 슈퍼드릴 방전가공의 정밀 홀·형상 가공 기준*: the page shows signs of machine writing (repeated stock contrasts, generic FAQ, an English note that restates the Korean text).
- Left out: `jab-guyver.co.kr`, *CNC G코드와 M코드 차이점 및 명령어 기능*: robots.txt refuses automated reading.
- Left out: `patents.google.com`, *선삭에 의한 금속 가공물을 머시닝하는 방법 (KR20180063118A)*: put online by a third party, or a site for anybody's posts.
- Left out: `qkqeo.com`, *주형 각 부분의 명칭*: robots.txt refuses automated reading.
- Left out: `toolsite.co.kr`, *엔드밀 채터 원인과 해결 순서, 돌출·런아웃·절삭조건 점검*: the page shows signs of machine writing (constant hedging, invented examples, template tables); it names no company, only the site name 공구사이트.
- Left out: `www.daara.co.kr`, *4TCR, 4날 고속가공용 테이퍼 넥 코너 레디우스 엔드밀*: robots.txt refuses automated reading.
- Left out: `www.dris.or.kr`, *슈퍼 드릴*: robots.txt refuses automated reading.
- Left out: `www.kci.go.kr`, *모형 프로펠러 제작을 위한 과절삭이 없는 공구 경로 생성*: robots.txt refuses automated reading.
- Left out: `www.navimro.com`, *이스카, 절단인서트*: the page shows signs of machine writing: the shop itself labels the text 'AI로 자동생성된 컨텐츠입니다'.
- Left out: `www.prism21.co.kr`, *주조 불량은 왜 일어날까? 20가지의 원인과 방법 1*: the page shows signs of machine writing (reads like a machine translation from English).
- Left out: `yellowit.co.kr`, *NX CAM 가공 기능 총정리｜2.5축·3축·5축 밀링 라이선스 및 NX11부터 NX2606까지*: signs of machine writing (repeated boilerplate, garbled captions, formulaic FAQ) on a blog-like site, 노랗IT월드.
- The table of hints names patents by their number (KR...). The readers saw them on Google Patents, a third party's copy, so no row rests on them. That is why this language has few words from two publishers.
- The robots.txt files of `koreascience.kr`, `koreascience.or.kr`, `bluesystem.kr` and `www.osg.co.kr` did not answer on the day of
  the reading. On 2026-12-25 the first three were read, and they allow the cited pages; `www.osg.co.kr` has no such file (404).
