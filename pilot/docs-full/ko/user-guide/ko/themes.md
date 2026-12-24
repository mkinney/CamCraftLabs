> **작업 중입니다.** 이것은 번역 미리보기이며 공식 문서가 아닙니다. 실제 문서는 <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>에서 확인하십시오.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/themes.md>.

# 테마 만들기

> 이 페이지는 기계 번역본입니다. 아직 원어민이 검토하지 않았습니다. 영어 페이지와 다른 부분이 있으면 영어 페이지가 맞습니다.

`assets/themes/theme.json.example`에는 테마 파일에서 설정할 수 있는 모든 설정이 나열되어 있습니다. 각 설정에는 기본값(어두운 테마)이 들어 있습니다.

1. `theme.json.example`을 같은 폴더에 `.json`으로 끝나는 새 이름으로 복사하십시오. 앱은 `.json` 파일만 목록에 표시하므로 예제 파일은 절대 표시되지 않습니다.
2. `descriptor.name`을 변경하십시오. `base`를 `dark` 또는 `light`로 설정하십시오.
3. 원하는 값을 변경하십시오. 변경하지 않을 설정은 삭제하십시오. 파일에서 생략한 설정은 `base`의 값을 유지합니다. 예외가 하나 있습니다. 뷰 큐브, 마커, 축, 호버 색상(`cube_edge`부터 `viewport_hover`까지)은 `viewport`를 따릅니다. `viewport`가 어두운 베이스에서 3D 뷰를 밝게 만들거나 밝은 베이스에서 어둡게 만들면, 파일에서 생략한 이 색상들은 각각 다른 쪽 내장 테마의 값을 사용합니다.
4. 테마 전환기에서 테마를 선택하십시오.

색상이 `#rrggbb` 또는 `#rrggbbaa` 형식이 아니거나, 설정 이름이 알려지지 않은 것이거나, 텍스트가 바탕색 위에서 읽을 수 없는 경우, 로더는 해당 파일을 거부하며 파일 이름을 알려 줍니다. 범위를 벗어난 지오메트리 값은 범위 안의 값으로 제한됩니다.

## 색상(`colors`)

| 설정 | 변경 대상 |
|---|---|
| `ink` | 창 및 패널 바탕 |
| `ink_alt` | 리본, 브라우저 및 헤더 바탕 |
| `well` | 입력 필드 및 빈 오목 영역 |
| `text` | 본문 텍스트 |
| `text_dim` | 보조 텍스트 |
| `text_faint` | 비활성 및 힌트 텍스트 |
| `border` | 영역 사이의 선 |
| `accent` | 선택 및 호버 강조색 |
| `accent_hover` | 포인터를 올렸을 때의 강조색 |
| `field_bg` | 입력 필드 바탕 |
| `field_hover` | 포인터 아래의 입력 필드 바탕 |
| `field_active` | 편집 중인 입력 필드 바탕 |
| `selection_bg` | 텍스트 선택 및 열린 목록의 강조 표시 |
| `selection_stroke` | 선택 항목의 윤곽 |
| `viewport` | 3D 뷰의 바탕 |
| `ribbon_ink` | 일반 리본 글리프의 잉크 색 |
| `handle_shade` | 이동 또는 회전 핸들, 해당 판독값, 원점 삼축 아래의 그림자 |
| `handle_text` | 3D 뷰에 있는 이동 또는 회전 핸들의 판독 텍스트 |
| `pick_rim` | 3D 뷰에서 선택한 점의 테두리 |
| `cube_edge` | 뷰 큐브 면과 탐색 버튼의 윤곽 |
| `cube_label` | 뷰 큐브 면의 레이블 |
| `cube_glyph_on` | 켜진 탐색 버튼의 글리프 |
| `cube_glyph_off` | 꺼진 탐색 버튼의 글리프 |
| `viewport_hint` | 3D 뷰 모서리의 조작 힌트 |
| `marker_stem` | 재생 중 공구 마커의 줄기 |
| `marker_ring` | 재생 중 공구 마커의 링 |
| `marker_dot` | 재생 중 공구 마커의 중심점 |
| `axis_x` | Axes 버튼과 핸들의 X축 |
| `axis_y` | Axes 버튼과 핸들의 Y축 |
| `axis_z` | Axes 버튼과 핸들의 Z축 |
| `viewport_hover` | 뷰 큐브의 호버 점과 가공된 부품에서 포인터를 올린 패싯 |
| `overlay_panel` | 3D 뷰 위에 표시되는 생성 진행 패널의 바탕 |
| `overlay_edge` | 생성 진행 패널의 윤곽 |
| `overlay_text` | 생성 진행 패널의 글자, 그리고 파일 끌어 놓기 안내의 테두리와 글자 |
| `overlay_track` | 생성 진행 막대의 트랙 |
| `drop_veil` | 파일을 창 위로 끌고 있는 동안 3D 뷰를 덮는 가림막 |
| `empty_hint` | 빈 3D 뷰의 글자 |
| `pick_halo` | 선택한 모서리 아래와, Geometry 목록의 행에 포인터를 올렸을 때 그 아래에 나타나는 어두운 후광 |
| `plate_hole` | 고정구 판의 구멍 십자 표시와 행·열 이름 |
| `plate_dowel` | 고정구 판의 맞춤핀 마름모 표시 |
| `gcode_line` | 선택한 G-code 줄의 이동을 3D 뷰에 표시한 것 |
| `tool_ground` | 공구, 홀더, 프로파일 미리보기의 바탕 |
| `tool_axis` | 공구 미리보기의 중심선 |
| `tool_grid` | 공구 프로파일 미리보기의 높이 눈금선 |
| `tool_flute` | 공구 미리보기의 절삭 구간 띠 |
| `tool_shank` | 공구 미리보기와 라이브러리 축소판의 섕크 |
| `tool_body` | 공구 또는 홀더 미리보기의 홀더 바디 |
| `tool_edge` | 공구 또는 홀더 미리보기의 윤곽 |
| `tool_holder` | 공구 프로파일과 공구 미리보기의 홀더 윤곽. 채우기는 이 색을 부분적으로 투명하게 한 것입니다 |
| `tool_note` | 공구 및 홀더 미리보기의 주석과 라벨 |
| `tool_dim` | 홀더 뷰와 측면 뷰의 치수선 |
| `thumb_flute` | 공구 라이브러리 축소판의 절삭부 |
| `tool_model_flute` | 3D 공구 미리보기의 절삭부(플루트), 조명에 따라 음영 처리됨 |
| `tool_model_shank` | 3D 공구 미리보기의 섕크, 조명에 따라 음영 처리됨 |
| `tool_model_holder` | 3D 공구 미리보기의 홀더, 조명에 따라 음영 처리됨 |
| `bad_ink` | 거부된 값 또는 작동할 수 없는 커터: 글자와 윤곽 |
| `warn_ink` | 공구 어셈블리의 경고 |
| `mount_axis` | 공구 바디 페이지의 스핀들 축과 선반의 축 방향 화살표 |
| `mount_radial` | 공구 바디 페이지의 선반 반경 방향 화살표 |
| `mount_tip` | 공구 바디 페이지의 공구 끝점 |
| `mount_origin` | 공구 바디 페이지의 모델 원점 고리 |
| `mount_hint` | 공구 바디 페이지의 선택 안내 글자 |
| `close_hover` | 떠 있는 창의 닫기 버튼에 포인터를 올렸을 때의 채우기 |
| `close_ink` | 포인터를 올린 닫기 버튼의 X 표시 |

테마는 의미를 전달하는 색은 설정하지 않습니다. 시뮬레이션의 판정 색(정상, 잔삭, 과절삭, 판정 안 함), 이동 종류(절삭 이송, 급속 이송, 플런지), 선택, 경계의 역할, 그리고 페이지의 경고, 오류, 누락 텍스트가 여기에 해당합니다. 각 색각 모드(뷰 환경설정, View preferences)에는 고유한 고정 색 세트가 있으며, 각 세트는 해당 색각에서 이 색들이 서로 구분되는지 시험을 거칩니다. 이러한 키가 있는 테마 파일은 "unknown token"(알 수 없는 토큰)과 함께 거부됩니다.

## 형상 치수(`geometry`, 포인트 단위)

UI 전체를 더 크게 또는 작게 하려면 이 크기들을 변경하지 마십시오. **Settings > Appearance > UI scale**(75 %~250 %)을 사용하거나 Ctrl+Plus, Ctrl+Minus, Ctrl+0을 사용하십시오. UI 배율은 글자, 아이콘, 간격을 함께 바꾸며, 앱은 이 값을 저장하여 다음 실행 때에도 그대로 적용합니다.

| 설정 | 변경 대상 | 범위 |
|---|---|---|
| `radius_widget` | 컨트롤과 리본 셀의 코너 반경 | 0~12 |
| `radius_window` | 창의 코너 반경 | 0~24 |
| `radius_menu` | 메뉴와 목록의 코너 반경 | 0~24 |
| `item_spacing_x`, `item_spacing_y` | 항목 사이의 간격 | 0~32 |
| `button_padding_x`, `button_padding_y` | 버튼 안쪽 여백 | 0~32 |
| `control_height` | 입력 필드의 최소 높이 | 12~64 |
| `row_height` | 브라우저 트리 행의 높이 | 12~64 |
| `cell_h` | 리본 셀의 높이 | 24~96 |
| `cell_w` | 리본 셀의 최대 너비 | 24~96 |
| `glyph_px` | 리본 아이콘의 한 변 길이 | 8~64 |
| `font_label` | 리본 아이콘 아래의 캡션 | 6~32 |
| `font_label_min` | 셀에 넣기에 너무 긴 리본 캡션의 최소 크기. `font_label`보다 커지는 일은 없습니다 | 6~32 |
| `font_caption` | 리본 그룹 캡션 | 6~32 |
| `font_row` | 브라우저 행 라벨 | 6~32 |
| `font_row_suffix` | 브라우저 행 접미사 | 6~32 |
| `ribbon_tab_h` | 리본 탭 행의 높이 | 12~48 |
| `ribbon_cell_top_gap` | 탭 행에서 셀까지의 간격 | 0~24 |
| `ribbon_caption_gap` | 셀 상자에서 캡션 행까지의 간격 | 0~24 |
| `ribbon_caption_row_h` | 캡션 행의 높이 | 12~48 |
| `ribbon_bottom_gap` | 캡션 행 아래의 간격 | 0~24 |
| `tree_glyph_px` | 브라우저 트리 아이콘의 한 변 길이 | 8~64 |
| `tree_inset_x` | 브라우저 트리 루트의 왼쪽 안여백 | 0~32 |
| `tree_indent` | 브라우저 트리의 각 단계별 들여쓰기 | 0~32 |
| `tree_eye_reserve` | 브라우저 행의 표시/숨기기 눈 아이콘에 확보하는 너비 | 12~64 |
| `tree_pad_x`, `tree_pad_y` | 브라우저 머리글과 행의 안쪽 여백 | 0~32 |
| `tree_suffix_gap` | 브라우저 행 라벨에서 접미사까지의 간격 | 0~32 |
| `tree_header_boost` | 브라우저 머리글 글꼴의 추가 크기 | 0~12 |
| `highlight_stroke_px` | 활성 구분선, 행 강조, 놓기 대상의 선 두께 | 0.5~8 |
| `window_margin` | 떠 있는 창의 가장자리와 내용 사이의 공간 | 0~24 |
| `status_h` | 하단 상태 표시줄의 높이 | 16~64 |
| `ribbon_tab_pad_x` | 리본 탭 이름 양옆의 공간 | 2~32 |
| `ribbon_tab_gap` | 두 리본 탭 사이의 간격 | 0~24 |
| `ribbon_tab_stroke` | 활성 리본 탭 밑줄의 두께 | 1~8 |

리본의 버튼과 그룹 라벨은 SolidCraft 키트 리본의 크기를 사용합니다(#5889). 설정 `cell_h`, `cell_w`, `glyph_px`, `font_label_min`, `ribbon_cell_top_gap`, `ribbon_caption_gap`, `ribbon_caption_row_h`, `ribbon_bottom_gap`는 여전히 테마 파일에서 불러오지만, 리본은 이 설정들을 사용하지 않습니다.

작업 탭 설정 `op_tab_h`, `op_tab_pad_x`, `op_tab_gap`, `op_tab_bottom_gap`, `op_tab_icon_px`, `op_tab_icon_gap`, `op_tab_radius`, `font_op_tab`는 더 이상 존재하지 않습니다(#5962). 이 설정이 있는 테마 파일도 여전히 불러올 수 있습니다. CamCraft는 이 설정들을 무시하고 각각을 알려 줍니다.

---

**수정 제안:** [번역 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20themes.md%20%28ko%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a) 또는 [영어 원문 수정](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20themes.md%20%28ko%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fthemes.md&language=ko&commit=97e7fdadf53e4e8cf4f4b11aa8395f0f7533d93a).
