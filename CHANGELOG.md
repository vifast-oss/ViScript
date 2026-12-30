<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nhật ký phát hành (CHANGELOG)

Tóm tắt theo mốc phát hành. Chi tiết kỹ thuật nằm ở `docs/SPEC.md`, `docs/COMPATIBILITY.md` và lịch sử commit.

## v0.91.0 — 2026-12-30

- **Bốn tính năng lớn** (`ST-1706`..`ST-1709`, `VD-1207`..`VD-1210`, `ADR-122`..`ADR-125`; `API-STD = 685/36`, `685 = 286 Result + 70 Option + 329 không kênh`; additive, không phá vỡ tương thích, không `vis migrate`; chỉ tag `v0.91.0`, không `1.0.0`):
  - **`std/decimal`** (`ST-1706`, `VD-1207`, `ADR-122`): module thứ 36, 16 hàm (`parse`/`from_int`/`from_parts`/`to_str`/`to_float`/`add`/`sub`/`mul`/`div`/`round`/`neg`/`abs`/`cmp`/`is_zero`/`scale`/`mantissa`) trên bản ghi dựng sẵn `Decimal { mantissa: int, scale: int }`, giá trị `mantissa / 10^scale`, scale `0..=18`, chuẩn hoá bỏ số 0 thừa, làm tròn nửa ra xa 0, tràn/chia 0/sai dữ liệu ⇒ `Err(Error)` (không trap/panic); chưa literal/operator hạng nhất.
  - **HTTP multipart nhị phân** (`ST-1707`, `VD-1208`, `ADR-123`): `http.parse_multipart_bytes(str, bytes) -> Result[list[MultipartPart], Error]` và `http.multipart_encode(list[MultipartPart], str) -> Result[bytes, Error]`, bản ghi `MultipartPart { name, filename, content_type, body: bytes }`, giữ nguyên byte, trần 8 MiB/1024 phần, boundary/CTL hợp lệ; `parse_multipart` văn bản cũ giữ nguyên.
  - **GET bytes theo redirect** (`ST-1708`, `VD-1208`, `ADR-124`): `http.get_resp_bytes_redirect(str)`/`http.get_resp_bytes_redirect_timeout(str, int) -> Result[HttpRespBytes, Error]` theo tối đa 5 redirect, trả map mã cuối kể cả 4xx/5xx/304, gzip chỉ 2xx, thiếu `Location` trả mã gốc, quá 5 ⇒ `Err`, H1/H2 sync + async `DayDuBytes.theo_huong`, cap fail-closed.
  - **Nhãn vòng lặp** (`ST-1709`, `VD-1209`, `ADR-125`): `ten: for/while/loop ...` với `break ten`/`continue ten`; kiểm tĩnh nhãn phải đang mở trong cùng hàm, parity interp ≡ VM, giữ ngữ nghĩa `defer`/`scope`; VM `loop_ends` lưu `(iter_len, la_vong)` để `continue` nhãn cắt iterator vòng trong.
- **Kiểm chứng**: test parity `st1706_decimal_parity`, `st1707_multipart_bytes_parity`, `st1709_nhan_vong_break_continue_parity` + lỗi tĩnh nhãn lạ; `vis-http --lib` redirect sync/async mock; `vis-runtime --lib`, `vis-interp --lib`, `vis-vm --lib`, `vis-types --test types_it` PASS; tài liệu 5 ngữ/reference 5 ngữ 685/36 + upgrade guide `docs/vi/nang-cap-0.90-tinh-nang-0.91.md`.
- **Bất biến**: `API-STD = 685` hàm / **36 module**, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới, ghim `rusqlite =0.37.0`; cache label `0.91.0+v091-2026-12-30-0.91-decimal-multipart-redirect-labels`.

## v0.90.0 — 2026-12-26

- **Mở rộng đường nhanh `bytes` cho so khớp/affix và hoa-thường ASCII** (`ST-1703`/`VD-1204`, `ADR-121`): `bytes_contains_nhanh` thêm `eq_ignore_ascii_case`/`strip_prefix`/`strip_suffix`/`remove_prefix`/`remove_suffix`, `coll_nhanh` thêm `bytes.to_ascii_lowercase`/`to_ascii_uppercase`; test `st1703_bytes_affix_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: bytesaffix 293→148 ms (−49,49%, 145 ms), strreplace −3,57% (2 ms), collops +4,55% (3 ms), strmisc +2,11% (2 ms), strsplit −1,68% (3 ms), strlookup +1,35% (3 ms), listmap +1,17% (2 ms), bytesidx +0,89% (1 ms), bytesops 0,00%, strparse −1,32% (2 ms), strmeta 0,00%, strupplow −1,89% (1 ms), strtrims −2,17% (1 ms), strpreds/strascii/strstarts 0,00%, strends −1,82% (1 ms), strcontains 0,00%, listbench47 −0,93% (1 ms), showbench46 −1,11% (4 ms layout), pushbench +1,28% (1 ms), setaddbench 0,00%, mapinsbench +2,99% (2 ms), opt-bench −4,17% (1 ms), mapbench 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.89-baffix-0.90.md`.

## v0.89.0 — 2026-12-26

- **Đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số** (`ST-1700`/`VD-1202`, `ADR-120`): `str_thay_nhanh` (`goi_ham_str.rs`, gọi từ `eval_call`) eval `from`/`to` một lần, `replace` mọi lần không chồng lấn, `replace_first`/`replace_last`, `from` rỗng đúng Rust, kiểm trần `STR_MAX_BYTES` như `kiem_ket_thay` (vượt trần/sai kiểu rơi `builtin::method`); test `st1700_str_replace_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strreplace 123→56 ms (−54,47%, 67 ms), collops −2,94% (2 ms), strmisc −1,04% (1 ms), strsplit +1,13% (2 ms), strlookup −0,89% (2 ms), listmap −1,14% (2 ms), bytesidx 0,00%, bytesops −1,35% (1 ms), strparse +2,01% (3 ms), strmeta 0,00%, strupplow −1,89% (1 ms), strtrims +2,22% (1 ms), strpreds/strascii 0,00%, strstarts −1,82% (1 ms), strends/strcontains 0,00%, listbench47 +0,93% (1 ms), showbench46 +0,82% (3 ms layout), pushbench −1,27% (1 ms), setaddbench −2,50% (1 ms), mapinsbench −4,29% (3 ms), opt-bench/mapbench 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.88-replace-0.89.md`.

## v0.88.0 — 2026-12-26

- **Đường nhanh phương thức không đối số `map`/`list`/`bytes`** (`ST-1697`/`VD-1200`, `ADR-119`): helper `coll_nhanh` (`goi_ham_coll.rs`, gọi từ `eval_call`) cho `map.keys`/`map.values` (thứ tự chèn), `list.reverse` (CoW), `bytes.hex`/`bytes.list`/`bytes.reverse`; test `st1697_coll_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: collops 137→68 ms (−50,36%, 69 ms), strmisc +1,04% (1 ms), strsplit −1,13% (2 ms), strlookup +1,36% (3 ms), listmap −1,70% (3 ms), bytesidx +2,80% (3 ms), bytesops +1,37% (1 ms), strparse +1,38% (2 ms), strmeta +2,33% (1 ms), strupplow +1,92% (1 ms), strtrims −2,17% (1 ms), strpreds/strascii 0,00%, strstarts −1,82% (1 ms), strends −1,79% (1 ms), strcontains −3,09% (3 ms), listbench47 −0,93% (1 ms), showbench46 −2,20% (8 ms layout), pushbench +3,95% (3 ms), setaddbench +2,56% (1 ms), mapinsbench +2,99% (2 ms), opt-bench/mapbench 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.87-coll-0.88.md`.

## v0.87.0 — 2026-12-26

- **Gom đường nhanh `str` vào `goi_ham_str.rs` + thêm `split`/`trim*_matches`/`lines`/`split_whitespace`** (`ST-1694`/`VD-1198`, `ADR-118`): chuyển 5 helper `str_*_nhanh` khỏi `goi_ham.rs`; `str_nhanh` thêm `split` (sep rỗng tách scalar đúng VS) và `trim_matches`/`trim_start_matches`/`trim_end_matches` (tập scalar đúng VS); `str_meta_nhanh` thêm `lines`/`split_whitespace`; test `st1694_str_split_trim_matches_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strmisc 204→97 ms (−52,45%, 107 ms), strsplit +2,91% (5 ms), strlookup +2,14% (5 ms), listmap +2,38% (4 ms), bytesidx +0,94% (1 ms), bytesops −1,35% (1 ms), strparse +2,10% (3 ms), strmeta −2,22% (1 ms), strupplow/strtrims/strpreds/strascii/strstarts/strends 0,00%, strcontains +1,09% (1 ms), listbench47 0,00%, showbench46 −1,11% (4 ms layout), pushbench +1,23% (1 ms), setaddbench/mapinsbench/mapbench 0,00%, opt-bench −4,17% (1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.86-misc-0.87.md`.

## v0.86.0 — 2026-12-26

- **Mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`** (`ST-1691`/`VD-1196`, `ADR-117`): `str_nhanh` (`goi_ham_str.rs`, gọi từ `eval_call`) thêm 5 nhánh (eval arg một lần, `remove_*` không khớp/rỗng ⇒ nguyên chuỗi, `split_once`/`rsplit_once` `Option[list[str]]` đúng 2 phần, `matches` không chồng lấn/needle rỗng đúng Rust); test `st1691_str_split_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strsplit 281→174 ms (−38,08%, 107 ms), strlookup 0,00%, listmap −1,75% (3 ms), bytesidx −0,93% (1 ms), bytesops +1,37% (1 ms), strparse −2,05% (3 ms), strmeta −2,33% (1 ms), strupplow/strtrims/strpreds 0,00%, strascii +2,17% (1 ms), strstarts 0,00%, strends +5,26% (3 ms), strcontains 0,00%, listbench47 −0,93% (1 ms), showbench46 +0,57% (2 ms layout), pushbench +1,28% (1 ms), setaddbench 0,00%, mapinsbench +1,54% (1 ms), opt-bench/mapbench 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.85-split-0.86.md`.

## v0.85.0 — 2026-12-26

- **Mở rộng đường nhanh `str` một đối số** (`ST-1688`/`VD-1194`, `ADR-116`): tách `str_contains_nhanh` sang `goi_ham_str.rs` thành `str_nhanh` cho `contains`/`starts_with`/`ends_with`/`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix` (eval arg một lần, vị trí scalar Unicode, needle rỗng đúng Rust, strip Option); test `st1688_str_find_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strlookup 330→216 ms (−34,55%, 114 ms), listmap −1,62% (3 ms), bytesidx −0,86% (1 ms), bytesops 0,00%, strparse 0,00%, strmeta −4,17% (2 ms), strupplow −1,96% (1 ms), strtrims −2,22% (1 ms), strpreds/strascii 0,00%, strstarts +1,85% (1 ms), strends 0,00%, strcontains +1,10% (1 ms), listbench47 −0,93% (1 ms), showbench46 −1,67% (6 ms layout), pushbench/setaddbench 0,00%, mapinsbench −1,49% (1 ms), opt-bench −3,85% (1 ms), mapbench 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.84-str-0.85.md`.

## v0.84.0 — 2026-12-26

- **Đường nhanh tra cứu một đối số `list`/`map`/`bytes`** (`ST-1685`/`VD-1192`, `ADR-115`): `list_tim_nhanh` (`goi_ham_list.rs`, gọi từ `eval_call`) cho `list.contains`/`index_of`/`last_index_of` (eval arg một lần, `eq` đúng `indexof::tim`), `map_get_has_nhanh` thêm `contains_key`, `bytes_get_nhanh` (`goi_ham_bytes.rs`) cho `bytes.get(i)` (âm/ngoài dải ⇒ None); test `st1685_list_map_lookup_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: listmap 276→173 ms (−37,32%, 103 ms), bytesidx −0,93% (1 ms), bytesops 0,00%, strparse −0,68% (1 ms), strmeta 0,00%, strupplow +2,00% (1 ms), strtrims −2,17% (1 ms), strpreds/strascii/strstarts/strends/strcontains 0,00%, listbench47 −0,93% (1 ms), showbench46 +1,63% (6 ms layout), pushbench −1,32% (1 ms), setaddbench/mapinsbench/opt-bench/mapbench 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.83-lookup-0.84.md`.

## v0.83.0 — 2026-12-26

- **Đường nhanh 4 phương thức `bytes` `index_of`/`count` (mở rộng đường nhanh `bytes`)** (`ST-1682`/`VD-1190`, `ADR-114`): helper `bytes_contains_nhanh` (thân `goi_ham_bytes.rs`, gọi từ `eval_call`) cho `starts_with`/`ends_with`/`contains` + ba biến thể `*_ignore_ascii_case`; eval arg một lần, needle rỗng `contains` ⇒ `true`; bỏ hai `format!` R5c + `Vec` args; test `st1682_bytes_idx_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: bytesidx 187→108 ms (−42,25%, 79 ms), bytesops +1,35% (1 ms), strparse +1,35% (1 ms), strmeta/strupplow/strtrims/strpreds/strascii/strstarts/strends/push/setadd/mapins 0,00%, strcontains +1,10% (1 ms), list +0,94% (1 ms), show +1,39% (5 ms layout), opt +4,17% (1 ms), map −5,00% (1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.82-bidx-0.83.md`.

## v0.82.0 — 2026-12-26

- **Đường nhanh vị từ `bytes` một đối số** (`ST-1679`/`VD-1188`, `ADR-113`): helper `bytes_contains_nhanh` (thân `goi_ham_bytes.rs`, gọi từ `eval_call`) cho `starts_with`/`ends_with`/`contains` + ba biến thể `*_ignore_ascii_case`; eval arg một lần, needle rỗng `contains` ⇒ `true`; bỏ hai `format!` R5c + `Vec` args; test `st1679_bytes_pred_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: bytesops 194→75 ms (−61,34%, 119 ms), strparse +0,68% (1 ms), strmeta +2,27% (1 ms), strupplow +1,92% (1 ms), strtrims −2,13% (1 ms), strpreds/strascii/strstarts/strcontains/push/setadd/map 0,00%, strends +5,36% (3 ms), list −0,93% (1 ms), show +1,08% (4 ms layout), mapins +1,43% (1 ms), opt +4,00% (1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.81-bytes-0.82.md`.

## v0.81.0 — 2026-12-26

- **Đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số** (`ST-1676`/`VD-1186`, `ADR-112`): helper `str_parse_nhanh` trong `eval_call` trả `Option` từ `parse::<i64>()`, `f64` hữu hạn và bool `true`/`false`; bỏ hai `format!` R5c + `Vec` args; test `st1676_str_parse_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strparse 220→154 ms (−30,00%, 66 ms), strmeta −2,33% (1 ms), strupplow +2,00% (1 ms), strtrims/strpreds/strstarts/list/setadd/opt/map 0,00%, strascii +2,22% (1 ms), strends −1,79% (1 ms), strcontains +4,21% (4 ms bimodal; rerun 0,00%), show +1,65% (6 ms layout), push −1,30% (1 ms), mapins −2,94% (2 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.80-parse-0.81.md`.

## v0.80.0 — 2026-12-26

- **Đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số** (`ST-1673`/`VD-1184`, `ADR-111`): helper `str_meta_nhanh` trong `eval_call` trả `s.len()`/`s.chars().count()`/`s.chars().rev().collect()`; bỏ hai `format!` R5c + `Vec` args; test `st1673_str_meta_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strmeta 130→43 ms (−66,92%, 87 ms), strupplow +2,00% (1 ms), strtrims +2,08% (1 ms), strpreds −2,13% (1 ms), strascii/strstarts/strends/strcontains 0,00%, list −1,80% (2 ms), show −1,57% (6 ms layout), push 0,00%, setadd −2,44% (1 ms), mapins −1,39% (1 ms), opt/map 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.79-meta-0.80.md`.

## v0.79.0 — 2026-12-26

- **Đường nhanh `str.upper`/`str.lower` không đối số** (`ST-1670`/`VD-1182`, `ADR-110`): helper `str_case_nhanh` trong `eval_call` dùng `to_uppercase`/`to_lowercase` Unicode; vượt `STR_MAX_BYTES` rơi `builtin::method` giữ nguyên trap; bỏ hai `format!` R5c + `Vec` args; test `st1670_str_case_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strupplow 56→50 ms (−10,71%, 6 ms), strtrims −2,13% (1 ms), strpreds/strascii/strends/list/push/setadd/map 0,00%, strstarts +1,85% (1 ms), strcontains −1,05% (1 ms), show −1,64% (6 ms layout), mapins +3,03% (2 ms), opt +4,35% (1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.78-upper-0.79.md`.

## v0.78.0 — 2026-12-26

- **Đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số** (`ST-1667`/`VD-1180`, `ADR-109`): helper `str_trim_nhanh` trong `eval_call` cắt theo Rust `str::trim*` Unicode, không cắt byte nào trả lại `recv` khỏi cấp phát `String`; bỏ hai `format!` R5c + `Vec` args; test `st1667_str_trim_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strtrims 107→50 ms (−53,27%; rerun 99→47 ms −52,53%), strpreds +2,27% (1 ms), strascii 0,00%, strstarts/strends +1,85% (1 ms), strcontains +1,05% (1 ms), list −1,80% (2 ms), show +1,08% (4 ms layout), push/setadd/opt/map 0,00%, mapins +1,49% (1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.77-trim-0.78.md`.

## v0.77.0 — 2026-12-26

- **Đường nhanh họ vị từ `str` không đối số** (`ST-1664`/`VD-1178`, `ADR-108`): gộp `str_pred_nhanh` cho `is_ascii`, `is_ascii_digit`, `is_ascii_alphabetic`, `is_ascii_alphanumeric`, `is_ascii_whitespace`, `is_alphabetic`, `is_blank`; bỏ hai `format!` R5c + `Vec` args; test `st1664_str_pred_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strpreds 121→43 ms (−64,46%), strascii/strstarts/strends 0,00%, strcontains bimodal lần đầu 94→99 (+5,32%, rerun 91→92 +1,10%, rerun3 91→91 0,00%), list 107→107 0,00%, show 363→367 (+1,10%, 4 ms layout, rerun +0,55%), push 76→75 (−1,32%, 1 ms), setadd 38→38 0,00%, mapins 68→67 (−1,47%, 1 ms), opt/map 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.76-pred-0.77.md`.

## v0.76.0 — 2026-12-26

- **Đường nhanh `str.is_ascii()` không đối số** (`ST-1661`/`VD-1176`, `ADR-107`): nhánh nhanh trong `eval_call` trả `Bool(s.is_ascii())`, bỏ hai `format!` R5c + `Vec` args; test `st1661_str_is_ascii_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strascii 97→45 ms (−53,61%), strstarts/strends 0,00%, strcontains 92→91 (−1,09%, 1 ms), list 110→111 (+0,91%, 1 ms), show 363→368 (+1,38%, 5 ms layout), push 0,00%, setadd 38→37 (−2,63%, 1 ms), mapins/opt/map 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.75-isascii-0.76.md`.

## v0.75.0 — 2026-12-26

- **Đường nhanh `str.starts_with`/`str.ends_with` một đối số** (`ST-1658`/`VD-1174`, `ADR-106`): mở rộng helper `#[inline(never)] str_contains_nhanh` nhận `name`, eval arg một lần, `Bool`, sai kiểu rơi `builtin::method` giữ trap, bỏ hai `format!` R5c; test `st1658_str_starts_ends_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: strstarts 112→56 ms (−50,00%), strends 110→54 ms (−50,91%), strcontains/listbench47/setaddbench/mapinsbench/opt-bench/mapbench 0,00%, showbench46 355→360 (+1,41%, 5 ms layout), pushbench 75→76 (+1,33%, 1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.74-prefix-0.75.md`.

## v0.74.0 — 2026-12-26

- **Đường nhanh `str.contains(sub)` một đối số** (`ST-1655`/`VD-1172`, `ADR-105`): helper `#[inline(never)] str_contains_nhanh`, eval arg một lần, `Bool(s.contains(sub))`, sai kiểu rơi `builtin::method` giữ trap; test `st1655_str_contains_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `strcontains` `107→92 ms` (−14,02%), `strupper` `59→60 ms` (+1,69%, 1 ms), `listbench47` 0,00%, `showbench46` rerun 0,00% (lần đầu +6,41% layout/bimodal — báo cáo thật), `pushbench`/`setaddbench`/`setrmbench`/`mapbench` 0,00%, `mapinsbench` −10,47% layout, `opt-bench` +3,70% (1 ms nhiễu), stdout khớp; upgrade guide `docs/vi/nang-cap-0.73-contains-0.74.md`.

## v0.73.0 — 2026-12-26

- **Tra `sig_of(std/*)` O(1) qua `StdId::from_name`** (`ST-1652`/`VD-1170`, `ADR-104`): thay `FUNCS.iter().find` quét 665 hàm bằng `StdId::from_name(name).map(|id| &FUNCS[id.index()])` trong `crates/vis-hir/src/stdlib/api.rs`; test `st1652_sig_of_tra_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `mapinsbench` `132→65 ms` (−50,76%), `maprmbench` `162→79 ms` (−51,23%), `setaddbench` `42→38 ms` (−9,52%, 4 ms), `setrmbench` `50→43 ms` (−14,00%, 7 ms), `listbench47` `108→107 ms` (−0,93%, 1 ms), `showbench46` `365→359 ms` (−1,64%, 6 ms), `pushbench` `76→76 ms` (0,00%), `opt-bench` `23→23 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.72-std-lookup-0.73.md`.

## v0.72.0 — 2026-12-26

- **Đường nhanh `set.add(v)`/`set.remove(v)` một đối số** (`ST-1649`/`VD-1168`, `ADR-103`): helper `#[inline(never)] set_add_remove_nhanh`, eval arg một lần → `tach_o` khi `gan` khớp → `Rc::make_mut` insert/remove; fallback arity/named/recv khác; test `st1649_set_add_remove_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `setaddbench` `41→37 ms` (−9,76%), `setrmbench` `47→39 ms` (−17,02%), `pushbench` `76→76 ms` (0,00%), `listbench47` `111→110 ms` (−0,90%, 1 ms), `showbench46` `357→362 ms` (+1,40%, 5 ms layout, báo cáo thật), `opt-bench` `23→23 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.71-set-add-0.72.md`.

## v0.71.0 — 2026-12-26

- **Đường nhanh `list.push(v)` một đối số** (`ST-1646`/`VD-1166`, `ADR-102`): helper `#[inline(never)] list_push_nhanh` dùng `Rc::make_mut` CoW + writeback `var` độc lập, fallback `push_depth > 0`/khác; test `st1646_list_push_nhanh`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `pushbench` `94→77 ms` (−18,09%), `listbench47` `108→106 ms` (−1,85%, 2 ms), `showbench46` `361→358 ms` (−0,83%, 3 ms), `opt-bench` `24→24 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), `callbench` `315→326 ms` (+3,49%, 11 ms layout/bimodal — báo cáo thật; rerun +0,33%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.70-push-0.71.md`.

## v0.70.0 — 2026-12-26

- **Pool `Vec` tạm cho `call_hfn_than`** (`ST-1643`/`VD-1164`, `ADR-101`): thêm `truoc_pool`/`old_pool` cuối `Interp`, tái dùng `old`/`truoc` và thay `HashSet` SipHash bằng `Vec<u32>` quét tuyến tính cùng tập khoá giữ; setup lỗi vẫn khôi phục tham số và trả `old` về pool; test `st1643_pool_goi_ham_don_bien_cuc_bo`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `callbench` `402→307 ms` (−23,63%), `listbench47` `108→108 ms` (0,00%), `showbench46` `356→361 ms` (+1,40%, 5 ms layout, báo cáo thật), `opt-bench` `23→23 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.69-pool-0.70.md`.

## v0.69.0 — 2026-12-26

- **Đường nhanh `set.union/intersect/diff` một đối số + gộp helper họ `set`** (`ST-1640`/`VD-1162`, `ADR-100`): helper `#[inline(never)] set_nhanh` gộp `set.has` và `set.union/intersect/diff` một đối số `Set` (mirror VM `union_voi`/`loc_giu`); sai kiểu/args khác fallback giữ trap; test `st1640_set_ops_nhanh` + giữ `st1637`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `setopsbench` `34→32 ms` (−5,88%), `listbench47` `116→115 ms` (−0,86%, 1 ms), `showbench46` `355→358 ms` (+0,85%, 3 ms, báo cáo thật), `opt-bench` `24→23 ms` (−4,17%, 1 ms nhiễu), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.68-set-0.69.md`.

## v0.68.0 — 2026-12-26

- **Đường nhanh `set.has(k)` một đối số** (`ST-1637`/`VD-1160`, `ADR-099`): helper `#[inline(never)] set_has_nhanh`; `eval_call` receiver `Set` + tên `has` + 1 đối số không named eval khoá đúng một lần trả `Bool`, còn lại fallback; test có/không khoá; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `sethasbench` `51→49 ms` (−3,92%), `listbench47` `110→110 ms` (0,00%), `showbench46` `365→360 ms` (−1,37%, nhiễu/layout), `opt-bench` `23→23 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.67-len-0.68.md`.

## v0.67.0 — 2026-12-26

- **Đường nhanh `.is_empty()` không đối số** (`ST-1634`/`VD-1158`, `ADR-098`): helper `#[inline(never)] is_empty_nhanh`; `eval_call` trả trực tiếp `Bool` cho `str`/`list`/`map`/`set`, bỏ dispatch `builtin::method` + `Vec` đối số; kiểu khác/đối số khác fallback; test rỗng/không rỗng; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `isemptybench` `61→45 ms` (−26,23%), `listbench47` `106→107 ms` (+0,94%, 1 ms), `showbench46` `359→361 ms` (+0,56%, 2 ms, báo cáo thật), `opt-bench` `23→23 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.66-len-0.67.md`.

## v0.66.0 — 2026-12-26

- **`.len()` chuỗi ASCII nhanh trong interpreter** (`ST-1631`/`VD-1156`, `ADR-097`): nhánh `Value::Str` của đường nhanh `.len()` dùng `is_ascii() ⇒ s.len()`, ngoài ASCII `chars().count()` (đồng bộ VM `try_fast_call_method`); test Unicode `héllo` + ASCII `abc`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `showbench46` `365→359 ms` (−1,64%), `listbench47` `110→111 ms` (+0,91%, 1 ms), `mapbench` `19→19 ms` (0,00%), `opt-bench` `24→23 ms` (−4,17%, 1 ms, ngoài phạm vi — báo cáo thật), stdout khớp; upgrade guide `docs/vi/nang-cap-0.65-len-0.66.md`.

## v0.65.0 — 2026-12-26

- **Đường nhanh `map.get(k)`/`map.has(k)` một đối số** (`ST-1628`/`VD-1154`, `ADR-096`): helper `#[inline(never)] map_get_has_nhanh`; `eval_call` với receiver `Map` + `get`/`has` + 1 đối số không named eval khoá đúng một lần trả `Value::opt`/`Bool`; còn lại fallback; test Some/None/true/false; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `opt-bench` `24→23 ms` (−4,17%), `listbench47` `107→107 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), `showbench46` `365→368 ms` (+0,82%, 3 ms, báo cáo thật), stdout khớp; upgrade guide `docs/vi/nang-cap-0.64-len-0.65.md`.

## v0.64.0 — 2026-12-26

- **Đường nhanh `.len()` không đối số** (`ST-1625`/`VD-1152`, `ADR-095`): trong `eval_call`, sau eval receiver, `.len()` không đối số trên `str`/`bytes`/`list`/`map`/`set` trả trực tiếp `Int` (`str` đếm Unicode scalar), bỏ dispatch `builtin::method` + `Vec` đối số; kiểu khác/đối số khác rơi đường cũ; test Unicode/bytes/list/map; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `showbench46` `403→369 ms` (−8,44%), `listbench47` `108→108 ms` (0,00%), `opt-bench` `23→23 ms` (0,00%), `mapbench` `19→19 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.63-len-0.64.md`.

## v0.63.0 — 2026-12-26

- **Đường nhanh gán ghép `x += rhs` trên biến đơn** (`ST-1622`/`VD-1150`, `ADR-094`): trong `HStmt::Assign` với `AssignOp::Add` + `Var(id)` giữ thứ tự tồn tại `t0566` → eval RHS → `checked_add` int (fallback `builtin::bin`) → charge → `kiem_ghi_duoc` → ghi ô; test int/string/thiếu ô/`let`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `showbench46` `416→397 ms` (−4,57%), `mapbench` `22→19 ms` (−13,64%), `opt-bench` `23→23 ms` (0,00%), `listbench47` `107→108 ms` (+0,93%, 1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.62-len-0.63.md`.

## v0.62.0 — 2026-12-26

- **Đường nhanh đọc literal số nguyên thập phân + bỏ cấp phát float không `_`** (`ST-1619`/`VD-1148`, `ADR-093`): `parse_decimal_fast` cho ASCII chữ số dài 1..=18 (cộng `u64`, fallback `parse_int_lit` giữ nguyên lỗi); `LitKind::Float` chỉ `replace('_', "")` khi có `_`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `opt-bench` `24→23 ms` (−4,17%), `mapbench` `24→22 ms` (−8,33%), `listbench47` `108→107 ms` (−0,93%), `showbench46` `429→427 ms` (−0,47%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.61-len-0.62.md`.

## v0.61.0 — 2026-12-26

- **Ghi trực tiếp ô env cho `xs[i] = v` (`list`/`map`)** (`ST-1616`/`VD-1146`, `ADR-092`): đích `Index` trên `list[T]`/`map[K,V]` đã biết gọi `gan_chi_so` trực tiếp trên `env.get_mut(id)` một lần sau eval index/RHS + charge (không clone `cu`, không `tach_o`/`ghi_o`), giữ `kiem_ghi_duoc`/`ghi_ngoai` và CoW alias; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 21 cặp interp `taskset -c 3`: `listbench47` `125→117 ms` (−6,40%), `showbench46` `446→422 ms` (−5,38%), `opt-bench`/`mapbench` `23→24 ms` (+4,35%, 1 ms), stdout khớp; upgrade guide `docs/vi/nang-cap-0.60-len-0.61.md`.

## v0.60.0 — 2026-12-26

- **Ước lượng sức chứa O(1) cho `HExpr::Interp`** (`ST-1613`/`VD-1144`, `ADR-091`): dùng `String::with_capacity(parts.len() * 8)` thay vì quét `parts` mỗi lần chạy; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 11 cặp interp: `showbench46` `472→428 ms` (−9,32%), `listbench47` `116→117 ms` (+0,86% nhiễu), `opt-bench`/`mapbench` 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.59-len-0.60.md`.

## v0.59.0 — 2026-12-26

- **Fast path so sánh `int op int` + `%` không âm trong `HExpr::Bin`** (`ST-1610`/`VD-1142`, `ADR-090`): trả `Bool` trực tiếp cho `Eq/Ne/Lt/Le/Gt/Ge`; `Rem` với `a>=0,b>0` dùng `checked_rem` (khớp `rem_euclid`), âm/0 fallback `builtin::bin` giữ trap; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 11 cặp interp: `listbench47` `116→116 ms` (0,00%), `showbench46` `461→460 ms` (−0,22%), `opt-bench` `25→24 ms` (−4,00%), `mapbench` `25→23 ms` (−8,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.58-len-0.59.md`.

## v0.58.0 — 2026-12-26

- **Cấp phát sẵn bộ đệm `HExpr::Interp`** (`ST-1607`/`VD-1140`, `ADR-089`): dùng `String::with_capacity` ước lượng `literal.len()+1` và 6 byte mỗi nút nội suy; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 11 cặp interp: `listbench47` `117→115 ms` (−1,71%), `showbench46` `473→462 ms` (−2,33%), `opt-bench`/`mapbench` 0,00%, stdout khớp; upgrade guide `docs/vi/nang-cap-0.57-len-0.58.md`.

## v0.57.0 — 2026-12-26

- **Guard `worker_tick` inline + `worker_tick_cham`** (`ST-1604`/`VD-1138`, `ADR-088`): `Interp::worker_tick` `#[inline]` trả `None` khi `steps & 1023 != 0`, chỉ mốc 1.024 gọi `worker_tick_cham` `#[inline(never)]` chứa nguyên `vis_runtime::worker::worker_tick`; **không đổi API/ABI/format** (`API-STD = 665/35`); A/B 11 cặp interp: `listbench47` `130→128 ms` (−1,54%), `showbench46` `501→477 ms` (−4,79%), `opt-bench` `27→26 ms` (−3,70%), `mapbench` `25→25 ms` (0,00%), stdout khớp; upgrade guide `docs/vi/nang-cap-0.56-len-0.57.md`.

## v0.56.0 — 2026-12-26

Phát hành 0.56.0 (dòng `0.x`, **chỉ tag `v0.56.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng tách `charge` inline fast path + `charge_cham`**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1136`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.56.0+v056-2026-12-26-0.56-charge-fastpath-inline-split`, khoá cache ghim `3c13a22ac1fec965bc89fda820157666a6b8acf2733280e80ae41720ee14ed84`.

**Thay đổi chính so với v0.55.0**

- **Tách `charge` thành fast path inline + `charge_cham`** (`ST-1601`/`ST-1602`, `VD-1136`, `ADR-087`): `Interp::charge` `#[inline]` chỉ kiểm `!budget_on && worker_budget.is_none()` → `None`, còn lại gọi `charge_cham` `#[inline(never)]` giữ worker lease/`fee::charge`/trap; VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B 11 cặp interp: `listbench47` `126→120 ms` (−4,76%), `showbench46` `546→511 ms` (−6,41%), `opt-bench` `31→29 ms` (−6,45%), `mapbench` `27→25 ms` (−7,41%), stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.55-len-0.56.md`.

**Giới hạn / non-goal trung thực của v0.56.0**

Không thêm API mới, không đổi semantics; chưa tối ưu nhánh ngân sách bật/worker; chưa cache literal; chưa mở rộng fast path khác; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal `v0.55.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.55-len-0.56.md`](docs/vi/nang-cap-0.55-len-0.56.md).

## v0.55.0 — 2026-12-26

Phát hành 0.55.0 (dòng `0.x`, **chỉ tag `v0.55.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng bỏ `charge` khi ngân sách tắt**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1134`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.55.0+v055-2026-12-26-0.55-budget-off-fast-charge`, khoá cache ghim `893d22aa2bcccfb278423e32a2dd43625e71a5f8f7b245d541fe7dd0ad86ccfe`.

**Thay đổi chính so với v0.54.0**

- **Bỏ `charge` khi ngân sách tắt** (`ST-1598`/`ST-1599`, `VD-1134`, `ADR-086`): thêm `fee::budget_enabled()` (`#[inline]`), `Interp` chụp `budget_on` lúc `Interp::new`, `Interp::charge` trả `None` ngay khi `!budget_on && worker_budget.is_none()` (giữ worker lease/test-hook); VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 11 cặp interp: `listbench47` `129→126 ms` (−2,33%), `showbench46` `532→518 ms` (−2,63%), `opt-bench`/`mapbench` 0,00%, stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.54-len-0.55.md`.

**Giới hạn / non-goal trung thực của v0.55.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa tối ưu nhánh ngân sách bật/worker; chưa cache literal; chưa mở rộng đường nhanh khác; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.54.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.54-len-0.55.md`](docs/vi/nang-cap-0.54-len-0.55.md).

## v0.54.0 — 2026-12-26

Phát hành 0.54.0 (dòng `0.x`, **chỉ tag `v0.54.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng đường nhanh `x = x + rhs`**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1132`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.54.0+v054-2026-12-26-0.54-assign-add-fast-path`, khoá cache ghim `26b25f47b6fcbe8d77b9339a6617ccc57b811e52d032def6a80177f07dae812f`.

**Thay đổi chính so với v0.53.0**

- **Đường nhanh `x = x + rhs` trong `HStmt::Assign`** (`ST-1595`/`ST-1596`, `VD-1132`, `ADR-085`): nhận dạng `Bin Add(Var(id), rhs)` trong fast path `Var(id)` `Set` không `Opt`/RHS `Call`; giữ thứ tự `vao_expr(Bin)` → `vao_expr(lhs)` → nạp ô → eval RHS → `checked_add`/fallback `builtin::bin` → charge → quyền ghi → chèn → `ghi_ngoai`; VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 11 cặp interp: `listbench47` `134→128 ms` (−4,48%), `opt-bench` `29→28 ms` (−3,45%), `showbench46`/`mapbench` 0,00%, stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.53-len-0.54.md`.

**Giới hạn / non-goal trung thực của v0.54.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal (phương án cache theo địa chỉ HIR bị loại vì lệch `diag_cmp`); chưa mở rộng đường nhanh `-`/`*`/`Div`/`Rem`/float/percent/field/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.53.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.53-len-0.54.md`](docs/vi/nang-cap-0.53-len-0.54.md).

## v0.53.0 — 2026-12-26

Phát hành 0.53.0 (dòng `0.x`, **chỉ tag `v0.53.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng assign-var fast path + inline value-ops**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1130`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.53.0+v053-2026-12-26-0.53-assign-var-fast-path-inline`, khoá cache ghim `372d01d423d8933885c4033abcd17aa62939541a9b41c4fae5b1a7112355af3a`.

**Thay đổi chính so với v0.52.0**

- **Kiến trúc & hiệu năng đường nhanh gán biến `var` đơn + `#[inline]` value-ops** (`ST-1592`/`ST-1593`, `VD-1130`, `ADR-084`): `HStmt::Assign` fast path `Var(id)` `Set` không `Opt`/RHS `Call` (giữ thứ tự kiểm tồn tại → eval → charge → quyền ghi → chèn → `ghi_ngoai`); `#[inline]` `gan_chi_so`/`doc_chi_so`/`dat`/`chi_so`; VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 9 cặp interp: `listbench47` `141→133 ms` (−5,67%), `opt-bench` `31→30 ms` (−3,23%), `showbench46` −3,31% (không tuyên bố), `mapbench` 0,00%, stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.52-len-0.53.md`.

**Giới hạn / non-goal trung thực của v0.53.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh `Div`/`Rem`/float/percent/field/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.52.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.52-len-0.53.md`](docs/vi/nang-cap-0.52-len-0.53.md).

## v0.52.0 — 2026-12-26

Phát hành 0.52.0 (dòng `0.x`, **chỉ tag `v0.52.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng đường nhanh `int op int` trong `HExpr::Bin`**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1128`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.52.0+v052-2026-12-26-0.52-int-binop-fast-path`, khoá cache ghim `c45e21515379058499a257e588a21aeb9ea517ffc992a20db10c1c316dc95d42`.

**Thay đổi chính so với v0.51.0**

- **Kiến trúc & hiệu năng đường nhanh `int op int` cho `+`/`-`/`*` trong `HExpr::Bin`** (`ST-1589`/`ST-1590`, `VD-1128`, `ADR-083`): nhánh `_` của `HExpr::Bin` trong `eval.rs` trả thẳng `Value::Int` cho `(Int, Int)` qua `checked_add`/`checked_sub`/`checked_mul`, tràn/khác rơi về `builtin::bin`; VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp interp: `listbench47` `150→139 ms` (−7,33%), `opt-bench` `31→30 ms` (−3,23%), `showbench46` −0,92% (không tuyên bố), `mapbench` 0,00%, stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.51-len-0.52.md`.

**Giới hạn / non-goal trung thực của v0.52.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh `Div`/`Rem`/float/percent/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.51.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.51-len-0.52.md`](docs/vi/nang-cap-0.51-len-0.52.md).

## v0.51.0 — 2026-12-26

Phát hành 0.51.0 (dòng `0.x`, **chỉ tag `v0.51.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng đường nhanh `assign_depth`**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1126`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.51.0+v051-2026-12-26-0.51-assign-depth-fast-path`, khoá cache ghim `21e24e6385d49a57723da9ec381676063ec73945e4e26fbf9ee11f8e50c747bf`.

**Thay đổi chính so với v0.50.0**

- **Kiến trúc & hiệu năng đường nhanh `assign_depth` cho gán `xs[i] = v`** (`ST-1586`/`ST-1587`, `VD-1126`, `ADR-082`): nhánh `HExpr::Index` gốc `Var(id)` trong `exec_stmt` lấy `dep = opt_depth_ty` trực tiếp nếu `sym_ty[id]` là `List(el)`/`Map(_, v)`, còn lại giữ `assign_depth`; VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp interp: `listbench47` `167→152 ms` (−8,98%), `showbench46` `536→535 ms` (−0,19%, nhiễu — không tuyên bố), `opt-bench`/`mapbench` 0,00%, stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.50-len-0.51.md`.

**Giới hạn / non-goal trung thực của v0.51.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh cho trường/đường phức tạp/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.50.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.50-len-0.51.md`](docs/vi/nang-cap-0.50-len-0.51.md).

## v0.50.0 — 2026-12-26

Phát hành 0.50.0 (dòng `0.x`, **chỉ tag `v0.50.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng băm FNV bảng ký hiệu nội bộ interpreter**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1124`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.50.0+v050-2026-12-26-0.50-fnv-internal-interp-maps`, khoá cache ghim `dfe0f82d874ceb7f2cac131ec695bc7d671c1fc50c0ae8fc1c359a9cdd3ac18d`.

**Thay đổi chính so với v0.49.0**

- **Kiến trúc & hiệu năng băm FNV cho bảng ký hiệu nội bộ interpreter** (`ST-1583`/`ST-1584`, `VD-1124`, `ADR-081`): `FnvMap`/`FnvSet` dùng `vis_core::value::Fnv`; đổi `fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi` + `mutable` frame sang FNV; chuyển `lambda_params::gom`/`collect_fn_rets`/`collect_sym_tys`/`infer_ty` sang `FnvMap`; VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp interp: `listbench47` `180→168 ms` (−6,67%), `opt-bench` `32→31 ms` (−3,12%), `mapbench` `28→27 ms` (−3,57%), `showbench46` trong nhiễu, stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.49-len-0.50.md`.

**Giới hạn / non-goal trung thực của v0.50.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/đổi JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.49.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.49-len-0.50.md`](docs/vi/nang-cap-0.49-len-0.50.md).

## v0.49.0 — 2026-12-26

Phát hành 0.49.0 (dòng `0.x`, **chỉ tag `v0.49.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng đường nóng interpreter**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1122`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.49.0+v049-2026-12-26-0.49-interpreter-hot-path-index-tick`, khoá cache ghim `f434f4ea5c5213f1b642cbb6835e971f601e78f5c1cc37d716823f2f12367756`.

**Thay đổi chính so với v0.48.0**

- **Kiến trúc & hiệu năng đường nóng interpreter** (`ST-1580`/`ST-1581`, `VD-1122`, `ADR-080`): `vao_expr` chỉ gọi `worker_tick` khi `steps & 1023 == 0`; `HExpr::Index` đường nhanh `List`/`Bytes`/`Map` trong biên, còn lại rơi về `index_of` giữ trap byte-exact; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp interp: `listbench47` `193→183 ms` (−5,18%), `showbench46` `584→545 ms` (−6,68%), `opt-bench` `35→32 ms` (−8,57%), stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.48-len-0.49.md`.

**Giới hạn / non-goal trung thực của v0.49.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/đổi map nội bộ/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.48.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.48-len-0.49.md`](docs/vi/nang-cap-0.48-len-0.49.md).

## v0.48.0 — 2026-12-26

Phát hành 0.48.0 (dòng `0.x`, **chỉ tag `v0.48.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng fast-path ngân sách tắt**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1120`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.48.0+v048-2026-12-26-0.48-budget-disabled-fast-path`, khoá cache ghim `6a82f96087a9d329f28c3acea3880ef2c27a0229df414f0e7325e4bc87713425`.

**Thay đổi chính so với v0.47.0**

- **Kiến trúc & hiệu năng fast-path ngân sách tắt** (`ST-1577`/`ST-1578`, `VD-1120`, `ADR-079`): thêm `thread_local! BUDGET_ON: Cell<bool>` đồng bộ `Budget.enabled`; `fee::charge` trả `None` không `borrow_mut` khi tắt; `#[inline]` cho `fee::charge`/`Interp::charge`; đường bật/quota/trace giữ nguyên; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp interp `--unlimited-budget`: `listbench47` `220→189 ms` (−14,09%), `showbench46` `671→582 ms` (−13,26%), `opt-bench` `39→34 ms` (−12,82%), stdout khớp; ngân sách mặc định không hồi quy (trong nhiễu); tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.47-len-0.48.md`.

**Giới hạn / non-goal trung thực của v0.48.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; không tối ưu thêm đường ngân sách bật; chưa đổi fns/tags/sym_ty/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.47.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.47-len-0.48.md`](docs/vi/nang-cap-0.47-len-0.48.md).

## v0.47.0 — 2026-12-26

Phát hành 0.47.0 (dòng `0.x`, **chỉ tag `v0.47.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng băm FNV cho `EnvMap` interpreter**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1118`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.47.0+v047-2026-12-26-0.47-fnv-env-map`, khoá cache ghim `f49cd8f4c7a7c7978d3caf2afcaa47f133ce2071c2ad64d5d101a961394dd85d`.

**Thay đổi chính so với v0.46.0**

- **Kiến trúc & hiệu năng băm FNV cho `EnvMap` interpreter** (`ST-1574`/`ST-1575`, `VD-1118`, `ADR-078`): thêm `EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>`, `Env = Rc<RefCell<EnvMap>>` (công khai `Fnv` `#[doc(hidden)]`); cập nhật các điểm dựng `Env`/GC/tests; semantics giữ nguyên, VM không đổi; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp interp: `listbench47` `251→220 ms` (−12,35%), `listbench_orig` `24→21 ms` (−12,50%), `showbench46` `730→667 ms` (−8,63%), `jsonfloatbench46` `231→225 ms` (−2,60%), `opt-bench` `42→40 ms` (−4,76%), stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.46-len-0.47.md`.

**Giới hạn / non-goal trung thực của v0.47.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa đổi fns/tags/sym_ty/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.46.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.46-len-0.47.md`](docs/vi/nang-cap-0.46-len-0.47.md).

## v0.46.0 — 2026-12-26

Phát hành 0.46.0 (dòng `0.x`, **chỉ tag `v0.46.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng định dạng `Show`/JSON**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1116`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.46.0+v046-2026-12-26-0.46-zero-alloc-show-json`, khoá cache ghim `d91e05f038b0c19271f18f50c3c29f263bd3de6db7654988068670e4f7b6ab94`.

**Thay đổi chính so với v0.45.0**

- **Kiến trúc & hiệu năng định dạng `Show`/JSON** (`ST-1571`/`ST-1572`, `VD-1116`, `ADR-077`): thêm `show_char_into`/`show_float_into`/`show_size_into`/`show_duration_into`/`show_percent_into`/`show_bytes_into` + `ghi_so_u64`/`ghi_so_nguyen`; `Value::show_into` ghi trực tiếp buffer (byte-identical); thêm `json::float_json_into` + `Enc::so_float`; VM `fast_interp` dùng `show_char_into`/`show_into`; **không đổi API** (`API-STD = 665/35`); đo A/B binary release 5 cặp: `showbench` VM `527→420 ms` (−20,30%)/interp `811→726 ms` (−10,48%), `jsonfloatbench` VM `173→147 ms` (−15,03%)/interp `270→232 ms` (−14,07%), stdout khớp; tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.45-len-0.46.md`.

**Giới hạn / non-goal trung thực của v0.46.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON parser/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.45.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.45-len-0.46.md`](docs/vi/nang-cap-0.45-len-0.46.md).

## v0.45.0 — 2026-12-26

Phát hành 0.45.0 (dòng `0.x`, **chỉ tag `v0.45.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng nội suy**, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1114`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option/T? + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.45.0+v045-2026-12-26-0.45-interpolation-buffer-fast-path`, khoá cache ghim `efe07e42c2f843db1dc8ed94bdf7f4c8bf2b04908133fd648d51bc4df8881448`.

**Thay đổi chính so với v0.44.0**

- **Kiến trúc & hiệu năng nội suy** (`ST-1568`/`ST-1569`, `VD-1114`, `ADR-076`): công khai `Value::show_into`; interpreter frame/sync nội suy ghi trực tiếp vào buffer (`push_str`/`show_into`) thay `format!("{out}{piece}")` và `v.show()` tạm; Show byte-identical, VM `fast_interp` không đổi; đo A/B binary release (vòng 2.000.000 `"k{i}"`, `taskset -c 2`, `--interp --time --no-cache --unlimited-budget`, 5 cặp): interp median `567 → 530 ms` (−6,53%), stdout khớp `14888890`; **không đổi API** (`API-STD = 665/35`); tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.44-len-0.45.md`.

**Giới hạn / non-goal trung thực của v0.45.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.44.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.44-len-0.45.md`](docs/vi/nang-cap-0.44-len-0.45.md).

## v0.44.0 — 2026-12-26

Phát hành 0.44.0 (dòng `0.x`, **chỉ tag `v0.44.0`, không phải `1.0.0`**; bản **kiến trúc & hiệu năng** refactor `stream_pull`, **không đổi API/ABI/format**, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1112`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option/T? + 322 không kênh` — không đổi), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.44.0+v044-2026-12-26-0.44-stream-pull-no-clone`, khoá cache ghim `6fb8150bac3a73131ef6203587b628a355581ea00a8ff4f0ac22955f9e1c0759`.

**Thay đổi chính so với v0.43.0**

- **Kiến trúc & hiệu năng `stream_pull`** (`ST-1565`/`ST-1566`, `VD-1112`, `ADR-075`): tách `pull_ops(host, src, ops, span)` dùng `split_last_mut`, bỏ `enum Buoc` và clone callback/`Rc` mỗi phần tử ở `Map`/`Filter`/`FilterMap`/`TakeWhile`/`DropWhile`/`FlatMap`; giữ nguyên ngữ nghĩa lười/`ST-1409`/trap/reentry; file gọn hơn (~634 → 563 dòng); đo A/B binary release (`streambench` 2000 vòng `--unlimited-budget`, `taskset -c 2`, 5 cặp): VM `847 → 819 ms` (−3,31%), interp `1894 → 1840 ms` (−2,85%), stdout khớp; `vis-bench` 11 bài stdout khớp 11/11; **không đổi API** (`API-STD = 665/35`); tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.43-len-0.44.md`.

**Giới hạn / non-goal trung thực của v0.44.0**

Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa refactor VM dispatch/JSON/map; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.43.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.43-len-0.44.md`](docs/vi/nang-cap-0.43-len-0.44.md).

## v0.43.0 — 2026-12-26

Phát hành 0.43.0 (dòng `0.x`, **chỉ tag `v0.43.0`, không phải `1.0.0`**; bản **`bytes.chunks_exact`/`bytes.rchunks`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1110`). Bất biến: `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option/T? + 322 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.43.0+v043-2026-12-26-0.43-bytes-chunks-exact-rchunks`, khoá cache ghim `ca32227ad34f799f76f2502443c76a153c8bdd2a93434e0f5dad41dcac1d3bbd`.

**Thay đổi chính so với v0.42.0**

- **`bytes.chunks_exact`/`bytes.rchunks`** (`ST-1562`/`ST-1563`, `VD-1110`, `ADR-074`): thêm 2 hàm chia khối vào `std/bytes` — `chunks_exact(data, size) -> list[bytes]` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size > len` ⇒ `[]`; `floor(len/size)` khối liên tiếp dài đúng `size`, bỏ dư cuối; đúng `slice::chunks_exact`), `rchunks(data, size) -> list[bytes]` (`size <= 0` trap `VS0501`; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; chia phải→trái, khối đầu bên trái có thể ngắn hơn; đúng `slice::rchunks`); vượt `MAX_LIST_ELEMS` trap; byte nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 665/35` (`665 = 273 Result + 70 Option + 322 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.42-len-0.43.md`.

**Giới hạn / non-goal trung thực của v0.43.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode, không streaming/iterator cho `chunks_exact`/`rchunks`/`rchunks_exact`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.42.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.42-len-0.43.md`](docs/vi/nang-cap-0.42-len-0.43.md).

## v0.42.0 — 2026-12-26

Phát hành 0.42.0 (dòng `0.x`, **chỉ tag `v0.42.0`, không phải `1.0.0`**; bản **`bytes.chunks`/`bytes.windows`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1108`). Bất biến: `API-STD = 663` hàm / **35 module** (`663 = 273 Result + 70 Option/T? + 320 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.42.0+v042-2026-12-26-0.42-bytes-chunks-windows`, khoá cache ghim `8a1640d9d989f3e659eed61085e8da9326a67f2a0d8d1c46daab9f0758f2e329`.

**Thay đổi chính so với v0.41.0**

- **`bytes.chunks`/`bytes.windows`** (`ST-1559`/`ST-1560`, `VD-1108`, `ADR-073`): thêm 2 hàm chia khối/cửa sổ trượt vào `std/bytes` — `chunks(data, size) -> list[bytes]` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; khối liên tiếp dài `size`, khối cuối ngắn hơn; đúng `slice::chunks`), `windows(data, size) -> list[bytes]` (`size <= 0` trap `VS0501`; `size > len` ⇒ `[]`; cửa sổ trượt chồng nhau trái→phải; đúng `slice::windows`); vượt `MAX_LIST_ELEMS` trap; byte nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 663/35` (`663 = 273 Result + 70 Option + 320 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.41-len-0.42.md`.

**Giới hạn / non-goal trung thực của v0.42.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode, không streaming/iterator cho `chunks`/`windows`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.41.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.41-len-0.42.md`](docs/vi/nang-cap-0.41-len-0.42.md).

## v0.41.0 — 2026-12-26

Phát hành 0.41.0 (dòng `0.x`, **chỉ tag `v0.41.0`, không phải `1.0.0`**; bản **`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1106`). Bất biến: `API-STD = 661` hàm / **35 module** (`661 = 273 Result + 70 Option/T? + 318 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.41.0+v041-2026-12-26-0.41-bytes-remove-strip-prefix-suffix`, khoá cache ghim `ab47d36e3e9cbe596c25cbe2e39ea93f7aad009494de922010aca5f1c78c763c`.

**Thay đổi chính so với v0.40.0**

- **`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`** (`ST-1556`/`ST-1557`, `VD-1106`, `ADR-072`): thêm 4 hàm tiền tố/hậu tố vào `std/bytes` — `remove_prefix`/`remove_suffix` (khớp ⇒ phần còn lại; không khớp/rỗng ⇒ nguyên data; không lỗi), `strip_prefix`/`strip_suffix` (`bytes?`: `Some(phần còn lại)`/`None`; rỗng ⇒ `Some(data)`); đơn vị byte, nhị phân thật, không trần mới; `API-STD = 661/35` (`661 = 273 Result + 70 Option + 318 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.40-len-0.41.md`.

**Giới hạn / non-goal trung thực của v0.41.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.40.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.40-len-0.41.md`](docs/vi/nang-cap-0.40-len-0.41.md).

## v0.40.0 — 2026-12-26

Phát hành 0.40.0 (dòng `0.x`, **chỉ tag `v0.40.0`, không phải `1.0.0`**; bản **`bytes.is_empty`/`repeat`/`reverse`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1104`). Bất biến: `API-STD = 657` hàm / **35 module** (`657 = 273 Result + 68 Option/T? + 316 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.40.0+v040-2026-12-26-0.40-bytes-is-empty-repeat-reverse`, khoá cache ghim `87a9a162edcc3b274cb494f9e399eddccd0fd9a6642537cb87346a0292e7a97c`.

**Thay đổi chính so với v0.39.0**

- **`bytes.is_empty`/`repeat`/`reverse`** (`ST-1553`/`ST-1554`, `VD-1104`, `ADR-071`): thêm 3 hàm vào `std/bytes` — `bytes.is_empty(bytes) -> bool` (rỗng ⇔ true), `bytes.repeat(bytes, int) -> bytes` (`n < 0` trap `VS0501`; rỗng ⇒ `b""` mọi `n >= 0`; vượt `MAX_BYTES` 10^7 trap; quy ước `str.repeat`), `bytes.reverse(bytes) -> bytes` (đảo thứ tự byte, nhị phân thật); không kênh lỗi, không trần mới; `API-STD = 657/35` (`657 = 273 Result + 68 Option + 316 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.39-len-0.40.md`.

**Giới hạn / non-goal trung thực của v0.40.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.39.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.39-len-0.40.md`](docs/vi/nang-cap-0.39-len-0.40.md).

## v0.39.0 — 2026-12-25

Phát hành 0.39.0 (dòng `0.x`, **chỉ tag `v0.39.0`, không phải `1.0.0`**; bản **`bytes.is_ascii_*` lớp phân loại**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1102`). Bất biến: `API-STD = 654` hàm / **35 module** (`654 = 273 Result + 68 Option/T? + 313 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`), ghim `rusqlite =0.37.0`; `MsgId` catalog **631**. Nhãn cache `0.39.0+v039-2026-12-25-0.39-bytes-is-ascii-class`, khoá cache ghim `5b02aec7a810743d6aaa898dfa3ea552c57ad9a57470b244c1676588bb1b03eb`.

**Thay đổi chính so với v0.38.0**

- **`bytes.is_ascii_*` lớp phân loại** (`ST-1550`/`ST-1551`, `VD-1102`, `ADR-070`): thêm 6 vị từ ASCII vào `std/bytes` — `bytes.is_ascii_hexdigit` (`0-9A-Fa-f`), `is_ascii_lowercase` (`a-z`), `is_ascii_uppercase` (`A-Z`), `is_ascii_control` (`0x00..=0x1F`, `0x7F`), `is_ascii_graphic` (`0x21..=0x7E`), `is_ascii_punctuation` (graphic không chữ/số); không rỗng, mọi byte thuộc nhóm, Rust `u8::is_ascii_*`; nhị phân thật kể cả `0x80..=0xFF`, không kênh lỗi, không trần mới; `API-STD = 654/35` (`654 = 273 Result + 68 Option + 313 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.38-len-0.39.md`.

**Giới hạn / non-goal trung thực của v0.39.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.38.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.38-len-0.39.md`](docs/vi/nang-cap-0.38-len-0.39.md).

## v0.38.0 — 2026-12-25

Phát hành 0.38.0 (dòng `0.x`, **chỉ tag `v0.38.0`, không phải `1.0.0`**; bản **`bytes.is_ascii*`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1100`). Bất biến: `API-STD = 648` hàm / **35 module** (`648 = 273 Result + 68 Option/T? + 307 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`); `MsgId` catalog **631**. Nhãn cache `0.38.0+v038-2026-12-25-0.38-bytes-is-ascii`, khoá cache ghim `00359975b86e40572bc6665b7d6b048101badce27dd76cabcb900da34a0ab25a`.

**Thay đổi chính so với v0.37.0**

- **`bytes.is_ascii*`** (`ST-1547`/`ST-1548`, `VD-1100`, `ADR-069`): thêm 5 vị từ ASCII vào `std/bytes` — `bytes.is_ascii(bytes) -> bool` (mọi byte `< 0x80`; rỗng ⇒ `true`), `bytes.is_ascii_digit`, `bytes.is_ascii_alphabetic`, `bytes.is_ascii_alphanumeric`, `bytes.is_ascii_whitespace` (không rỗng, mọi byte thuộc nhóm; Rust `u8::is_ascii_*`, whitespace = space/TAB/LF/FF/CR không gồm VT 0x0B; khớp quy ước `str.is_ascii*`); nhị phân thật kể cả `0x80..=0xFF`, không kênh lỗi, không trần mới; `API-STD = 648/35` (`648 = 273 Result + 68 Option + 307 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.37-len-0.38.md`.

**Giới hạn / non-goal trung thực của v0.38.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.37.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.37-len-0.38.md`](docs/vi/nang-cap-0.37-len-0.38.md).

## v0.37.0 — 2026-12-25

Phát hành 0.37.0 (dòng `0.x`, **chỉ tag `v0.37.0`, không phải `1.0.0`**; bản **`bytes.split_terminator`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1098`). Bất biến: `API-STD = 643` hàm / **35 module** (`643 = 273 Result + 68 Option/T? + 302 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` theo `ADR-043`); `MsgId` catalog **631**. Nhãn cache `0.37.0+v037-2026-12-25-0.37-bytes-split-terminator`, khoá cache ghim `ad5eb1ce50f59bfd50c1ada8f2baa8b2a3bb7ab9204796a0b3925922d58c99d6`.

**Thay đổi chính so với v0.36.0**

- **`bytes.split_terminator`** (`ST-1544`/`ST-1545`, `VD-1098`, `ADR-068`): thêm `bytes.split_terminator(bytes, bytes) -> list[bytes]` — tách trái→phải theo khớp không chồng, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep` (Rust `str::split_terminator` trên byte; `sep` rỗng theo bảng Rust; vượt `MAX_LIST_ELEMS` trap); nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 643/35` (`643 = 273 Result + 68 Option + 302 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.36-len-0.37.md`.

**Giới hạn / non-goal trung thực của v0.37.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.36.0` giữ nguyên; soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.36-len-0.37.md`](docs/vi/nang-cap-0.36-len-0.37.md).

## v0.36.0 — 2026-12-25

Phát hành 0.36.0 (dòng `0.x`, **chỉ tag `v0.36.0`, không phải `1.0.0`**; bản **`bytes.split_inclusive`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1096`). Bất biến: `API-STD = 642` hàm / **35 module** (`642 = 273 Result + 68 Option/T? + 301 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.36.0+v036-2026-12-25-0.36-bytes-split-inclusive`, khoá cache ghim `27f0c1365b639827b443024e4956a7a54d1f115bb96748e6dd71309e1ded583f`.

**Thay đổi chính so với v0.35.0**

- **`bytes.split_inclusive`** (`ST-1541`/`ST-1542`, `VD-1096`, `ADR-067`): thêm `bytes.split_inclusive(bytes, bytes) -> list[bytes]` — tách trái→phải theo khớp không chồng, mỗi phần giữ `sep` cuối (trừ phần cuối; Rust `str::split_inclusive` trên byte; `sep` rỗng `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`, `b""` ⇒ `[b""]`; `data` rỗng + `sep` khác rỗng ⇒ `[]`; vượt `MAX_LIST_ELEMS` trap); nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 642/35` (`642 = 273 Result + 68 Option + 301 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.35-len-0.36.md`.

**Giới hạn / non-goal trung thực của v0.36.0**

`std/bytes` không thêm `split_terminator`/charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.35.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.35-len-0.36.md`](docs/vi/nang-cap-0.35-len-0.36.md).

## v0.35.0 — 2026-12-25

Phát hành 0.35.0 (dòng `0.x`, **chỉ tag `v0.35.0`, không phải `1.0.0`**; bản **`bytes.rsplitn`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1094`). Bất biến: `API-STD = 641` hàm / **35 module** (`641 = 273 Result + 68 Option/T? + 300 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.35.0+v035-2026-12-25-0.35-bytes-rsplitn`, khoá cache ghim `330cfb9ae8d745ef79e06da732999d80191d9d8dd07dabc629695c3f6cdd5b9a`.

**Thay đổi chính so với v0.34.0**

- **`bytes.rsplitn`** (`ST-1538`/`ST-1539`, `VD-1094`, `ADR-066`): thêm `bytes.rsplitn(bytes, bytes, int) -> list[bytes]` — tách phải→trái tối đa `n` phần theo `sep`, trả theo thứ tự phải→trái (Rust `str::rsplitn` trên byte; `sep` rỗng theo bảng Rust `str::rsplitn`; `n < 0` trap `VS0501` nêu tên hàm; `n=0` ⇒ `[]`; `n=1` ⇒ `[data]`; vượt `MAX_LIST_ELEMS` trap); nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 641/35` (`641 = 273 Result + 68 Option + 300 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.34-len-0.35.md`.

**Giới hạn / non-goal trung thực của v0.35.0**

`std/bytes` không thêm `split_inclusive`/`split_terminator`/charset/chuẩn hoá Unicode; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.34.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.34-len-0.35.md`](docs/vi/nang-cap-0.34-len-0.35.md).

## v0.34.0 — 2026-12-25

Phát hành 0.34.0 (dòng `0.x`, **chỉ tag `v0.34.0`, không phải `1.0.0`**; bản **`bytes.count_ignore_ascii_case`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1092`). Bất biến: `API-STD = 640` hàm / **35 module** (`640 = 273 Result + 68 Option/T? + 299 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.34.0+v034-2026-12-25-0.34-bytes-count-ignore-case`, khoá cache ghim `8904bc366922562a1b64a79263ffeaff1dae8b5c758c3f96b87630d742f2a649`.

**Thay đổi chính so với v0.33.0**

- **`bytes.count_ignore_ascii_case`** (`ST-1535`/`ST-1536`, `VD-1092`, `ADR-065`): thêm `bytes.count_ignore_ascii_case(bytes, bytes) -> int` — số lần xuất hiện không chồng trái→phải theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`; `needle` rỗng ⇒ `data.len() + 1`, `b""` ⇒ `1`; không khớp/dài hơn ⇒ `0`); không cấp phát, không kênh lỗi, không trần mới; `API-STD = 640/35` (`640 = 273 Result + 68 Option + 299 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.33-len-0.34.md`.

**Giới hạn / non-goal trung thực của v0.34.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode, không thêm `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.33.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.33-len-0.34.md`](docs/vi/nang-cap-0.33-len-0.34.md).

## v0.33.0 — 2026-12-25

Phát hành 0.33.0 (dòng `0.x`, **chỉ tag `v0.33.0`, không phải `1.0.0`**; bản **`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1090`). Bất biến: `API-STD = 639` hàm / **35 module** (`639 = 273 Result + 68 Option/T? + 298 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.33.0+v033-2026-12-25-0.33-bytes-find-ignore-case`, khoá cache ghim `0ff89bd02074b3fcdfbd0f04b3f8cc046803f9ef969d0f747e9f1320b2e99d49`.

**Thay đổi chính so với v0.32.0**

- **`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`** (`ST-1532`/`ST-1533`, `VD-1090`, `ADR-064`): thêm `bytes.find_ignore_ascii_case(bytes, bytes) -> int?` (vị trí byte đầu tiên theo `eq_ignore_ascii_case`, hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`; `needle` rỗng ⇒ `Some(0)`; dài hơn/không khớp ⇒ `None`) và `bytes.contains_ignore_ascii_case(bytes, bytes) -> bool` (`needle` rỗng ⇒ `true`); không cấp phát, không kênh lỗi, không trần mới; `API-STD = 639/35` (`639 = 273 Result + 68 Option + 298 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.32-len-0.33.md`.

**Giới hạn / non-goal trung thực của v0.33.0**

`std/bytes` không thêm `count_ignore_ascii_case`/charset/chuẩn hoá Unicode, không thêm `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.32.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.32-len-0.33.md`](docs/vi/nang-cap-0.32-len-0.33.md).

## v0.32.0 — 2026-12-25

Phát hành 0.32.0 (dòng `0.x`, **chỉ tag `v0.32.0`, không phải `1.0.0`**; bản **`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1088`). Bất biến: `API-STD = 637` hàm / **35 module** (`637 = 273 Result + 67 Option/T? + 297 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.32.0+v032-2026-12-25-0.32-bytes-ignore-case-ends`, khoá cache ghim `d01e1e3c87d29cf87949916cd1bf496e39c2dec4a27b3c18351fdfdebc931274`.

**Thay đổi chính so với v0.31.0**

- **`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`** (`ST-1529`/`ST-1530`, `VD-1088`, `ADR-063`): thêm `bytes.starts_with_ignore_ascii_case(bytes, bytes) -> bool` và `bytes.ends_with_ignore_ascii_case(bytes, bytes) -> bool` kiểm đầu/cuối theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`; prefix/suffix rỗng ⇒ `true`; ngắn hơn/không khớp ⇒ `false`); tuyến tính, không cấp phát, không kênh lỗi, không trần mới; `API-STD = 637/35` (`637 = 273 Result + 67 Option + 297 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.31-len-0.32.md`.

**Giới hạn / non-goal trung thực của v0.32.0**

`std/bytes` không thêm `contains_ignore_ascii_case`/charset/chuẩn hoá Unicode, không thêm `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.31.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.31-len-0.32.md`](docs/vi/nang-cap-0.31-len-0.32.md).

## v0.31.0 — 2026-12-25

Phát hành 0.31.0 (dòng `0.x`, **chỉ tag `v0.31.0`, không phải `1.0.0`**; bản **`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1086`). Bất biến: `API-STD = 635` hàm / **35 module** (`635 = 273 Result + 67 Option/T? + 295 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.31.0+v031-2026-12-25-0.31-bytes-ascii-case`, khoá cache ghim `fbfff0bd1ca0f8e51abfabe488961bfd330519812a5e01db5afa1491244d952a`.

**Thay đổi chính so với v0.30.0**

- **`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`** (`ST-1526`/`ST-1527`, `VD-1086`, `ADR-062`): thêm `bytes.eq_ignore_ascii_case(bytes, bytes) -> bool` (cùng độ dài, hạ ASCII `A-Z`/`a-z` rồi so khớp; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`), `bytes.to_ascii_lowercase(bytes) -> bytes` (`A-Z` → `a-z`), `bytes.to_ascii_uppercase(bytes) -> bytes` (`a-z` → `A-Z`); chỉ chữ cái ASCII đổi, tuyến tính, không kênh lỗi, không trần mới; `API-STD = 635/35` (`635 = 273 Result + 67 Option + 295 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.30-len-0.31.md`.

**Giới hạn / non-goal trung thực của v0.31.0**

`std/bytes` không thêm charset/chuẩn hoá Unicode, không thêm `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.30.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.30-len-0.31.md`](docs/vi/nang-cap-0.30-len-0.31.md).

## v0.30.0 — 2026-12-25

Phát hành 0.30.0 (dòng `0.x`, **chỉ tag `v0.30.0`, không phải `1.0.0`**; bản **`bytes.splitn`/`bytes.replace_n`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1084`). Bất biến: `API-STD = 632` hàm / **35 module** (`632 = 273 Result + 67 Option/T? + 292 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.30.0+v030-2026-12-25-0.30-bytes-splitn-replace-n`, khoá cache ghim `d9cf668bae0f2661354d28e38acfbcfbed9870224b86f49bbe24de4371f0cb7c`.

**Thay đổi chính so với v0.29.0**

- **`bytes.splitn`/`bytes.replace_n`** (`ST-1523`/`ST-1524`, `VD-1084`, `ADR-061`): thêm `bytes.splitn(bytes, bytes, int) -> list[bytes]` (tách tối đa `n` phần, phần cuối giữ nguyên kể cả sep chưa dùng; `sep` rỗng theo bảng Rust `str::splitn` trên byte; `n=0` ⇒ `[]`, `n=1` ⇒ `[data]`) và `bytes.replace_n(bytes, bytes, bytes, int) -> bytes` (thay tối đa `n` lần khớp không chồng trái→phải; `old` rỗng theo bảng Rust `replacen` trên byte); `n < 0` ⇒ trap `VS0501` nêu tên hàm; nhị phân thật kể cả `0x00`/`0xFF`, tuyến tính, trần `MAX_LIST_ELEMS`/`MAX_BYTES`; `API-STD = 632/35` (`632 = 273 Result + 67 Option + 292 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.29-len-0.30.md`.

**Giới hạn / non-goal trung thực của v0.30.0**

`std/bytes` không thêm `split_inclusive`/`split_terminator`/`rsplitn`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.29.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.29-len-0.30.md`](docs/vi/nang-cap-0.29-len-0.30.md).

## v0.29.0 — 2026-12-25

Phát hành 0.29.0 (dòng `0.x`, **chỉ tag `v0.29.0`, không phải `1.0.0`**; bản **`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1082`). Bất biến: `API-STD = 630` hàm / **35 module** (`630 = 273 Result + 67 Option/T? + 290 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.29.0+v029-2026-12-25-0.29-bytes-trim-ascii`, khoá cache ghim `7f09474712bc6d1de9c5ad25e3824c10bf633e070648f99601c146bed662bc28`.

**Thay đổi chính so với v0.28.0**

- **`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`** (`ST-1520`/`ST-1521`, `VD-1082`, `ADR-060`): bỏ khoảng trắng ASCII đúng tập Rust `u8::is_ascii_whitespace` (space/`0x09`/`0x0A`/`0x0C`/`0x0D`; không gồm `0x0B`/`0x00`/`0x85`/`0xA0`/≥`0x80`) ở đầu+cuối/đầu/cuối; tuyến tính, nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 630/35` (`630 = 273 Result + 67 Option + 290 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.28-len-0.29.md`.

**Giới hạn / non-goal trung thực của v0.29.0**

`std/bytes` không thêm `splitn`/`replace_n`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.28.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.28-len-0.29.md`](docs/vi/nang-cap-0.28-len-0.29.md).

## v0.28.0 — 2026-12-25

Phát hành 0.28.0 (dòng `0.x`, **chỉ tag `v0.28.0`, không phải `1.0.0`**; bản **`bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1080`). Bất biến: `API-STD = 627` hàm / **35 module** (`627 = 273 Result + 67 Option/T? + 287 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.28.0+v028-2026-12-25-0.28-bytes-trim-matches`, khoá cache ghim `aaa3379c996acf91b0834685ff66926c165ef64f986a9d7ff0bce50f85889e42`.

**Thay đổi chính so với v0.27.0**

- **`bytes.trim_matches`/`bytes.trim_start_matches`/`bytes.trim_end_matches`** (`ST-1517`/`ST-1518`, `VD-1080`, `ADR-059`): cắt **lặp** `pattern` dãy byte ở đầu/cuối (nghĩa `strip_prefix`/`strip_suffix` lặp); `pattern` rỗng ⇒ nguyên `data`; không khớp/pattern dài hơn ⇒ nguyên `data`; `trim_matches` bỏ đầu trước rồi cuối phần còn lại, không cắt chồng (`b"aaa"`/`b"aa"` ⇒ `b"a"`, `b"ababa"`/`b"aba"` ⇒ `b"ba"`); tuyến tính, nhị phân thật kể cả `0x00`/`0xFF`, không trần mới; `API-STD = 627/35` (`627 = 273 Result + 67 Option + 287 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.27-len-0.28.md`.

**Giới hạn / non-goal trung thực của v0.28.0**

`std/bytes` không thêm `splitn`/`replace_n`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.27.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.27-len-0.28.md`](docs/vi/nang-cap-0.27-len-0.28.md).

## v0.27.0 — 2026-12-25

Phát hành 0.27.0 (dòng `0.x`, **chỉ tag `v0.27.0`, không phải `1.0.0`**; bản **`bytes.last_index_of`/`contains`/`count`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1078`). Bất biến: `API-STD = 624` hàm / **35 module** (`624 = 273 Result + 67 Option/T? + 284 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.27.0+v027-2026-12-25-0.27-bytes-find-count`, khoá cache ghim `04ad1d2052c493afceecfb147c4dedc92b91b7dbe2cd3dcdff4654501833151b`.

**Thay đổi chính so với v0.26.0**

- **`bytes.last_index_of`/`bytes.contains`/`bytes.count`** (`ST-1514`/`ST-1515`, `VD-1078`, `ADR-058`): `bytes.last_index_of(bytes, bytes) -> int?` vị trí byte cuối cùng (`needle` rỗng ⇒ `Some(len)`, chồng lấn cho phép, không khớp/needle dài hơn ⇒ `None`); `bytes.contains(bytes, bytes) -> bool` dãy con (`needle` rỗng ⇒ `true`); `bytes.count(bytes, bytes) -> int` đếm không chồng trái→phải (`needle` rỗng ⇒ `len+1`, `b""` ⇒ `1`); không cấp phát, tuyến tính, nhị phân thật kể cả `0x00`/`0xFF`; `API-STD = 624/35` (`624 = 273 Result + 67 Option + 284 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.26-len-0.27.md`.

**Giới hạn / non-goal trung thực của v0.27.0**

`std/bytes` không thêm `trim_matches` theo mẫu/`splitn`/`replace_n`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.26.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.26-len-0.27.md`](docs/vi/nang-cap-0.26-len-0.27.md).

## v0.26.0 — 2026-12-25

Phát hành 0.26.0 (dòng `0.x`, **chỉ tag `v0.26.0`, không phải `1.0.0`**; bản **`bytes.trim`/`trim_start`/`trim_end`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1076`). Bất biến: `API-STD = 621` hàm / **35 module** (`621 = 273 Result + 66 Option/T? + 282 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.26.0+v026-2026-12-25-0.26-bytes-trim-start-end`, khoá cache ghim `05a9808f7b12409852b5aee53787d9a8a253470984e044315abe0704744138b8`.

**Thay đổi chính so với v0.25.0**

- **`bytes.trim`/`bytes.trim_start`/`bytes.trim_end`** (`ST-1511`/`ST-1512`, `VD-1076`, `ADR-057`): `bytes.trim(bytes, bytes) -> bytes` bỏ mọi byte ở đầu và cuối `data` có trong tập byte `cutset` (`cutset` rỗng ⇒ nguyên `data`; mọi byte thuộc tập ⇒ `b""`; bảng tra 256 byte, tuyến tính, nhị phân thật kể cả `0x00`/`0xFF`), `bytes.trim_start` chỉ đầu, `bytes.trim_end` chỉ cuối; cả ba không kênh lỗi, không cần trần tài nguyên mới; `API-STD = 621/35` (`621 = 273 Result + 66 Option + 282 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.25-len-0.26.md`.

**Giới hạn / non-goal trung thực của v0.26.0**

`std/bytes` không thêm `trim_matches` theo mẫu/`splitn`/`replace_n`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.25.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.25-len-0.26.md`](docs/vi/nang-cap-0.25-len-0.26.md).

## v0.25.0 — 2026-12-25

Phát hành 0.25.0 (dòng `0.x`, **chỉ tag `v0.25.0`, không phải `1.0.0`**; bản **`bytes.rsplit`/`replace_first`/`replace_last`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1074`). Bất biến: `API-STD = 618` hàm / **35 module** (`618 = 273 Result + 66 Option/T? + 279 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.25.0+v025-2026-12-25-0.25-bytes-rsplit-replace-ends`, khoá cache ghim `49bce95274c05b24311c5e36cc299f22bcf9745a157614e8d0f766f33a3a27b2`.

**Thay đổi chính so với v0.24.0**

- **`bytes.rsplit`/`bytes.replace_first`/`bytes.replace_last`** (`ST-1508`/`ST-1509`, `VD-1074`, `ADR-056`): `bytes.rsplit(bytes, bytes) -> list[bytes]` tách phải→trái thứ tự ngược (Rust `rsplit`, kể cả sep rỗng; không khớp ⇒ `[data]`; vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên); `bytes.replace_first`/`bytes.replace_last(bytes, bytes, bytes) -> bytes` thay lần khớp không chồng đầu/cuối (không khớp ⇒ nguyên `data`; `old` rỗng ⇒ chèn đầu/nối cuối; vượt `MAX_BYTES` ⇒ trap tài nguyên); `API-STD = 618/35` (`618 = 273 Result + 66 Option + 279 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.24-len-0.25.md`.

**Giới hạn / non-goal trung thực của v0.25.0**

`std/bytes` không thêm `trim`/`splitn`/`replace_n`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.24.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.24-len-0.25.md`](docs/vi/nang-cap-0.24-len-0.25.md).

## v0.24.0 — 2026-12-25

Phát hành 0.24.0 (dòng `0.x`, **chỉ tag `v0.24.0`, không phải `1.0.0`**; bản **`bytes.join`/`split_once`/`rsplit_once`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1072`). Bất biến: `API-STD = 615` hàm / **35 module** (`615 = 273 Result + 66 Option/T? + 276 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.24.0+v024-2026-12-25-0.24-bytes-join-split-once`, khoá cache ghim `e66dec802eebcf36d0efd121753fbc8c9b4a3d1ab226abccc53c8bc50ae16a16`.

**Thay đổi chính so với v0.23.0**

- **`bytes.join`/`bytes.split_once`/`bytes.rsplit_once`** (`ST-1505`/`ST-1506`, `VD-1072`, `ADR-055`): `bytes.join(parts: list[bytes], sep: bytes) -> bytes` nối bằng `sep` (rỗng ⇒ `b""`, 1 phần ⇒ bản sao, vượt `MAX_BYTES` ⇒ trap tài nguyên như `concat`); `bytes.split_once(bytes, bytes) -> list[bytes]?` và `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` tách tại lần khớp không chồng đầu/cuối thành `Some([prefix, suffix])`/`None` (`sep` rỗng/data rỗng theo nghĩa Rust `split_once`/`rsplit_once`); `API-STD = 615/35` (`615 = 273 Result + 66 Option + 276 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.23-len-0.24.md`.

**Giới hạn / non-goal trung thực của v0.24.0**

`std/bytes` không thêm `rsplit`/`replace_first`/`trim`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.23.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.23-len-0.24.md`](docs/vi/nang-cap-0.23-len-0.24.md).

## v0.23.0 — 2026-12-25

Phát hành 0.23.0 (dòng `0.x`, **chỉ tag `v0.23.0`, không phải `1.0.0`**; bản **`bytes.split`/`bytes.replace`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1070`). Bất biến: `API-STD = 612` hàm / **35 module** (`612 = 273 Result + 64 Option/T? + 275 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.23.0+v023-2026-12-25-0.23-bytes-split-replace`, khoá cache ghim `c720663a5642d4b9154ebbf9a06c0572e393970d8f56845ffed924ffcc72913c`.

**Thay đổi chính so với v0.22.0**

- **`bytes.split`/`bytes.replace`** (`ST-1502`/`ST-1503`, `VD-1070`, `ADR-054`): `bytes.split(data, sep) -> list[bytes]` tách tại mọi lần xuất hiện không chồng trái→phải, giữ phần rỗng (`sep` rỗng ⇒ từng byte một như `str.split`; không khớp ⇒ `[data]`; vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên); `bytes.replace(data, old, new) -> bytes` thay mọi lần xuất hiện không chồng (`old` rỗng ⇒ chèn `new` tại mọi biên byte kể cả đầu/cuối như `str.replace`; không khớp ⇒ nguyên `data`; vượt `MAX_BYTES` ⇒ trap tài nguyên); `API-STD = 612/35` (`612 = 273 Result + 64 Option + 275 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.22-len-0.23.md`.

**Giới hạn / non-goal trung thực của v0.23.0**

`std/bytes` không thêm `split_once`/`rsplit`/`replace_first`/`trim`; `std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.22.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.22-len-0.23.md`](docs/vi/nang-cap-0.22-len-0.23.md).

## v0.22.0 — 2026-12-25

Phát hành 0.22.0 (dòng `0.x`, **chỉ tag `v0.22.0`, không phải `1.0.0`**; bản **Base64 URL-safe cho `str`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1068`). Bất biến: `API-STD = 610` hàm / **35 module** (`610 = 273 Result + 64 Option/T? + 273 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.22.0+v022-2026-12-25-0.22-base64-url-str`, khoá cache ghim `1b2d13c08779b472b93f141b281094a7c001d649f658cfdaa0e4efd04b8c354b`.

**Thay đổi chính so với v0.21.0**

- **`base64.encode_url_str`/`decode_url_str`** (`ST-1499`/`ST-1500`, `VD-1068`, `ADR-053`): biến thể URL-safe RFC 4648 §5 không padding cho `str` (UTF-8 bytes), khớp `encode_url_bytes(bytes.from_str(s))`; `decode_url_str(str) -> Result[str, Error]` cùng quy tắc/lỗi `decode_url` rồi kiểm UTF-8 nghiêm ngặt (byte không phải UTF-8 ⇒ `Err(Error)` dữ liệu `"base64: byte giải mã không phải UTF-8"`); `API-STD = 610/35` (`610 = 273 Result + 64 Option + 273 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.21-len-0.22.md`.

**Giới hạn / non-goal trung thực của v0.22.0**

`std/base64` không thêm streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.21.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.21-len-0.22.md`](docs/vi/nang-cap-0.21-len-0.22.md).

## v0.21.0 — 2026-12-25

Phát hành 0.21.0 (dòng `0.x`, **chỉ tag `v0.21.0`, không phải `1.0.0`**; bản **Mức nén `std/compress`**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1066`). Bất biến: `API-STD = 608` hàm / **35 module** (`608 = 272 Result + 64 Option/T? + 272 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.21.0+v021-2026-12-25-0.21-compress-encode-level`, khoá cache ghim `b80358500ddaf9ede9c7e4e1c014ced6704a0b0dc19ebc5e3dbf04f943ecc189`.

**Thay đổi chính so với v0.20.0**

- **`compress.{gzip,zlib,deflate}_encode_level`** (`ST-1496`/`ST-1497`, `VD-1066`, `ADR-052`): 3 hàm nén có mức `level` kiểu `int` trong `0..=9` (`Compression::new(level)`; `0` = stored, `9` = tối đa, `6` khớp `*_encode` mặc định); ngoài `0..=9` ⇒ `Err(Error)` dữ liệu `"mức nén phải trong 0..=9"`, không panic/trap; giữ trần 64 MiB/lỗi dữ liệu/chéo định dạng của decode; `API-STD = 608/35` (`608 = 272 Result + 64 Option + 272 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.20-len-0.21.md`.

**Giới hạn / non-goal trung thực của v0.21.0**

`std/compress` không thêm streaming, zip archive hay mức nén ngoài `0..=9`; các non-goal của `v0.20.0` giữ nguyên (`base64` chưa streaming; `get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.20-len-0.21.md`](docs/vi/nang-cap-0.20-len-0.21.md).

## v0.20.0 — 2026-12-25

Phát hành 0.20.0 (dòng `0.x`, **chỉ tag `v0.20.0`, không phải `1.0.0`**; bản **DEFLATE thô RFC 1951**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1064`). Bất biến: `API-STD = 605` hàm / **35 module** (`605 = 269 Result + 64 Option/T? + 272 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.20.0+v020-2026-12-25-0.20-compress-deflate`, khoá cache ghim `02ce0aef074b040e80d11cc6e444817d6862e149cbd664d5596530ca5285db02`.

**Thay đổi chính so với v0.19.0**

- **`compress.deflate_encode`/`deflate_decode`** (`ST-1493`/`ST-1494`, `VD-1064`, `ADR-051`): luồng DEFLATE thô RFC 1951 (không header zlib/gzip, không checksum) trên `bytes`; `flate2` `DeflateEncoder`/`DeflateDecoder` (`Compression::default`); `deflate_decode` đọc khối 8 KiB, trần đầu ra 64 MiB chống zip-bomb, dữ liệu hỏng/vượt trần ⇒ `Err(Error)` dữ liệu, không panic/trap; ba định dạng gzip/zlib/deflate phân biệt; thêm mẫu deflate vào fuzz decoder runtime; `API-STD = 605/35` (`605 = 269 Result + 64 Option + 272 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.19-len-0.20.md`.

**Giới hạn / non-goal trung thực của v0.20.0**

`std/compress` không thêm streaming, zip archive hay mức nén tuỳ biến (`Compression::default` cố định); các non-goal của `v0.19.0` giữ nguyên (`base64` chưa streaming; `get_resp_bytes*`/`request_bytes*` chưa redirect/streaming thân, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.19-len-0.20.md`](docs/vi/nang-cap-0.19-len-0.20.md).

## v0.19.0 — 2026-12-25

Phát hành 0.19.0 (dòng `0.x`, **chỉ tag `v0.19.0`, không phải `1.0.0`**; bản **Base64 URL-safe bytes & tối ưu mã hoá**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1062`). Bất biến: `API-STD = 603` hàm / **35 module** (`603 = 267 Result + 64 Option/T? + 272 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.19.0+v019-2026-12-25-0.19-base64-url-bytes-hex-perf`, khoá cache ghim `1cd4a40a7471cf047185a6cb5ce43ea08f502bc3005806304236c37b494003bb`.

**Thay đổi chính so với v0.18.0**

- **`base64.encode_url_bytes`/`decode_url_bytes`** (`ST-1489`/`ST-1491`, `VD-1062`, `ADR-050`): biến thể URL-safe RFC 4648 §5 không padding cho `bytes` (`decode_url_bytes` trả `Result[bytes, Error]`), đồng nhất `encode_url`/`decode_url`; `API-STD = 603/35` (`603 = 267 Result + 64 Option + 272 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.18-len-0.19.md`.
- **Tối ưu mã hoá `base64`/`hex`** (`ST-1490`): `base64.encode*` ghi `Vec<u8>`/`from_utf8` khối 3 byte (A/B 12 KB × 1000 interp 20→13 ms, VM 18→11 ms ~−35%/−39%); `hex_lower`/`hex_parse` dùng `Vec<u8>`/bảng tra 256 byte (hex encode+decode interp 44→35 ms, VM 33→30 ms ~−20%/−9%), giữ nguyên output/vị trí lỗi.

**Giới hạn / non-goal trung thực của v0.19.0**

`std/base64` không thêm streaming; các non-goal của `v0.18.0` giữ nguyên (`get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.18-len-0.19.md`](docs/vi/nang-cap-0.18-len-0.19.md).

## v0.18.0 — 2026-12-25

Phát hành 0.18.0 (dòng `0.x`, **chỉ tag `v0.18.0`, không phải `1.0.0`**; bản **HTTP response bytes & tối ưu base64**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1060`). Bất biến: `API-STD = 601` hàm / **35 module** (`601 = 266 Result + 64 Option/T? + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.18.0+v018-2026-12-25-0.18-http-get-resp-bytes-base64-lookup`, khoá cache ghim `916870d50ca90ff41e6d56a68dee2bf664790e0622d44d417e225becb4b7d4f7`.

**Thay đổi chính so với v0.17.0**

- **`http.get_resp_bytes`/`http.get_resp_bytes_timeout`** (`ST-1485`/`ST-1487`, `VD-1060`, `ADR-049`): GET nhị phân trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho **mọi mã HTTP**, không tự theo redirect, gzip 2xx, cookie jar; H1 + H2 sync + frame async reactor `HinhDang::DayDuBytes` (cap fail-closed); tương đương `http.request_bytes("GET", url, b"", {})`; `API-STD = 601/35` (`601 = 266 Result + 64 Option + 271 không kênh`); tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide `docs/vi/nang-cap-0.17-len-0.18.md`.
- **Tối ưu `std/base64` decode** (`ST-1486`): bảng tra 256 byte thay quét tuyến tính, giữ nguyên quy tắc padding/bit đệm/thông điệp lỗi; A/B benchmark release 16 KB × 1000: interp 89→21 ms, VM 85→20 ms (~−76%).

**Giới hạn / non-goal trung thực của v0.18.0**

`http.get_resp_bytes*` không tự theo redirect (3xx trả `Ok` kèm `Location`), chưa streaming thân response; các non-goal của `v0.17.0` giữ nguyên (multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.17-len-0.18.md`](docs/vi/nang-cap-0.17-len-0.18.md).

## v0.17.0 — 2026-12-25

Phát hành 0.17.0 (dòng `0.x`, **chỉ tag `v0.17.0`, không phải `1.0.0`**; bản **HTTP request bytes**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`/`VD-1058`). Bất biến: `API-STD = 599` hàm / **35 module** (`599 = 264 Result + 64 Option/T? + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.17.0+v017-2026-12-25-0.17-http-request-bytes`, khoá cache ghim `19c2e0293d02abe2eaa43687d123105dd3db958dff4db49a6398383b7a707612`.

**Thay đổi chính so với v0.16.0**

- **`http.request_bytes`/`http.request_bytes_timeout`** (`ST-1482`/`ST-1483`, `VD-1058`, `ADR-048`): gửi một request HTTP với thân nhị phân `bytes` (trần 8 MiB), trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho **mọi mã HTTP**, không tự theo redirect; validate method/header như `http.request`, cookie jar, gzip 2xx; H1 + H2 sync (`NetHost::http2_request`), frame async reactor `HinhDang::DayDuBytes` (H1/H2, `cap[Net]` fail-closed, không fallback blocking); lỗi `Err(Error)` `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`; `API-STD = 599/35`; tài liệu 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide.

**Giới hạn / non-goal trung thực của v0.17.0**

`http.request_bytes*` không tự theo redirect (3xx trả `Ok` kèm `Location`), chưa streaming thân request/response; các non-goal của `v0.16.0` giữ nguyên (multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control); soak 24h chưa chạy. Chi tiết: [`docs/vi/nang-cap-0.16-len-0.17.md`](docs/vi/nang-cap-0.16-len-0.17.md).

## v0.16.0 — 2026-12-25

Phát hành 0.16.0 (dòng `0.x`, **chỉ tag `v0.16.0`, không phải `1.0.0`**; bản **HTTP nhị phân/multipart, hiệu năng & hardening**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1056`). Bất biến: `API-STD = 597` hàm / **35 module** (`597 = 262 Result + 64 Option/T? + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.16.0+v016-2026-12-25-0.16-http-bytes-multipart-perf`, khoá cache ghim `2a09768d561d6d01c887626fead04a8e1f685cd204f9e95450c8682e0a2209ee`.

**Thay đổi chính so với v0.15.0**

- **`http.get_bytes`/`http.get_bytes_timeout`** (`ST-1452`/`ST-1453`/`ST-1456`, `VD-1045`/`VD-1046`/`VD-1049`, `ADR-047`): GET nhị phân giữ nguyên byte (`Result[bytes, Error]`), redirect ≤5, cookie jar, gzip, trần 8 MiB, chỉ 2xx `Ok`; chạy cả blocking lẫn frame async qua reactor (`HinhDang::ThanBytes`, cap fail-closed, không fallback blocking); thông điệp lỗi sync≡async.
- **`http.parse_multipart(content_type, body)`** (`ST-1449`/`ST-1451`/`ST-1461`/`ST-1468`, `VD-1043`/`VD-1052`, `ADR-046`): parse `multipart/form-data` văn bản UTF-8 trả `Result[list[map[str, str]], Error]` mỗi phần `{name, filename, content_type, body}`; boundary RFC 2046, trần 8 MiB/64 KiB/100 header/1024 phần/64 tham số; hỗ trợ `filename*` RFC 5987 UTF-8 (ưu tiên hơn `filename`) + obs-fold; từ chối ký tự điều khiển trong header (C0 khác HTAB/DEL); thân phần vẫn tự do.
- **Hiệu năng đo được**: `stream.fold` VM dùng `Host::call_2` + `TinyLambda` 2 tham số (`ST-1450`, `VD-1044`; `streambench` VM ~−28%, so `v0.15.0` −30,7%); `json.get_path*` mượn node (`ST-1454`, `VD-1047`; `jsonbench` VM ~−8%); `toml.decode` tiêu thụ `Node` + `TenJson` (`ST-1458`, `VD-1050`; interp `tombbench` 18→17 ms); `toml.encode` ghi trực tiếp `String` đích (`ST-1479`, `VD-1055`; encode-only VM −25%, interp −15%).
- **Sửa lỗi**: `std/ini` từ chối NUL khi parse và quote đôi giá trị mở đầu `'` khi encode (`ST-1459`, `VD-1051`, do fuzz phát hiện); `vis lint --fix` xoá `L003 unused-import` đơn dòng an toàn (`ST-1455`, `VD-1048`).
- **Kiểm chứng & ổn định**: `vis-state-check` khoá hằng đóng băng `VBC1`/plugin ABI v3/lock v4 (`ST-1466`, `VD-1053`); fuzz tất định decoder JSON/TOML/INI, runtime compress/shell/multipart, TZif/POSIX footer, HTTP parser, base64/url/csv/semver/text/hex (chạy dài 2–8h mỗi loại, 0 vi phạm); ổn định test dưới tải (`ST-1457`, `ST-1462`, `ST-1467`, `ST-1469`..`ST-1478`); soak 10/10 vòng, 3-OS native full + WASI (chi tiết journal phát hành).

**Giới hạn / non-goal trung thực của v0.16.0**

`http.parse_multipart` chưa nhận phần nhị phân; `http.get_bytes*` chỉ GET, chưa trả `status`/`headers` kèm bytes; TLS/HTTP2 server, `Future` lười/`Task` redesign, `Iterator`/`for await`, `Decimal`, `@json`/`@cfg`, labeled break/continue, named/default args std, coherence/orphan/object-safety, plugin bytes streaming, debugger DAP/coverage, ViShell job control vẫn non-goal. Soak 24h chưa chạy (fuzz dài 2–8h mỗi loại đã chạy, 0 vi phạm); 3-OS/WASI/soak 10 vòng/fuzz ghi ở journal phát hành. Không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`. Chi tiết: [`docs/vi/nang-cap-0.15-len-0.16.md`](docs/vi/nang-cap-0.15-len-0.16.md).


- **`toml.encode` ghi trực tiếp vào chuỗi đích** (`ST-1479`, `VD-1055`): bỏ cấp phát `String` trung gian cho khoá/scalar/inline, không clone khoá, `path` mượn `&str` từ map gốc; giữ nguyên byte đầu ra/thông điệp lỗi. A/B encode-only 20.000 vòng (5 cặp xen kẽ `taskset -c 8`): VM `51 → 38 ms` (~−25%), interp `89 → 76 ms` (~−15%); `tombbench` tổng (decode chiếm chính) `11/17 → 11/17 ms` không đo được thay đổi. Không đổi API/`API-STD`/`VBC1`/`Value` 32B.
- **`http.parse_multipart` từ chối ký tự điều khiển trong header** (`ST-1468`, tiếp `ADR-046`): header phần chứa C0 khác HTAB hoặc DEL (NUL, CR/LF trần…) ⇒ `Err(Error)` dữ liệu; thân phần vẫn giữ nguyên UTF-8 tự do (kể cả NUL/CTL). Không đổi API/`API-STD`.
- **`vis-state-check` khoá máy các hằng đóng băng** (`ST-1466`, `VD-1053`, 0.16-3): thêm kiểm nguồn `VBC1 MAGIC=VBC1` + `VERSION=2`, `VIS_PLUGIN_ABI_V3=3`, `LOCK_PHIEN_BAN=4`; trôi im lặng ⇒ checker đỏ, đổi có chủ đích phải kèm `VD`/ADR và cập nhật checker.
- **`http.parse_multipart` hỗ trợ `filename*` RFC 5987 và obs-fold** (`ST-1461`, tiếp `VD-1043`/`ADR-046`): `filename*` chỉ nhận charset UTF-8, percent-decode chuẩn attr-char, ưu tiên hơn `filename` (charset khác/percent hỏng/UTF-8 hỏng/CRLF mã hoá ⇒ `Err` dữ liệu); dòng header gấp (bắt đầu SP/HTAB) nối vào giá trị trước bằng một khoảng trắng; phần nhị phân vẫn là non-goal. Không đổi API/`API-STD`.
- **Sửa hai lỗi INI phát hiện bởi fuzz decoder mới** (`ST-1459`): (1) `ini.parse` từ chối ký tự NUL kèm số dòng (trước đây nhận NUL nhưng `encode` lại từ chối ⇒ không roundtrip); (2) `ini.encode` quote đôi giá trị mở đầu bằng `'` (trước đây ghi trần khiến `parse` hiểu là chuỗi literal chưa đóng ⇒ INI sinh ra không đọc lại được). Thêm fuzz tất định `vis-core/tests/core_it/fuzz_decoders.rs` cho `json`/`toml`/`ini` (mặc định 5.000 ca trong gate, chạy dài bằng `VIS_DECODER_CA`/`VIS_DECODER_SECONDS`), kiểm không panic + roundtrip khi decode OK.
- **`toml.decode` bỏ clone cây trung gian + nội bộ hoá tên `Json`** (`ST-1458`, `VD-1050`): `node_to_value` tiêu thụ `Node` theo giá trị (bỏ clone `String`/`BTreeMap` mỗi nút) và dùng `TenJson` thread-local như `json.decode` (0 tra `NAME_CACHE` mỗi nút); A/B `tombbench` 5 cặp xen kẽ (`taskset -c 8`, `--runs 5`, có fuzz nền): interp median `18 → 17 ms` (4/5 cặp new thấp hơn hoặc bằng), VM `12 → 12 ms` (nhiễu ms thô, không nhận cải thiện); không đổi API/`API-STD`/`VBC1`/`Value` 32B.
- **Sửa thông điệp lỗi sync `http.get_bytes*` khớp frame async** (`ST-1456`, `VD-1049`): bỏ tiền tố tên hàm trong thông điệp lỗi sync (giờ sync ≡ async ≡ `http.get`: `HTTP 404`, `quá 5 lần chuyển hướng HTTP (tối đa 5)`), `kind="network"`/`code=<tên hàm>` giữ nguyên; thêm test E2E khoá redirect tương đối, gzip và trần 5 lần chuyển hướng trên cả sync/async × interp/VM. Không đổi API/`API-STD`.
- **`vis lint --fix` xoá được `L003 unused-import` đơn dòng** (`ST-1455`, `VD-1048`): khi câu `use`/`from ... use` chỉ có đúng một mục không dùng và chiếm trọn một dòng (chỉ khoảng trắng hai bên, không chú thích/mã khác), gợi ý sửa là xoá cả dòng; import nhiều mục hoặc dùng chung dòng giữ nguyên (không sửa mù). Không đổi API/`API-STD`.
- **`json.get_path*` mượn node con trên đường dot-path** (`ST-1454`, `VD-1047`): `tra` trả `&Value` (không clone trung gian, `VisMap::get_str` không cấp chuỗi khoá) rồi clone một lần ở cuối; giữ nguyên ngữ nghĩa `get_path`/`get_path_*`. A/B `jsonbench` 5 cặp xen kẽ (`taskset -c 4`, `--runs 5`, có fuzz nền): VM median `12 → 11 ms` (~−8%, cả 5 cặp new ≤ base), interp `23 → 22 ms` (nhiễu ms thô); không đổi API/`API-STD`/`VBC1`/`Value` 32B.
- **`http.get_bytes(url)`/`http.get_bytes_timeout(url, ms) -> Result[bytes, Error]`** (`ST-1452`, `VD-1045`, `ADR-047`): GET nhị phân giữ nguyên byte (không lossy UTF-8), theo redirect tối đa 5, cookie jar, gzip, trần 8 MiB; chỉ 2xx ⇒ `Ok(bytes)`, lỗi HTTP/mạng/cap là `Err(Error)`/trap `VS0604` như `http.get`; hỗ trợ cả frame async qua cùng state machine reactor (`HinhDang::ThanBytes`, không fallback blocking). `API-STD` tại `v0.16.0`: `597/35` (`597 = 262 Result + 64 Option + 271 không kênh`; `v0.15.0`: `594/35`).
- **`stream.fold` nhanh hơn trên VM** (`ST-1450`, `VD-1044`): thêm `Host::call_2` (mặc định gọi `Host::call`) và `TinyLambda::Add2/Sub2/Mul2` cho callback 2 tham số `(acc, x) => acc ± x`/`acc * x` kiểu `int` (checked; tràn/sai kiểu/`float`/closure khác mẫu rơi đường chuẩn byte-exact). `streambench` VM median `88 → 63 ms` (~−28%, 5 cặp A/B xen kẽ `taskset -c 4`, có tải fuzz nền; interp không đổi ngoài nhiễu). Không đổi `API-STD`/`VBC1`/`Value` 32B.
- **`http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]`** (`ST-1449`, `VD-1043`, `ADR-046`): parser `multipart/form-data` thuần, additive; mỗi phần `{name, filename, content_type, body}` (đều `str`), boundary RFC 2046, `Content-Disposition: form-data` (cần `name`), bỏ qua preamble/epilogue; trần 8 MiB body, 64 KiB/100 header mỗi phần, 1024 phần, 64 tham số mỗi header; chỉ phần UTF-8 (chưa hỗ trợ nhị phân/`filename*`/obs-fold). `API-STD` tạm thời sau `ST-1449`: `595/35` (`595 = 260 Result + 64 Option + 271 không kênh`; `v0.15.0`: `594/35`).

## v0.15.0 — 2026-12-21

Phát hành 0.15.0 (dòng `0.x`, **chỉ tag `v0.15.0`, không phải `1.0.0`**; bản **hardening & production readiness**, additive, không phá vỡ tương thích, không `vis migrate`; quyết định phát hành `VD-1040`, phạm vi theo `VD-1014`). Bất biến: `API-STD = 594` hàm / **35 module** (`594 = 259 Result + 64 Option/T? + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (ngoại lệ `regex-lite` lịch sử và `signal-hook-registry` kéo bắc cầu bởi `tokio/signal` theo `ADR-043`); `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.15.0+v015-2026-12-20-0.15-hardening-select-http-sync`, khoá cache ghim `6d44daec008f5a7fd0d05410b36670608e04116fd4e4788e38cfdb283848306b`.

**Thay đổi chính so với v0.14.0**

- **`select:`** (`ST-1441`/`ST-1442`, `ADR-045`): khối thụt lề `select:` với `recv`/`send` trên nhiều `Chan[T]` khác kiểu, `await <Task[T]>`, `timeout`, `else`, guard; fairness xoay vòng, kênh đóng recv ⇒ `None`, deadlock `VS0505`, huỷ dọn sạch waiter/timer/claim; hạ bằng builtin nội bộ `$select_wait`/`$select_take` (không thêm HIR/opcode/`VBC1`), parity interp≡VM.
- **`Error.kind`/`Error.code`/context** (`ST-1417`/`ST-1419`/`ST-1422`/`ST-1427`): phân loại lỗi máy đọc được trên toàn stdlib, `.context(...)` giữ chuỗi `Error.source`; cú pháp dựng `Error` cũ vẫn hợp lệ.
- **`std/sync` 26 hàm** (`ST-1418`–`ST-1424`): `AtomicInt`/`AtomicBool`, `Mutex`/`RwLock`/`Once` closure-scoped, `WaitGroup` timeout hữu hạn, `Semaphore` timeout hữu hạn; `Value::Sync` 32B, `SendValue::Sync`.
- **Bộ nhớ & stream** (`ST-1407`, `ST-1415`, `ST-1423`, `ST-1425`): Drop lặp cho list/map/set/record/enum/ref (50k lồng stack 1 MiB), `CycleTracker` thu vòng `ref`; `stream.zip` không kéo thừa phía dài khi ước lượng được, `try_collect`/`try_for_each` dừng sớm ở `Err`, `flat_map` nhận callback trả `list[U]`/`stream[U]`.
- **`defer` LIFO khi trap/`panic`** (`ST-1416`): giữ trap gốc; `Pending` chỉ treo nên không chạy defer.
- **Mạng/HTTP sản xuất** (`ST-1432`–`ST-1440`, `ADR-020`/`ADR-043`/`ADR-044`): `VIS_SSRF_GUARD` chống SSRF/DNS pinning; `http.sse(stream[str]) -> HttpResp` streaming; graceful drain `X-Vis-Shutdown`; nhịp nghỉ thích nghi HTTP server (debug keep-alive 1224,5→241,8 µs/req ~−80%); `SIGINT`/`SIGTERM`/Ctrl-C + drain; huỷ hợp tác tại safe point 1024 bước; `cap[Net]` fail-closed audit toàn module.
- **Plugin ABI v3 runtime** (`ST-1401`/`ST-1439`): cưỡng chế động `memory_max` (wasmtime/Python/Node) và `fuel` (wasmtime/Python; Node fail-closed); stress 100 plugin ác ý (fd Linux 4→4, 3,21 s).
- **DX/tooling/wasm** (`ST-1398`–`ST-1406`, `ST-1412`–`ST-1414`, `ST-1426`, `ST-1428`–`ST-1431`): profile worker/async đầy đủ, REPL giữ `use`/lịch sử/`:doc`/alias thời gian, `vis bench --compare --threshold`, bench 11 bài, `vis fmt --line-width`, `vis lint --fix` L001, fixture `before_each`/`after_each` (chạy cả khi trap), wasm gzip-9 1.369.143 B tại bản 0.15.0 (ST-1403 ban đầu 1.335.798 B, −35,0%) + cổng 1,80/1,90 MiB, web worker `--vm`.

**Giới hạn / non-goal trung thực của v0.15.0**

Chưa có bounded blocking pool cho `fs`/DNS/`sqlite`/`proc`; `select:` chưa có nhánh `Future` lười/chưa làm biểu thức; chưa có HTTP multipart, attribute `@json`/`@cfg`, labeled break/continue, TLS/HTTP2 server, `Decimal`, plugin bytes streaming, debugger DAP/coverage lcov, ViShell job control. Soak 24h/fuzz 8h chưa chạy trên bản phát hành; 3-OS/WASI/soak 10 vòng/fuzz ngắn được ghi ở journal phát hành. Không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`. Chi tiết: [`docs/vi/nang-cap-0.14-len-0.15.md`](docs/vi/nang-cap-0.14-len-0.15.md).

## v0.14.0 — 2026-12-19

Phát hành 0.14.0 (dòng `0.x`, **chỉ tag `v0.14.0`, không phải `1.0.0`**; không `vis migrate`, không thay đổi phá vỡ tương thích; quyết định phát hành `VD-1011`, phạm vi theo `VD-1010`). Trọng tâm duy nhất của bản này là **bộ kiểu thời gian hạng nhất + múi giờ IANA/DST + TOML local date-time** (`ST-1393`). Bất biến: `API-STD = 565` hàm / **34 module** (`565 = 248 Result + 64 Option/T? + 253 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới; `MsgId` catalog **631** mẫu 5 ngữ. Nhãn cache `0.14.0+v014-2026-12-19-0.14-time-types-tz-dst-toml`, khoá cache ghim `60e2ec5ee7d7a9345e028ad2becca01a266a4642587027e72d04daeb50403541`.

**Thay đổi chính so với v0.13.0**

- **Bảy kiểu thời gian hạng nhất** (`Value::Time(Rc<TimeValue>)`, `Value` vẫn 32B; `ST-1393`): `Instant` (mốc UTC mili-giây), `DateTime` (instant + offset cố định ±23:59), `TimeZone` (`Utc`/offset cố định/tên IANA), `ZonedDateTime` (instant + `TimeZone` + offset), `PlainDate`, `PlainTime`, `PlainDateTime` (lịch dân sự không múi giờ). Độ chính xác mili-giây, lịch proleptic Gregorian năm `0000..=9999`; so sánh `==`/`!=`, `cmp`/`hash`, in được bằng `show`/`str`, gửi được sang worker qua `SendValue::Time`; gán sai kiểu bị từ chối tĩnh `VS0412`.
- **`std/time` thêm 63 hàm** (22 → 85 hàm; `API-STD = 565/34`): nhóm `Instant` 6, `DateTime` 10, `TimeZone`/zone 6, `ZonedDateTime` 13, `PlainDate` 9, `PlainTime` 8, `PlainDateTime` 11 — dựng/parse/format/đổi kiểu/số học lịch (`add_days`/`diff_days`/`add_ms`/`weekday`/`start_of_day`/`at_offset`/`with_zone`). Method sugar ngắn qua `time_method_alias` (ví dụ `d.format()`, `i.epoch_ms()`, `zdt.format()`, `pd.add_days(1)`, `p.in_zone(z, "reject")`), tyck và runtime khớp nhau; gọi đầy đủ `time.*` vẫn giữ nguyên.
- **DST gap/fold tường minh**: `zoned_from_plain(pdt, zone, policy)` (và `pdt.in_zone(zone, policy)`) nhận chuỗi `reject|earlier|later|compatible`; gap: `reject` ⇒ `Err`, `earlier` = mốc sớm nhất, `later`/`compatible` = mốc muộn nhất; fold: `reject` ⇒ `Err`, `earlier`/`compatible` = mốc sớm nhất, `later` = mốc muộn nhất. `zoned_start_of_day` dùng `compatible`.
- **Provider tzdb IANA**: ưu tiên `/usr/share/zoneinfo`, override `VIS_TZDIR` rồi `TZDIR` (tuyệt đối), TZif v1–v4 (chặn traversal/symlink/>1 MiB, cache 32 mục); **fallback nhúng 33 múi giờ IANA phổ biến** cho target native khi thiếu/lỗi tzdb hệ thống (Windows, tối giản); WASM không nhúng bảng tzdb (giữ ngân sách gzip ≤ 2 MiB) — dùng UTC/offset cố định/`VIS_TZDIR`.
- **TOML local date/time/local date-time**: `std/toml` decode/encode thêm local date-time (`1979-05-27T07:32:00`, dấu cách chuẩn hoá thành `T`), local date (`1979-05-27`), local time (`07:32:00`) dạng chuỗi canonical trong `Json.Str`; encode in không quote nếu hợp lệ; giữ độ chính xác phân số gốc tới 9 chữ số. Không phá vỡ API cũ.

**Giới hạn / non-goal trung thực của v0.14.0**

Không phải toàn bộ Temporal: chỉ 7 kiểu trên, mili-giây (không nano), năm `0000..=9999`, chỉ lịch Gregorian, chưa có format tuỳ biến cho kiểu mới; `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `DateTime` không giữ dấu `-00:00`; parser TZif vẫn subset (footer POSIX TZ cơ bản); bảng tzdb nhúng chỉ 33 múi giờ (native), tên IANA khác cần tzdb hệ thống/`VIS_TZDIR`, WASM thiếu tzdb ⇒ `Err`; `sleep_ms` vẫn đồng bộ. Các hạng mục hardening/đồng thời/HTTP/plugin runtime trong kế hoạch `0.14.0` rộng hơn (`KE-HOACH-0.14.0.md`) **chưa làm** trong bản này; soak 24h/fuzz 8h chưa chạy trên bản phát hành; không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`. Chi tiết: [`docs/vi/nang-cap-0.13-len-0.14.md`](docs/vi/nang-cap-0.13-len-0.14.md).

## v0.13.0 — 2026-12-19

Phát hành 0.13.0 (dòng `0.x`, **chỉ tag `v0.13.0`, không phải `1.0.0`**; bản feature-complete hướng `1.0.0`, phá vỡ tương thích có kiểm soát, không shim, **không có `vis migrate`**; quyết định phát hành dự kiến `VD-1008`). Bất biến: `API-STD = 502` hàm / **34 module**, `API-CODES = 59`, `VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`; 0 `unsafe`; 0 dependency Cargo ngoài workspace mới (dùng `unicode-normalization`/`flate2` đã có trong workspace); `MsgId` catalog **631** mẫu 5 ngữ (`vi/en/ja/zh/ko`). Nhãn cache `0.13.0+v013-2026-12-19-0.13-refweak-defer-lint-time-net-shell-caps-abi3`, khoá cache ghim `52e4fdc7761e8d010e6b62d83b2911635faa0a1a8267617020118a95f8ca5375`. Bằng chứng phát hành: xem `agent/JOURNAL/2026-12-19-v0.13.0-release.md` và `agent/reports/R203-viscript.md`.

**Thay đổi chính so với v0.12.0**

- **Bộ nhớ & ngôn ngữ** — `ref[T]`/`weak[T]` thật (`ST-1369`): `ref(expr)` tạo ô nhớ heap, bỏ hẳn identity cũ (**breaking**), `get`/`set`/`replace`/`weak`/`is_alive`, `weak.upgrade`/`is_alive`, so sánh theo danh tính, mượn xung đột trap `VS0501` (`t0626`), không `Sendable` (`VS0508`); `defer <expr>` từ khoá mềm LIFO theo phạm vi lexical (`ST-1370`); derives `Default`/`Ord`/`Hash` cho `type`/`enum` cụ thể và generic, kèm `x.cmp(y)`/`x.hash()` phổ quát và ràng buộc `[T: Ord]`/`[T: Hash]` (`ST-1388`, `ADR-038`).
- **Stream adapter lười** (`ST-1386`, `ADR-036`) — `stream[T]` thêm 12 phương thức (`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`, `last`, `nth`), tổng **20**; tổng phương thức lõi **97**.
- **Thư viện chuẩn mở rộng lên `API-STD = 502/34`** — `std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`; `std/time` RFC 3339 + IANA/DST qua `time.zone_offset`/`time.format_rfc3339_zone` (`ST-1385`, TZif v1–v4); `std/net` UDP/DNS (`ST-1379`); `std/crypto` BLAKE3 (`blake3`/`blake3_bytes`, `ST-1382`); `std/toml` offset date-time; mô hình lỗi `502 = 216 Result + 64 Option + 222 không kênh`.
- **Cưỡng chế quyền** (`ST-1387`, `ADR-039`) — `cap[Env]` (allowlist `@ "TÊN"`/`@ "*"`/trần, lọc `env.vars`) và `cap[Term]` (toàn bộ `term.*` + `io.is_tty`/`read_line`/`read_stdin`); thiếu ⇒ trap `VS0604` (exit 2), chỉ nêu tên biến.
- **Công cụ phát triển** — `vis lint` L001–L005 (allow/deny, JSON/SARIF, fix an toàn L004, `[lint]` trong `vis.toml`, `ST-1371`); `vis test` xuất JUnit XML (`--reporter junit`/`--junit`/`--junit-out`, `ST-1377`) và snapshot `.snap`/`--update-snapshots` (`ST-1383`); `vis check --format text|json|sarif` (`ST-1378`); `vis run --profile <path>` ghi JSON một dòng subset (`ST-1390`, `ADR-040`; giới hạn `--workers > 1`/entry async có thể thiếu `main`); REPL giữ trạng thái qua khối/biểu thức, `:load` nguyên tử, không tự chạy `fn main`, top-level `await` (`ST-1372`); LSP tách `goi_y` + auto-import `use std/<module>` (`ST-1374`).
- **Plugin ABI v3** (`ST-1384`, `ADR-040`) — `VIS_PLUGIN_ABI_V3 = 3`, thương lượng export/handshake/manifest v1/v2/v3; manifest v3 `timeout_ms` thực thi thật, `memory_max` kiểm tĩnh trên wasm, `fuel` parse/validate (**chưa cưỡng chế runtime**), cap manifest chỉ nhận `Dir|File|Net|Proc|Env|Term`; **chưa có** bytes streaming.

**Giới hạn / non-goal trung thực của v0.13.0**

Chưa có `Future[T]` lười/`Task[T]` redesign, trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`, TOML local date/time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; `ref` chưa tích hợp `CycleTracker`; `defer` chưa chạy khi trap/`Pending`; `flat_map` chỉ nhận callback trả `list[U]`; derives chưa có `#[default]` và chưa dò sâu instantiation generic lồng; plugin ABI v3 chưa có bytes streaming/fuel runtime; soak 24h/fuzz 8h chưa chạy trên bản này. Không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`.

## v0.12.0 — 2026-12-19

Phát hành 0.12.0 (dòng `0.x`, chưa phải `1.0.0`; kế hoạch `VD-950`, hoàn tất `0.12-0..0.12-50` và chốt phát hành `VD-1000`): kiểu `path`/`PathLike` cho thư viện chuẩn, website render toàn bộ `docs/` đa ngữ kèm tìm kiếm, mở rộng mạnh LSP/REPL/CLI, tối ưu hiệu năng có đo và vá an toàn TOCTOU đọc `fsio`. Giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `Value` 32B; 0 `unsafe`, 0 dependency Cargo ngoài mới; **không có `vis migrate`** (xem `docs/vi/nang-cap-0.11-len-0.12.md`).

**Phát hành 2026-12-19 (`VD-1005`)**: tag annotated `v0.12.0` trỏ `9079e4735`; GitHub Release [`v0.12.0`](https://github.com/vifast-oss/ViScript/releases/tag/v0.12.0) `Latest` 14 asset ký Ed25519 (`SHA256SUMS` `04a527cf…`), tải lại verify 13/13 + E2E cài live PASS; web deploy `build-20261219110823` (live 5 ngữ/reference 461/wasm `ec953d0f…`/`/healthz` PASS). Bằng chứng chi tiết: `agent/reports/R202-viscript.md`, `agent/JOURNAL/2026-12-19-v0.12.0-release.md`.

**Thay đổi chính so với v0.11.0**

- **Ngôn ngữ, đường dẫn & an toàn** — thêm kiểu `path` + `path(x)` (`ST-1292`); `PathLike = str | path` cho `std/fs`, `std/path`, `sqlite.open`/`open_with`, `proc.*` (`cmd`/`cwd`) và method sugar `std/path.*` trên `path` (`ST-1297`, `ST-1300`, `ST-1304`, `ST-1306`, `ST-1309`, `ST-1319`); vá TOCTOU đọc `fsio` (`ST-1290`); reset VM safety fuel theo từng request HTTP (`ST-1296`); tối ưu fast-path nối chuỗi/format và các điểm nóng benchmark có đo A/B (`ST-1293`, `ST-1299`, `docs/BENCHMARKS.md`).
- **Website & tài liệu** — website render toàn bộ tài liệu `docs/` theo 5 ngôn ngữ + fallback `vi` (canonical/hreflang/sitemap/SSR) (`ST-1287`), tìm kiếm tĩnh 5 ngữ (`ST-1298`); `vis doc --std --search` AND, `--std --methods` (85 phương thức) + `--module <receiver>`, `vis doc <path> --search`, `vis explain --search --long` (`ST-1308`, `ST-1317`, `ST-1321`, `ST-1322`, `ST-1347`); bộ lọc `vis test`/`vis bench`/`workspace/symbol` không phân biệt hoa/thường + nhiều từ AND (`ST-1323`, `ST-1332`, `ST-1337`, `ST-1342`); `vis fmt` gắn `MsgId` 5 ngữ + tài liệu JSON-RPC LSP canonical (`ST-1294`).
- **LSP** — `documentLink` module địa phương/URL (`ST-1307`, `ST-1314`), `semanticTokens/range` (`ST-1310`), `codeAction source.organizeImports` (`ST-1311`); `foldingRange` cụm chú thích, khối điều khiển nhiều dòng, nhánh `elif`/`else`/`match arm` (`ST-1324`, `ST-1336`, `ST-1343`); hover tên module std/địa phương/alias/namespace/thành viên/item nhập, `extern cmd`, tham số `--tên`/`...rest`, trường bản ghi trong literal, biến thể enum có trường (`ST-1326`, `ST-1333`, `ST-1334`, `ST-1341`, `ST-1344`, `ST-1345`, `ST-1349`, `ST-1352`, `ST-1355`, `ST-1358`); completion đường dẫn module, item sau `from ... use`, biến thể enum sau `TenEnum.`, trường bản ghi trong literal (`ST-1320`, `ST-1338`, `ST-1339`, `ST-1348`, `ST-1354`); `signatureHelp` cho hàm std/phương thức lõi/hàm nhập từ module/`panic`/`cmd`/`async fn`/`extern cmd`/hàm dựng biến thể enum (`ST-1313`, `ST-1325`, `ST-1335`, `ST-1340`, `ST-1346`, `ST-1349`, `ST-1352`, `ST-1357`); `definition` đường dẫn module, trường literal đúng chủ, biến thể enum đúng chủ (`ST-1328`, `ST-1356`, `ST-1359`); `workspace/symbol` trả ký hiệu lồng (`ST-1342`).
- **REPL** — `:doc` tra khai báo trong phiên, `:doc <receiver>.` liệt kê thành viên (gồm biến thể enum, `std.` 29 module), `:doc std.<module>[.<fn>]`, `:doc <extern cmd>` giữ `--tên`/`...rest`, Tab hoàn thành `:doc` (`ST-1312`, `ST-1315`, `ST-1327`, `ST-1330`, `ST-1331`, `ST-1350`, `ST-1351`, `ST-1353`, `ST-1360`).
- **Công cụ & kiểm chứng** — bump workspace/wasm/VS Code/web `0.12.0`; nhãn cache `0.12.0+v012-2026-12-19-0.12-pathlike-docs-lsp-repl`, khoá cache `e0303eda…`; cập nhật `COMPATIBILITY`/`SPEC`/`VISUP`/README/docs/web 5 ngữ + `docs/vi/nang-cap-0.11-len-0.12.md`; `ST-1295` phân giải biến cấp kịch bản theo HIR; `ST-1291`/`ST-1329`/`ST-968` ổn định test flake; `ST-1346` tách test LSP module giữ R1; cổng Pre-Freeze và bằng chứng phát hành tại `agent/JOURNAL/2026-12-19-v0.12.0-release.md` + `R202` (chưa chạy soak 24h/fuzz 8h; không tuyên bố hoàn tất đóng băng dài hạn).

## v0.11.0 — 2026-12-18

Phát hành 0.11.0 (dọn tài liệu, cấu trúc lại tài liệu đa ngôn ngữ theo hướng **ưu tiên tiếng Việt, giữ đủ 5 ngữ**, tối ưu kiến trúc web và loại bỏ thành phần trùng lặp): giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `Value` 32B; 0 `unsafe`, 0 dependency Cargo ngoài mới; **không có `vis migrate`** (xem `docs/vi/nang-cap-0.10-len-0.11.md`).

**Thay đổi chính so với v0.10.0**

- **Tài liệu ưu tiên tiếng Việt, giữ Nhật/Trung/Hàn/Anh (`ST-1281`)**: `README.md` gốc tiếp tục là tiếng Việt; tiếng Anh là `README.en.md`; `README.ja.md`/`README.zh.md`/`README.ko.md` giữ nguyên. `docs/README.md` là mục lục chuẩn tiếng Việt; toàn bộ hướng dẫn tiếng Việt gom vào `docs/vi/`; bộ lõi tiếng Anh tại `docs/en/`; tiếng Nhật/Trung/Hàn tiếp tục duy trì tại `docs/ja/`, `docs/zh/`, `docs/ko/`; tài liệu lịch sử (hướng dẫn nâng cấp cũ, runbook phát hành cũ, launch) chuyển vào `docs/archive/`; viết lại toàn bộ liên kết nội bộ.
- **Website mặc định tiếng Việt (`ST-1280`)**: `/` phục vụ tiếng Việt; `/en/`, `/ja/`, `/zh/`, `/ko/` giữ nguyên bản dịch 5 ngữ; giữ thứ tự đoán ngôn ngữ cookie > IP > trình duyệt với mặc định cuối `vi`; deploy check wasm bằng HTTP 200 + magic nhị phân `0061736d`.
- **Tài liệu web một nguồn (`ST-1284`/`ST-1285`)**: nội dung guide (`tour`, `getting-started`, `common-errors`) là Markdown tại `docs/<lang>/guide/*.md` dùng chung GitHub + web; server render động bằng `web/server/lib/{content,markdown,ssr}.vis` vào shell chung `web/server/static/templates/guide.html`, cache theo URL, fallback `vi` khi thiếu bản dịch. Đã xoá 15 tệp HTML nội dung tĩnh trùng lặp; giữ HTML cho trang chủ/playground/mini-game/reference. Thêm manifest `web/server/i18n/languages.json` (build sinh `dist/languages.json` + `dist/i18n.json` theo đúng danh sách), chỉ thị ví dụ GitHub-friendly `<!-- vis:example id="..." -->` / `<!-- vis:embed title="..." -->`, viết lại liên kết docs -> route web hoặc GitHub; deploy đồng bộ `docs/` (`DOCS_DIR=/app/docs`). `test/web-sync-check.py` kiểm 15 Markdown nguồn, manifest, thứ tự 23 bài, template, liên kết + route động và reference khớp 461 hàm.
- **Quy trình Agent 0 + Agent 2, handoff chat-only (`ST-1285`, `VD-944`/`VD-945`)**: Agent 1 (Gatekeeper) nghỉ; `antigravity-planner`/`agy` không còn là Agent 0 (chỉ tham vấn khi chủ dự án gọi rõ, ghi model `hydrogen-*`, không phải quyết định); thêm `agent/BOI-CANH-NHANH.md` + `agent/MAU-BAN-GIAO-A0.md`; tinh gọn `AGENTS.md`/`agent/README.md`/`ACTIVE`/`STATE`/`ROADMAP`; archive tài liệu cũ; `VD-945` chốt Q1–Q4, backlog `ST-1287` (mở rộng docs sau 1.0.0) và `ST-1288` (tách lịch sử/tooling sau 1.0.0).
- **Admin dashboard theo múi giờ trình duyệt (`ST-1286`, `VD-946`)**: `web/server/static/admin/timezone.js` đặt cookie `vis-tz` (phút lệch UTC) + `vis-tz-name` (IANA); `/admin` và `stats.csv` tổng hợp ngày/giờ địa phương từ cột `ts` UTC bằng SQLite `strftime`, hiển thị `UTC±HH:MM · tên múi giờ` và giờ lượt gần nhất theo múi giờ người xem; fallback `ADMIN_TZ_OFFSET` (giờ); nút `/admin?tz=server` và `/admin?tz=auto` cho chọn máy chủ / trình duyệt.
- **Ngôn ngữ SSR + nút GitHub theo ngôn ngữ (`ST-1289`, `VD-947`)**: manifest `i18n/languages.json` mở rộng `githubUrl`, `countries`, nhãn menu; build sinh `dist/languages-client.json` và nhúng `vis-languages` + `vis-i18n` vào HTML; SSR sinh nav/language switcher/hreflang/meta/nội dung + header `Content-Language`; bỏ `static/lang-detect.js` (chuyển hướng ngôn ngữ chỉ server-side theo cookie > IP > `Accept-Language`), `nav.js` chỉ nâng cấp switcher SSR thành `<select>`; nút GitHub trên `/`, `/en/`, `/ja/`, `/zh/`, `/ko/` trỏ repo gốc / `README.<lang>.md` tương ứng (cả trang tĩnh và guide động); `web-sync-check` kiểm link SSR/GitHub + không còn JS hardcode 5 ngôn ngữ.
- **Công cụ & kiểm chứng (`ST-1277`, `ST-1282`, `ST-1283`)**: bump workspace/wasm/VS Code/web `0.11.0`; nhãn cache `0.11.0+v011-2026-12-18-0.11-docs-en-cleanup`; cập nhật `COMPATIBILITY`/`SPEC`/`VISUP`/README/docs/web 5 ngữ + `docs/vi/nang-cap-0.10-len-0.11.md`; `doc-examples` 37 khối quét cả `docs/vi/`; `state-check`/`docs-check`/`web-sync`/`report-check` và cổng local PASS. **Hậu kiểm phát hành (`VD-948`, sau đóng gói):** browser QA local `agent-browser` PASS; **3-OS native full PASS** (`mps` macOS + `psvn` Windows + `ps` Linux, commit `bff11fa59`); clippy/targets/WASI `390/390` + suite `30/30` + conformance `404×2`; release staging `vis 0.11.0`; `bin/vis-soak` 10/10 vòng OK exit 0 (846s); fuzz parser 300s + lex 60s 0 vi phạm; sửa kỳ vọng test cũ `VS0502` trong `vis-host-wasm` (chỉ test, `bff11fa59`). **Chưa chạy soak 24h / fuzz 8h**, không tuyên bố hoàn tất đóng băng phát hành đầy đủ; push `main` + tag `v0.11.0` theo yêu cầu chủ dự án; đã tạo **GitHub Release `v0.11.0` Latest** (14 asset, ký Ed25519, `SHA256SUMS` 13/13, install E2E live PASS) và **deploy web `build-20261218133646`** (live 5 ngữ/SSR/wasm khớp local, `/healthz` 200).

## v0.10.0 — 2026-12-18

Phát hành 0.10.0 (bản vá ổn định/an toàn sau `v0.9.0`): đóng các sóng `0.10-0`..`0.10-8` (`R189`..`R197`, `VD-930..939`), vá audit runtime/http (`ST-1272`) và finding 3-OS Pre-Freeze (`ST-1273`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `Value` 32B; 0 `unsafe`, 0 dependency Cargo ngoài mới; **không có `vis migrate`** (xem `docs/nang-cap-0.9-len-0.10.md`).

**Thay đổi chính so với v0.9.0**

- **Tài liệu & chống trôi phiên bản (`0.10-0`/`0.10-1`, `R189`/`R190`)**: state-check C11/C12 kiểm phiên bản tài liệu phát hành + chặn tuyên bố cũ hiện hành; đồng bộ docs/web 5 ngữ, benchmark yên tĩnh; sửa 3 dòng `docs/SPEC.md` theo A0 (`VD-937`).
- **Runtime & biên (`0.10-2`, `R191`)**: `str.repeat("", n)` không treo, `csv.encode_records` sai kiểu trả `Err`, tag `[proc.spawn.bad-arg]`, `sqlite.transaction` lỗi/nested đúng, thay `i64→usize` 32-bit; method `list.join`/`str.upper`/`str.lower` áp cap `MAX_STR_BYTES`; `fs.read_lines` khớp stream; `AsyncNet::accept` timeout 0 chặn đúng.
- **Đa ngữ CLI/LSP/REPL (`0.10-3`/`0.10-5`, `R192`/`R194`)**: tiêu đề gợi ý sửa/quickfix, nhãn hover/codeLens, scaffolding `doc`/`bundle`/`check --fix` theo `--lang`/locale 5 ngữ (mặc định `vi` byte-identical); LSP rename/references/highlight bỏ member `.`, prepareRename token Ident; REPL chuỗi một dòng hở; `--lang=<mã>` đồng nhất; vish-edit/vis-fmt/loader.
- **An toàn gói/vis-up/phát hành (`0.10-6`, `R195`)**: registry thư mục kiểm chữ ký; `kiem_path` chặn `:` Windows; path dep kiểm entry; `pkg publish` fail-closed; `pkg keygen` symlink/secret; `visup` SHA256SUMS đúng binary, SemVer prerelease số, cache/channel atomic chống symlink; marker `VISUP_EMBEDDED_KEY_PRESENT_V1` + self-test âm/dương; VSIX closure lồng `node_modules`; `vis-gc-targets` validate từng số; script help/bench/deploy web; `doc_http_date` GMT/trailing; Windows atomic-write backup/restore.
- **HTTP/runtime hardening (`ST-1272`, audit `ses_d7a23f3edffeubtRhddCVxkuQ6`)**: header client/server chỉ trim SP/HTAB (không Unicode/NBSP); server request-line đúng một SP, chặn target CTL/`#`/absolute thiếu authority; client trailer kiểm CTL; `doc_http_date` đủ chuẩn IMF-fixdate (weekday/4-digit year/2-digit time/không field thừa).
- **3-OS/Windows/macOS (`ST-1273`, `R197`)**: CLI chạy luồng stack 64 MiB để Windows `check`/`fmt`/`run` nguồn lồng sâu báo `VS0201` thay vì tràn stack; `proc.spawn` phân loại timeout idle/tổng theo deadline sớm hơn (macOS); `vis-state-check` chuẩn hoá đường dẫn `as_posix()`; fixtures/tests Windows portable (`examples-smoke` bỏ emoji khỏi mẫu grep MSYS, `web-lessons-check.py` thêm `.exe`, TOML registry escape, gc marker, loopback write, LSP 16 MiB timeout).
- **UI/web/VS Code & tài liệu**: `vis release` assets 0.10.0, web static 5 ngữ, VS Code `0.10.0`, `docs/nang-cap-0.9-len-0.10.md`.

## v0.9.0 — 2026-12-18

Phát hành 0.9.0 (bản tiền-`1.0` đóng băng bề mặt công khai): hoàn tất `0.9-0`, `0.9-A`, `0.9-B`
và chốt Pre-Freeze `0.9-C` theo `VD-929`. Không đổi `API-STD = 461/29`, `API-CODES = 59`,
`VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `Value 32B`; 0 `unsafe`,
0 dependency Cargo ngoài mới; **không có `vis migrate`** (xem `docs/nang-cap-0.8-len-0.9.md`).

**Thay đổi chính so với v0.8.0**

- **Kiến trúc nội bộ (`ST-1233..ST-1241`, `R186`)**: gom `vis_core::host::fsio` (ghi atomic, `KhoaTep`),
  `vis_core::limits`, `vis_core::parse` (HTTP header/percent/số/URL/ngày HTTP), TOML loader/pkg dùng
  chung; tách mọi tệp `src/` >850 dòng (max 848 dòng); 0 đổi hành vi công khai.
- **Chẩn đoán đa ngữ (`ST-1242`, `R187`)**: `MsgId::Catalog(u16)` với **625 mẫu câu 5 ngôn ngữ**
  (`vi/en/ja/zh/ko`) cho Tier-1 types/syntax/loader/runtime; audit raw-string Tier-1 = 0; giữ
  câu tiếng Việt mặc định; `API-CODES = 59` giữ nguyên.
- **Runtime & bảo mật (`ST-1243`, `R187`)**: `proc.spawn_with` thống nhất tag
  `[proc.spawn.bad-arg/timeout/idle-timeout/output-limit]`; `giet_ca_nhom` gọi trực tiếp
  `/bin/kill` (không shell); `vis-pkg` sparse HTTPS mặc định xác minh Ed25519 fail-closed và test
  xoay khoá `active_key`→`next_key` cho `vis-pkg`/`vis-up`.
- **DX (`ST-1244`, `R187`)**: thêm `vis completion powershell` (Register-ArgumentCompleter); xác
  nhận REPL đa dòng/`:type`/`:doc`/`Ctrl-R`, `add/remove/update --dry-run`, LSP
  quickfix/rename/inlay đã có test parity.
- **Error model & docs (`ST-1245`, `R187`)**: kiểm toán đủ 461 hàm `API-STD` (181 `Result`,
  64 `Option`, 216 không kênh lỗi); 13 hàm `Result` chuyển lỗi kiểu phần tử/khoá/giá trị sang
  `Err(Error)` dữ liệu, `kiem_sig` hoãn kiểm phần tử cho hàm `Result` (mở đường `Err` cho
  `base64.encode*`/`sqlite.execute*`), `sqlite.transaction` callback sai `Result` trả `Err` sau
  rollback, vá treo `list.repeat([], n)`; `vis doc --std --lang` 5 ngữ từ một nguồn `FUNCS` (JSON
  trung lập); `test/web-sync-check.py` khoá 5 trang reference khớp API-STD 461/461; sửa drift tài liệu.
- **Cổng chốt Sóng 0.9-B (`R187`)**: `gate --fast` PASS, `vis-diff 100k lech=0` (seed
  `3523158054`), clippy workspace `-D warnings` Linux PASS + cross-target `vis-runtime` macOS/Windows
  PASS, `vis-targets` PASS (47+47 ô), WASI `390/390` + suite `30/30`.

## v0.8.0 — 2026-12-17

Phát hành 0.8.0 (4 host: linux-x64, macos-arm, macos-x64, windows-x64) kèm VSIX và kênh `visup` ký Ed25519 (`channel-stable.json.sig`).

**Thay đổi chính so với v0.7.0**

- **Cập nhật/phát hành an toàn**: kênh `visup` ký Ed25519 fail-closed; F3 `self update --from-file/--url` (yêu cầu `.sig` khi có khoá tường minh, hoặc `--sha256` neo tường minh khi chỉ có khoá nhúng); F4 `vis-release-assets --require-sign --sign`; F5 chặn hạ cấp mặc định (`--allow-downgrade`).
- **Ngôn ngữ/stdlib (so với 0.7.0)**: `API-STD = 461/29` (0.7.0 đóng băng 457). Thêm `bytes.get`, `list.get_or`, `base64.encode_bytes`/`decode_bytes`, `proc.spawn_with` (timeout/idle/stderr/process-group); bổ sung sau 0.7.0 gồm `time.monotonic_ns`, `assert_eq`/`assert_ne`/`assert_err`, `bench fn`/`vis bench`, streaming `fs.read_lines_stream`/`csv.stream`/`json.decode_lines_stream`, `fs.read_raw`/`write_raw`, `proc.run_out`/`run_with_out`; bỏ `path.is_abs` (dùng `path.is_absolute`).
- **Runtime/giao thức**: HTTP/1.1 server keep-alive + chunked request + pipelining có trần; `serve_once` ép đóng; `proc.spawn_with` kiểm soát process-group + timeout/idle/stderr.
- **Hệ gói/công cụ**: `vis.toml` đơn nhất + `vis.lock` v4 + store lock/atomic install; bỏ entry-point/field legacy (xem `docs/nang-cap-0.7-len-0.8.md`).
- **Cứng hoá**: siết HTTP/URL/header/cookie/TOML/fsio/LSP/CLI/parser (ST-993..1166, VD-926); mở rộng MsgId/i18n runtime/interp trap (ST-1259..1296).
- **Không có `vis migrate`**: nâng cấp thủ công theo `docs/nang-cap-0.7-len-0.8.md`.

> Bằng chứng chốt: gate nhanh PASS, vis-diff 100k `lech=0`, fuzz parser 2h + lex 2h PASS.

## Hậu `v0.7.0` (đã gộp vào chuẩn bị 0.8.0, 2026-12-16, `R185`/`VD-926..927`)

> `API-STD = 461/29` (+`proc.spawn_with`, ST-950b; 0.8-A/B/C đang thi công), `API-CODES = 59` (không đổi), `MsgId` 45 mẫu.
> **Sóng 0.8-A/B bắt đầu** (sau R185): TOML/escape CR, loopback sparse, helper fsio `doc_tep_thuong_co_tran`,
> dọn code chết/shim + trường `vis.toml` cũ (`source`/`edition`/`package.vis`); HTTP/1.1 server keep-alive +
> chunked request + pipelining có trần, HEAD/204/304, `serve_once` ép đóng (ADR-034); `proc.spawn_with`
> (hạn tổng/idle, `stderr` 3 chế độ, kill process group + reap, `[proc.spawn.bad-arg]`); store lock toàn cục
> `File::try_lock` quanh install/GC/publish + atomic check.
> Sóng cứng hoá hậu phát hành ST-993..1166 (172 ID / 185 commit ST), `VD-926`; `VD-927` chốt kế hoạch `v0.8.0`.

- **HTTP/URL/header/cookie** (`VD-926`, ST-993..1166): client sync/async không chờ thân HEAD,
  framing/redirect/1xx/Transfer-Encoding chặt hơn; header trùng `Authorization`/`Cookie` bị lọc
  ở cả H1/H2; helper `co_ctl_header` từ chối CTL trong giá trị header client/server/visup (giữ
  HTAB); `parse_url` bỏ fragment/CTL và chỉ nhận hex trong JSON `\u`; cookie `Max-Age`/`Expires`
  kiểm chữ số và ngày hợp lệ.
- **TOML/parser/số** (`VD-926`): từ chối `+` trong `0x/0o/0b` và `\u/\U`, từ chối control thô/CR
  đơn trong chuỗi core+loader, settings tách `=` ngoài chuỗi cho khoá `[overrides]`, PAX/semver/
  lock chỉ chữ số, `parse_url` chặt authority/query; escape/số lỗi rõ dòng.
- **Đọc/ghi an toàn** (`VD-926`): `O_NONBLOCK` + kiểm tệp thường cho watch/bench/LSP/vis-up/
  bundle/repl/init/lock/history; `History::add` chặn FIFO và trần 16 MiB trước khi append; tar.gz
  từ chối FIFO, PAX chỉ chữ số; fail-closed khi `vis.lock` không phải tệp thường; ghi atomic
  `create_new`.
- **LSP/CLI/công cụ** (`VD-926`): URI `file:` không phân biệt hoa/thường, dạng một slash,
  percent-decode chỉ 2 chữ số hex, `byte_tu_vi_tri` kẹp giữa cặp surrogate; completion có ngân
  sách quét thư mục; render thay C0/C1/ESC/bidi; help/usage và kiểm đối số `vis cache`/`explain`.
- **Kế hoạch `v0.8.0`** (`VD-927`): bản sạch nợ và chín công thái học trước `1.0` — 5 sóng
  0.8-A sạch nợ nền tảng, 0.8-B runtime/giao thức (HTTP/1.1 server, `proc.spawn`, cache v3 +
  store lock), 0.8-C DX, 0.8-D ngôn ngữ/stdlib, 0.8-E phát hành; phá vỡ tương thích `0.7` được
  phép, không giữ shim legacy.
- **Tiến độ 0.8-E (ST-1213..1229)**: `visup` manifest mặc định fail-closed Ed25519
  (`--allow-unsigned` tường minh, proxy qua `VISUP_ALLOW_UNSIGNED`, trần `.sig` 64 KiB,
  `--from-file` cần neo); chẩn đoán đa ngữ phủ `repl`/`bundle`/`doc`/`fmt --lang` cùng
  `VIS_LANG`/`[diagnostics] lang`; `MsgId` 27→34 mẫu với registry `ALL_MSG_IDS` + test quét
  emitter, thêm `SendClosed`/`DeadlockKind`/`BudgetExceeded`/`SafetyFuel`/`DeadlineExceeded`/
  `CrossWorkerWrite`/`NotSendable` (Tier-1: enum `SendKind`, giữ nguyên câu tiếng Việt);
  xoá API trùng `path.is_abs` (API-STD 461/29, bump `PHIEN_BAN`).
- **Tiến độ 0.8-A/B/C (sau R185)**: cache v3 đóng dấu `source_hash` bằng khoá closure + từ chối
  thư mục cache quyền lỏng (ST-1180); `add/remove/update` từ chối tường minh `--verify-store`,
  `sync` từ chối `--dry-run --verify-store`, deep-verify nhánh giải mới (ST-1181); help usage
  `pkg/run/doc/test/bundle` đủ cờ + test động 5 ngữ `explain` (ST-1182); `vis completion
  <bash|zsh|fish>` sinh script hoàn thành tĩnh không thêm dep (ST-1183); tài liệu nâng cấp
  `0.7`→`0.8` sống tại `docs/nang-cap-0.7-len-0.8.md`.

- **Cứng hoá ký/cập nhật (F3/F4/F5, ST-1291..1295)**: `vis-release-assets` từ chối lắp khi visup thật có khoá nhúng nhưng thiếu `--sign`; `visup self update --from-file/--url` chấp nhận `--sha256` tường minh làm neo khi chỉ có khoá nhúng (cảnh báo, không làm yếu manifest channel); chặn hạ cấp `update/self update` theo phiên bản trừ khi có `--allow-downgrade`.
- **0.8-E diag/i18n (ST-1259..1296)**: gắn thêm `MsgId` cho nhiều trap runtime/interp (`ArgTypeMismatch`/`Arity`/`OverflowI64`/`NoMethod`/`NoField`/`IndexOutOfRange`/`CompareMismatch`/`TooManyElements`/`NameNotExist`) tại các điểm nóng còn sót, giữ nguyên câu Vi.

## Hậu `v0.7.0` — đã gộp vào 0.8.0 (2026-12-16, `R184`/`VD-913..925`)

> `API-STD = 461/29` (+4 hàm ST-975), `API-CODES = 59` (không đổi), `MsgId` 26 mẫu.
> Sóng cứng hoá hậu phát hành ST-883..984 (70 commit ST), `VD-913..925`.

- **Siết bảo mật có thể cần sửa chương trình cũ** (`VD-917`, ST-935/ST-939):
  `cap[Net]` khai host cụ thể không còn tự mở loopback; `json.encode` lồng quá 512 cấp
  (strict: lỗi dữ liệu; không-nghiêm: `null`); đầu ra `regex` vượt `max(16 MiB, 8×đầu vào)`
  ⇒ lỗi dữ liệu; dưới `--strict-caps`, `fs.temp_dir`/`fs.temp_file` cần `cap[Dir]` ghi phủ thư mục tạm.
- **API mới** (`VD-922`, ST-975): `bytes.get`, `list.get_or`, `base64.encode_bytes`/`decode_bytes`
  (API-STD 457→461); `Option.unwrap`/`Result.unwrap`/`Result.unwrap_err`;
  `url.parse` port ngoài `0..=65535` ⇒ `Err`.
- **HTTP** (`VD-920`, ST-953 + ST-984): client không treo với đáp 1xx/204/304; server đếm header theo
  dòng, khung HEAD/204/304 không-thân với `Content-Length` đúng (`0` cho mã không-thân), `DocChunked`
  thuần byte kèm `than()`; chunked hợp lệ vẫn `501` ở runtime tới ST-972.
- **`proc.run`** (`VD-921`, ST-950 Phần A): đọc stdout/stderr song song; vượt trần 8 MiB mỗi chiều
  ⇒ `Err` về trần thay vì timeout oan.
- **Chẩn đoán đa ngữ** (`VD-919`, ST-955/956/963): `MsgId` 17→26 mẫu, 36 điểm runtime;
  LSP dịch diagnostic theo locale phiên; `vis test`/`vis bench --lang` chuyển tiếp xuống subprocess.
- **Nội suy chuỗi** (`VD-923`, ST-945): quote-aware cho cả ba scanner, offset-map dịch span,
  `ha_manh` bỏ đệm O(n·offset), hợp bản đồ ngăn xếp cho nội suy lồng cấp ≥2.
- **GC** (`VD-924`, ST-966): Pha 1A cache cây-con theo ptr, trần summary 128 + fallback chuỗi sâu;
  Pha 1B cắt lặp duyệt cạnh theo gốc (`da_bung_theo_goc`), ngưỡng 1024 giữ nguyên.
- **Gói** (`VD-918`, ST-949 + ST-984): vendor staging `create_dir` độc quyền, publish tmp-rename
  dọn tmp mồ côi dưới khoá, `sua_toml::ghi_atomic` `create_new`+`sync_all`, parse pid bằng
  `rsplit_once(".tmp-")`, sửa nhánh non-Linux giữ tmp mới (<24h).

## v0.7.0 — 2026-12-15

> Mốc **Module v2.1 + `pub(pkg)` khoá cổng `entry` + Hệ sinh thái v2 0-legacy**:
> `API-STD = 457/29` (+37 hàm), `API-CODES = 59`, `VBC1 = 2`, `Value = 32 B`, `LOCK_PHIEN_BAN = 4`,
> `VIS_PLUGIN_ABI_V2 = 2`, 0 `unsafe`, 0 dependency Cargo mới.
>
> **THAY ĐỔI PHÁ VỠ TƯƠNG THÍCH (0-legacy) — đọc trước khi nâng từ `v0.6.0`**:
> - **Bỏ `pub(test)`** (⇒ `VS0201`), thay bằng ba mức `private` / `pub(pkg)` / `pub`; `pub(pkg)` chỉ
>   thấy trong cùng gói, ẩn tuyệt đối xuyên gói/facade (`VS0301`).
> - **Khoá cổng `entry`** (Phương án A): `use pkg/<alias>/<đường-dẫn>` chỉ đi qua các binding
>   `pub use ... as ...` mức công khai khai từ `entry` (chống chu trình 16 bậc ⇒ `VS0702`); không còn
>   dò tệp nội bộ trên đĩa; trượt cổng ⇒ `VS0301`.
> - **Module v2.1 dùng `/` thống nhất**: `use std/fs`, `use ./lib/db`, `use ../lib/auth`, `use pkg/x`;
>   cú pháp `.` cũ (`use std.fs`) ⇒ `VS0201`; `use ../` của thành viên workspace ra ngoài thư mục
>   thành viên ⇒ `VS0701`.
> - **Hệ sinh thái gói v2**: một `vis.toml` duy nhất (bỏ `manifest.json`), `vis.lock` v4 TOML không
>   `files[]` (từ chối v1/v2/v3/JSON, bỏ `migrate`), Global Store bất biến thuần `$VIS_HOME` (`~/.vis`;
>   bỏ `VISUP_HOME`/`~/.visup`/`vis-toolchain.toml`/`.vis-version`), kênh `visup-channel2` (gồm `vis`
>   + `visup`; từ chối `visup-channel1`), gỡ cờ legacy `--vm`.
> - **Cache bytecode**: nhãn `PHIEN_BAN = 0.7.0+v070-2026-12-15-pubpkg-modulev2-ecosystemv2` — cache
>   `0.6.0` tự vô hiệu.

- **Module v2.1 & ngôn ngữ** (`ST-868..872b`, `ADR-024`, `VD-895`/`VD-896`): đường dẫn `/` thống nhất
  (`std/`, `pkg/`, `./`, `../`), `use` nhóm `,`/`:`/`INDENT`, `from ... use`, `as`, `pub use`/`pub from`
  facade chỉ re-export mục `pub`, sub-namespace đa tầng; `dyn Trait` upcast từ `T`/kiểu cụ thể qua
  generic và container; derives `Eq/Show/Json` theo instantiation concrete; `Option`/`Result` 20 phương
  thức lõi; warning `VS0417` (`must_use`) và `VS0418` (`if let` bất khả bác); `API-CODES 57 → 59`.
- **Tầm nhìn & khoá cổng `entry`** (`ST-880d`, `ADR-033`, `VD-909`): `Visibility::{Private,Package,Public}`
  dùng chung; `pub(pkg)` cho mọi loại item (fn/cmd/type/enum/trait/const/alias/newtype/use/from) và
  `test fn`/`bench fn` cùng tệp; `pub(pkg) use`/`pub(pkg) from` facade nội bộ gói; `pub from` chỉ
  re-export mục `pub`; `[dev-dependencies]` mở trong `vis test`/`vis bench`/tệp test-bench (`VS0301` ở
  sản phẩm); trait `pub(pkg)` ẩn trong bound generic; `vis fmt` chuẩn hoá `pub(pkg)` + `--normalize-use`
  giữ ba mức; `vis doc --public-only` ẩn `pub(pkg)`/`pub (pkg)`/`pub(pkg) use/from`; LSP lọc theo owner
  gói, giải `pkg/<alias>/…` qua cổng `entry`, semantic token `pkg`; grammar VS Code + `vis-vscode-check`.
- **Thư viện chuẩn sản xuất** (`ST-873..878`, `ADR-027..032`, `VD-897..904`, **API-STD 420/27 → 457/29**):
  `fs.read_raw`/`write_raw` trên `Value::Bytes`, `fs.read_lines_stream`, `csv.stream`,
  `json.decode_lines_stream` (streaming O(1) RAM); `proc.run_out`/`run_with_out` + `ProcOut`, `proc.spawn`
  streaming; `std/bit` (7 phép bit) + 12 hàm `bytes.read/write_u16/32/64_le/be`; `sqlite.transaction`
  tự COMMIT/ROLLBACK, `sqlite.as_bool`, `sqlite.row_map`; `std/term` (4 hàm màu/bảng/độ rộng);
  `fs.temp_dir`/`temp_file`; CSPRNG Windows `ring::rand::SystemRandom` (`windows-csprng` bật mặc định);
  `assert_eq`/`assert_ne`/`assert_err` diff cấu trúc; `bench fn` + `vis bench`; `time.monotonic_ns`.
- **Hệ sinh thái gói v2 0-legacy** (`ST-880`, `ST-880b`, `ST-880c`, `ADR-026`, `VD-902`/`903`):
  `vis.toml` duy nhất (`[package]`, `include`/`exclude`, `[toolchain]`, `[dependencies]`
  `path`/`registry`/`url`/`package`/`workspace`, `[dev-dependencies]`, `[caps]`, `[trust]`,
  `[diagnostics]` 5 ngữ, `[workspace]`); `$VIS_HOME` Atomic Store (`tmp/ -> rename` + `.vis-tree.sha256`
  + read-only); `vis.lock` v4 TOML gọn; resolver **MVS Multi-Major** (`web@1.x` + `web@2.x` song song);
  Strict Loader (phantom dep ⇒ `VS0706`, khoá chân lý `VS0707`, chữ ký `VS0708`); 4 nguồn `path`/`url`/
  `github:owner/repo@tag`/Sparse Index `vispkg-sparse2` HTTPS/cục bộ + `.tar.gz` (ETag 304, cache);
  `vis add`/`remove`/`sync` (alias `install`)/`update` cấp 1 + chuyển tiếp `vis pkg *`; auto-sync minh
  bạch trên `run`/`test`/`check`/`bench` (fail-closed `--offline`/`--frozen`/`--locked`); `pack`/`publish`/
  `vendor`/`outdated`/`verify`/`keygen`/`gc`; `vis bundle` v2 (gom `vis.toml`/`vis.lock`/`vendor/`,
  `vis run app.visb` ngoại tuyến không cần `$VIS_HOME`); `vis init`/`vis new` + lệnh không tham số
  (kèm `-p <member>`).
- **`visup` v2 & đóng gói** (`ST-880c`, `ADR-026`): thuần `$VIS_HOME`, phân giải 5 bậc kể cả
  `vis.toml [toolchain].vis` parent-walk 8 bậc; `install <ver|channel>`, `update` idempotent, `check`,
  `doctor [--json]`, `self update`, `auto_install`/`default_registry`; kênh **`visup-channel2`** (`vis`
  + `visup`) trong `net.rs`/`bin/vis-release --with-visup`/`bin/vis-release-assets --self-test`;
  `install.sh`/`install.ps1` chọn profile theo `$SHELL`, thay `.old` trên Windows; VS Code
  `configuredPath → $VIS_HOME/bin → ~/.vis/bin → PATH`.
- **Công cụ & web**: `vis fmt --normalize-use`, REPL test, `use std:` dogfood toàn `web/server`; `web/server/vis.toml`
  + 12 `test fn`; tài liệu 5 ngữ cập nhật `vis.toml`/`$VIS_HOME`/`visup doctor`; biên bản ghi chép
  Pre-Freeze/Release tại `agent/reports/R182+` và `agent/JOURNAL/`.
- **Cache**: nhãn `0.7.0+v070-2026-12-15-pubpkg-modulev2-ecosystemv2` (cache `0.6.0` tự vô hiệu).

## v0.6.0 — 2026-12-14

> Mốc **Async v2 + hiệu năng Pha 7**: `API-STD = 420/27` (`http.resp_bytes`), `API-CODES = 57`,
> `VBC1 = 2`, `Value = 32 B`, 0 `unsafe`, 0 dependency mới.

- **HTTP server sản xuất** (`ST-842`, `ADR-020`): thêm `http.resp_bytes(status, headers, body: bytes)`
  (`API-STD 419 → 420`, vẫn 27 module); máy chủ event loop hợp tác một luồng phục vụ nhiều kết
  nối (`MAX_CONN = 64`, hạn 5 s header/5 s thân/30 s ghi), handler tuần tự; `web/server/main.vis`
  phục vụ ảnh/font/wasm bằng `resp_bytes`, bỏ base64.
- **HTTP async đủ method + timer hợp tác** (`ST-843`/`ST-843b`, `ADR-021`): `get_resp`, `request`,
  `post`, `post_json`, `put`, `patch`, `delete` qua `AsyncHttpEnv` đủ method/headers/body, không
  redirect, trả map mọi mã; `time.sleep_ms` trong frame không còn `Err` (timer hợp tác); HTTP/2
  async nhận thân (DATA + content-length).
- **Structured concurrency** (`ST-844`/`ST-844b2`/`ST-844c2`/`ST-844c3`, `ADR-022`):
  `Task.cancel()`, `Task.await_timeout`, `task_all`, `task_race`, named args cho `async fn`;
  `scope:` có cấu trúc (join theo thứ tự, huỷ anh em khi thoát bất thường, đúng `--workers > 1`);
  `spawn` closure đầy đủ (capture chỉ đọc `VS0413`, lambda inline, `--tên`, `VS0508` khi workers
  > 1), `spawn d.m()` trên `dyn Trait`.
- **`async trait`** (`ST-845`, `ADR-023`): `async fn` trong trait + `impl` async, lệch async/sync
  `VS0412`, default async, supertrait, dyn await; cache bytecode nhãn mới.
- **Pha 7 hiệu năng VM/Runtime** (`ST-857..861`): `str.split` presize ASCII; JSON encode số nguyên
  không qua `fmt` + `Name` một lần/cây; `VisMap`/`VisSet` presize/index một probe (`map.from_entries`
  −37%); stream fast loop + hợp nhất filter/map/take (`stream_pipeline` −17,2%, thắng Python 0,98×);
  `sort_records`/records/`Name` bản ghi; scope cache; tách `fast_exec.rs` 1123→885 dòng, allowlist
  R1-mềm về **0 mục**. 12 bài benchmark thắng Python runtime **7/12** (chi tiết `R171`/`R172`).
- **Web & tài liệu**: tour 23 bài, 6 bài playground thuần bộ nhớ, admin thêm thẻ Δ%/bảng 14
  ngày/mã trạng thái/top trang; bộ kiểm link bỏ qua route máy chủ; web 5 ngữ và README trỏ
  `v0.6.0`.
- **Cache**: nhãn `0.6.0+v060-2026-12-14-asyncv2-perf-pha7-st861` (cache 0.5.1 tự vô hiệu).

## v0.5.1 — 2026-12-14

> Bản vá web/máy chủ: **không đổi ngôn ngữ, `VBC1 = 2`, `API-STD = 419/27`, `API-CODES = 57`**.
> Toàn bộ thay đổi lớn là nội dung web, i18n, máy chủ admin và cấu trúc tệp.

- **Markdown runtime cho guide** (`VD-871`/`VD-872`): `web/server/lib/markdown.vis` +
  `content.vis`; 15 trang tour/getting-started/common-errors 5 ngữ đọc markdown runtime,
  fallback HTML; code chạy được giữ trong `content/examples/` và nhúng bằng directive.
- **Gom nguồn tĩnh vào `web/server/static/`** (`VD-873`): HTML/CSS/JS, brand, vendor,
  guide, 4 thư mục ngữ, content + examples; `web/` còn `server/` + `dist/`.
- **Slug tiếng Anh cho cả 5 ngữ + URL sạch**: `getting-started`, `common-errors`,
  `reference`; bỏ `.html`/`/index.html` khỏi link/canonical/hreflang/sitemap, server
  trả `301` cho URL cũ; `/en` -> `/en/`.
- **Admin**: favicon; sửa form percent-decode (mật khẩu có `!`); chặn `next` open-redirect;
  CSV bọc RFC 4180 + chống formula injection; rate-limit 6 lần/600 giây.
- **i18n JSON 5 ngữ** (108 khóa/ngữ), SSR nhúng bảng đúng trang; footer tra cứu đã bỏ ở
  các guide, mini-game giữ link về playground.
- **Ví dụ**: chuyển `vi-du/` -> `web/server/static/content/examples/` (77 tệp), giữ
  `examples-smoke` 256 ca và `csv-join-smoke` 22 ca; sửa `csv-join.vis` trả đúng mã thoát.
- **Cache**: nhãn `0.5.1+v051-2026-12-14-web-admin-cleanurls` (cache 0.5.0 tự vô hiệu).

## v0.5.0 — 2026-12-13

> Các quyết định `VD-850..862` đã được Agent 0 ghi chính thức vào `agent/DECISIONS.md` (đồng bộ `docs/SPEC.md` và `docs/SPEC-lex.md`).

- **`list[float]` rỗng `.sum()`** (`ST-811`): trả `0.0` qua remap nội bộ `$sum_float`;
  ghi ngược `push` chỉ ở câu lệnh độc lập (K3); `VBC1` giữ `VERSION = 2`.
- **`const` nâng `Option` một lớp** (`ST-812`): `const X: T? = value` chạy tyck/interp/
  frame/codegen như `let`.
- **`vis-diff` mở rộng** (`ST-813`): sinh ca nhóm generic, dyn dispatch, `Option`/`Result`;
  đóng #225/#237/#250 và #234 "không làm có lý do" (`252 = 0/246/0/5/1`).
- **Phương thức lõi `Option`/`Result`** (`ST-814`/`ST-815`): 20 hàm
  (`is_some/is_none/unwrap_or/unwrap_or_else/map/and_then/filter/ok_or/expect` cho
  `Option`; `is_ok/is_err/ok/err/unwrap_or*/map/map_err/and_then/context/expect` cho
  `Result`), tyck contextual + LSP completion; runtime trap `VS0501` cho `expect`.
  `unwrap_or_else` buộc closure trả cùng `T` (`dcf55035`), chấp nhận promotion
  `U → U?` và nới cụ thể → `dyn Trait` (`0f0a6527`); các HOF phổ biến (`map`/`and_then`/`map_err`/`filter`/`any`/`all`/`find`)
  kiểm **tham số** closure/hàm với phần tử (`be1f29ed`) — đóng lỗ hổng `and_then`/`map_err`
  và non-fn; còn carve generic/`Unknown` (không kiểm lại lúc instantiation).
- **`bytes` sugar R5c** (`ST-816`): `b.hex()/to_str()/slice()` chạy hai engine.
- **Pipe `|>` đa đối số + `_`** (`ST-817`, `VD-850`): `x |> f(a,b)`, `x |> f(a,_,b)`;
  pipe trần vào hàm **0 đối số** là lỗi tĩnh `VS0401` (`807b1347`), không trap runtime.
- **`with` lồng đường dẫn** (`ST-818`, `VD-851`): `a with b.c.d: 1`.
- **Format spec mở rộng** (`ST-819`, `VD-852`): căn/fill, `0`, `,`, `x/X/b/o`; spec rỗng/sai
  bị chối + allowlist (`26468478`).
- **Nối dòng `.method()`** (`ST-820`, `VD-853`): `xs\n    .filter(...)`.
- **`in`/`not in`** (`ST-821`, `VD-854`): list/set/map/str/range, `VS0412/0414/0416`.
- **Cắt lát `xs[a..b]`** (`ST-822`, `VD-855`): `..b`/`a..`/`a..=b`, list/str/bytes; `[..=b]`
  với `b < -len` trả rỗng (`34c88d8a`), sexp `_` (`129933e1`).
- **`Config()` toàn mặc định + unit variant theo kiểu đích** (`ST-823`, `VD-856`).
- **REPL v2** (`ST-824`, `VD-857`): nhập đa dòng, tự in `=> v : T`, `print` không lặp,
  `:env`/`:load`.
- **Chẩn đoán đa ngữ `MsgId`** (`ST-825`, `VD-858`, Pha C5): 7 mã phổ biến + 5 mẫu mở rộng
  (`BranchMismatch`/`CompareMismatch`/`TraitBoundMissing`/`MatchUndetermined`/
  `MatchGenericUndetermined`) phủ thêm 20 điểm phát; `ctx_en` 15 ngữ cảnh; ja không
  trộn cụm tiếng Anh; `--lang` trên `check` (TAP + JSON) và `run`; mặc định `vi`
  byte-identical; fallback im lặng tiếng Việt cho biến thể còn lại.
- **LSP inlay + goto xuyên gói + VSIX** (`ST-826`, `VD-859`): inlay kiểu tham số lambda chưa chú
  thích (tyck điền từ expect); goto khai báo module đã nạp (`use ./lib`) **không cần `rootUri`**;
  hover xuyên gói; VSCode extension đủ dependency closure, 40 từ khoá và CodeLens `vis.test.run`
  (quick-fix `VS0402` dời sang bản CST ở `v0.5.1`).

### Chi tiết bổ sung trong v0.5.0

- **Ngôn ngữ chẩn đoán cấu hình được** (`ST-785`/`ST-792`/`ST-796`, `VD-819`/`VD-826`/`VD-830`):
  `VIS_LANG=vi|en|ja` chọn `cause`/`fix` của `vis check --json --with-help`; `[diagnostics] lang`
  trong `vis.toml` là mặc định cấp dự án cho cả `check --with-help` và `vis explain`; thứ tự
  **`--lang` > `VIS_LANG` > `vis.toml` > `vi`**. Từ `ST-825`, `message` của 7 mã phổ biến có
  bản `en`/`ja`; mặc định `vi` vẫn byte-identical (lộ trình `docs/chan-doan-da-ngu.md`).

- **Nội suy chuỗi chắc hơn** (`ST-786`/`ST-795`/`ST-797`, `VD-820`/`VD-829`/`VD-831`): `}` bên
  trong literal lồng và `{if …}` không còn cắt nội suy/`{x:.2}`; nhận dạng escape `\"…\"` lẫn
  escape lồng (`\"a\\\"b\"`, `\n`, `\\`) — bộ quét đếm cụm backslash để quyết định nháy đóng/mở,
  lowerer chỉ giải escape **mức ngoài**; chạy giống nhau ở interp và VM.

- **Chẩn đoán cú pháp/kiểu dễ hiểu hơn** (`ST-788`/`ST-789`/`ST-794`/`ST-798`/`ST-799`/`ST-800`):
  `..rest` và `spawn 1` báo đúng chỗ; `50%` gợi ý `50pct`; `from … import …` gợi ý
  `use std.<module>`; `$x`/`$env.NAME` nêu đường thay thế; `cap … (read)` nói rõ `read` là mặc
  định; HOF lệnh (`sort_by`/`where`/…) thiếu đối số ở chế độ biểu thức bị `VS0401` tại `check`
  thay vì xanh rồi trap `VS0501`.

- **`float.nan` / `float.inf`** (`ST-790`, `VD-824`): hai hằng đặc biệt chạy cả hai engine (không
  phải literal); literal tràn (`1e999`) là `VS0104` tĩnh. Thêm `list.min_max` (rỗng ⇒ `None`)
  và `map.values_sorted` (`ST-793`, API-STD 419), kèm parity test.

- **`vis bundle` + chạy `.visb`** (`ST-711`, `VD-762`): `vis bundle <tệp.vis> [-o ra.visb] [--force]` đóng gói cả đồ thị module (kèm `vis.lock` + `.vis/pkg/…` khi dùng gói) thành **một** tệp container `VISB` v1 kind = 1 (nguồn) có `sha256` toàn khối; `vis run <gói>.visb` (và `vis <gói>.visb`) kiểm toàn vẹn, giải nén vào thư mục tạm `0700` có sentinel `.git`, rồi chạy lại chính binary `vis` với **nguyên** cờ/argv/cwd/stdio; chẩn đoán hiện `<gói>!<rel>` thay vì đường tạm. Từ chối gói hỏng (magic/version/kind/sha), đường dẫn tuyệt đối/`..`/trùng tên/tên thiết bị Windows, và trần 8192 tệp/32 MiB mỗi tệp/128 MiB tổng. Thêm `vis bundle --verify` (kiểm toàn vẹn cho CI) và `--list` (liệt kê tệp trong gói). Không thêm dependency/`unsafe`, không đổi API-STD/VBC1.

- **`vis repl :doc`** (`ST-710`, `VD-761`): tra chữ ký `std.*`/builtin/method ngay trong phiên (vd `:doc str.split`, `:doc map.entries`); dùng chung bộ in kiểu `vis_hir::stdlib::ten_ty` với test đóng băng `API-STD.txt`.

- **`map.entries` / `map.from_entries`** (`ST-705`/`ST-706`, `VD-756`/`VD-757`): `m.entries()` trả `list[tuple[K, V]]` theo **thứ tự chèn** (method-only); `map.from_entries(pairs)` là **nghịch đảo**, khoá trùng **last-wins** giữ vị trí chèn đầu, dựng O(n) qua `VisMap::from_pairs`. Tyck buộc được biến kiểu trong `tuple` ở **vị trí tham số** (trước chỉ xử lý ở vị trí trả). Sổ phương thức `60 → 61` (docs **82** gồm `show()` + Option/Result), API-STD `400 → 401`, vẫn 27 module; test parity + chặn sai kiểu/sai độ dài.

- **`vis watch`** (`ST-704`, `VD-755`): `vis watch [--poll <ms>] [--once] <check|run|test> <tệp|thư mục> [-- args…]` — polling metadata + debounce, chạy lại **cùng binary `vis`**, thông báo watcher ra stderr; `--once` trả mã thoát lệnh con cho CI; `test` nhận thư mục còn `check`/`run` cần tệp (thư mục ⇒ exit 2 nêu rõ). Không thêm dependency/`unsafe`, không đổi API/VBC1.

- **`std.hash.crc32`** (`ST-702`, `VD-753`): checksum **CRC-32/ISO-HDLC (IEEE)**, cùng giá trị Python `zlib.crc32`/Go `crc32.ChecksumIEEE`; nhận `bytes`, trả `int` `0..=4294967295`, không mật mã. API-STD `399 → 400`, module `26 → 27`; có vector chuẩn + parity interp=VM.

- **`list.flat_map` / `list.filter_map` / `stream.filter_map`** (`ST-697`/`ST-700`, `VD-749`/`VD-752`): ba method tổ hợp còn thiếu. `flat_map(f)` nối phẳng kết quả `list` một mức; `filter_map(f)` bỏ `None` và giữ payload `Some`; bản `stream` giữ độ lười (`take(n)` không chạm phần tử sau). Tyck chối lambda sai tham số/kiểu trả tại `check`, không đợi trap. Sổ phương thức `57 → 60`, không đổi API-STD (vẫn 399 hàm/26 module).

- **`math.atan` / `math.cbrt` / `math.tanh` / `json.encode_lines` / `str.is_alphabetic`** (`ST-528a`, `VD-622`): hoàn thiện bộ lượng giác/căn/hyperbolic (`cbrt(-8) = -2`, `tanh(±inf) = ±1`); ghi NDJSON đối xứng `decode_lines` (compact từng dòng, nối `\n`, không newline cuối, lỗi một phần tử ⇒ `Err` toàn bộ); `is_alphabetic` theo Unicode (`"Nguyễn" ⇒ true`, `"" ⇒ false`, khác `is_ascii_alphabetic`). API-STD `326 → 331`, vẫn 26 module.

- **`math.signum` / `math.is_finite` / `bytes.from_hex`** (`ST-525a`, `VD-619`): `signum` trả dấu `-1.0/0.0/1.0`, **giữ `±0.0`** (khác `f64::signum`), `NaN ⇒ NaN`, `±inf ⇒ ±1`; `is_finite` bù `is_inf`/`is_nan`; `from_hex` là nghịch đảo `bytes.hex` (hoa/thường, rỗng ⇒ `bytes` rỗng, lẻ/ký tự lạ ⇒ `Err` nêu **vị trí byte 0-based**, dùng chung parser với `crypto.hex_decode`). API-STD `323 → 326`, vẫn 26 module.

- **`bytes.from_list`** (`ST-521c`, `VD-614`): nghịch đảo của `bytes.list`, cầu `fs.read_bytes` (trả `list[int]`) → `bytes`; từng phần tử phải trong `0..=255`, sai ⇒ `Err` (không trap, không cắt dở), danh sách rỗng ⇒ bytes rỗng. API-STD `322 → 323`.

- **`regex.escape` / `json.decode_lines`** (`ST-519a`, `VD-612`): escape 19 ký tự meta của `regex-lite` để dùng literal; đọc NDJSON strict từng dòng, bỏ dòng trắng, lỗi nêu **dòng vật lý 1-based**, all-or-nothing, BOM bị từ chối. API-STD `320 → 322`.

- **`std.str.slice` / `std.list.slice`** (`ST-518a`, `VD-611`): cắt chuỗi theo **scalar Unicode** và cắt danh sách theo phần tử; nửa mở `[start, end)`, chỉ số âm tính từ cuối, clamp `0..=len`, `start >= end` ⇒ rỗng/`""`, **không trap**. Đồng bộ chính sách với `bytes.slice`; API-STD `318 → 320`, vẫn 26 module.

- **Đóng băng nội bộ trước phát hành** (`ST-827`/`ST-828`): tắt quick-fix `VS0402`
  (xem giới hạn dưới), sửa `bin/vis-release` điền ngày UTC thật thay `1970-01-01`, áp đúng
  patch 5 dòng WASI oracle + `ORACLE_SHA` mới (`bin/vis-targets --wasm` 390/390, rc=0);
  parity `vis-parity-sem --with-conformance` 1088/0 tại mốc mã đóng băng `H_code`.

- **Giới hạn đã biết của `v0.5.0`** (ghi minh bạch tại đóng băng, không chặn phát hành):
  chẩn đoán đa ngữ `MsgId` mới phủ 7 mã + 5 mẫu — biến thể chưa có mẫu fallback **im lặng**
  bằng câu tiếng Việt gốc, không marker `[chưa dịch: vi]` (`VD-858`); mã Warning
  `must_use`/`if let` irrefutable hoãn `v0.6.0`, `API-CODES` giữ `57` (`VD-860`);
  CSPRNG trên Windows giữ known-limitation `VS0604` (test `crypto_random` bị skip trên
  `psvn`, dời host CSPRNG sang `v0.6.0`); REPL đột biến phát sinh trong thân hàm/vòng lặp
  chưa bền qua lượt (state bền dời `ST-830` theo KE-HOACH, `VD-857`); `visup update` chỉ nhận tên kênh
  `stable|beta|nightly` — truyền số version vẫn lỗi HTTP 404 khó hiểu (guard thân thiện
  dời `ST-829`, `VD-860`); preflight `BLOCKED-ENV` exit 3 duyệt thiết kế nhưng triển khai
  đầu `v0.5.1` (`ST-830`). Quick-fix `VS0402` đã **tắt** ở `v0.5.0` (viết lại theo CST ở
  `v0.5.1`, `VD-859`).

## v0.4.0 — 2026-12-10

Mốc **nhập từ bàn phím**: API thư viện chuẩn tăng `317 → 318` hàm trên 26 module (thêm `io.read_line`), khoá cache đổi theo nhãn phiên bản mới.

- **`std.io` nhập một dòng**: thêm `io.read_line()` đọc một dòng từ stdin (bỏ xuống dòng cuối, hết dữ liệu trả chuỗi rỗng), dùng được ở bản native lẫn trên web qua ô dữ liệu đầu vào của sân chơi; `API-STD = 318` giữ nguyên 26 module.
- **Web cùng mốc**: sân chơi có ô nhập stdin, tour 20 bài với bài nhập bàn phím ở vị trí thứ tư, mini-game và REPL giữ nguyên hành vi khi không có dữ liệu nhập.

## v0.3.0 — 2026-12-10

Mốc **thư viện chuẩn mở rộng và đa nền tảng**: API thư viện chuẩn tăng `258 → 317` hàm trên 26 module (thêm 6 module), parser thu hồi theo câu lệnh, chính sách lỗi đồng nhất, bản macOS chính thức.

- **Module mới**: `std.toml` (decode/encode subset), `std.args` (parse/help), `std.log`, `std.ini`, `std.semver`; cộng `std.bytes` (10 hàm trên kiểu `bytes` thật).
- **Hàm mới theo module**: `std.json` thêm helper tra cứu/chuyển kiểu và `pointer`/`merge_patch`; `std.csv` delimiter tùy chỉnh; `std.regex` captures/captures_all; `std.env` get_or/require/parse; `std.proc` run_with (cwd + env); `std.list` frequency/group_by/partition/sort_desc/sort_by_desc/reduce; `std.str` parse_bool/to_fixed; `std.math` gcd/lcm/is_prime.
- **Ngôn ngữ và runtime**: parser thu hồi theo câu lệnh báo nhiều lỗi cùng lúc thay vì dừng ở lỗi đầu; `json.encode`/`base64.encode` trả `Result`, tràn số nguyên báo `VS0507`; chẩn đoán kênh/spawn đúng mã (`VS0401`/`VS0508`); trap `map.filter` thống nhất interp/VM; thư mục tạm độc quyền; tăng tốc xoá `HashIndex`.
- **Nền tảng**: thêm asset macOS `aarch64` và `x86_64` (`.tar.gz` + `visup`), sửa lỗi biên dịch macOS ở `st_mode`; `visup` mặc định trỏ GitHub Releases bản mới nhất; installer một dòng tự tải toolchain và đặt mặc định trên Linux/macOS/Windows. Binary macOS chưa ký số Apple chính thức.
- **Web cùng mốc**: playground chạy trên trình duyệt gồm REPL từng dòng, mini-game điều khiển nhân vật bằng code, tour 19 bài (thêm type/impl, Result, enum, closure, async/await và bài đặt tên tiếng Việt có dấu).

## v0.2.0 — 2026-12-09

Mốc **thư viện thực dụng**: API thư viện chuẩn tăng `176 → 258` hàm trên 20 module, không thêm dependency ngoài nào (ADR `VD-521` chỉ duyệt `regex-lite 0.1.9`).

- **`std.math` (26 hàm)**: lượng giác/log/mũ, `abs`/`abs_int` (kiểm tràn), `floor`/`ceil`/`round`/`trunc`, `min`/`max`/`clamp`, `hypot`, `is_nan`/`is_inf`, hằng `pi`/`e`.
- **`std.base64` (6 hàm)**: chuẩn + URL-safe, `encode`/`decode` byte và `encode_str`/`decode_str`; 0 dependency.
- **`std.env` (7 hàm)**: `get`/`has`/`vars`/`home_dir`/`temp_dir`/`os`/`arch`; thiếu host/WASI trả `VS0604`.
- **`std.io`**: `eprint`/`eprintln`/`is_tty`, thêm `read_stdin` (tối đa 8 MiB, UTF-8 lossy).
- **`std.http` v2 (9 hàm)**: `HttpResp` + `request`/`request_timeout`/`get_resp`/`get_resp_timeout`/`post`/`post_json`/`put`/`patch`/`delete`; chống CR/LF, body ≤ 8 MiB, không tự theo redirect.
- **`std.rand` (8 hàm)**: Xoshiro256**, seed tường minh (`seeded`), `int`/`float`/`bool`/`bytes`/`uuid`/`choice`/`shuffle`; **không** phải CSPRNG.
- **`std.time`**: `sleep_ms` sync-only (âm/vượt 24 h hoặc frame async ⇒ `Err`), `parse_duration`/`format_duration` (`1h30m`, `1s500ms`, đơn vị `d/h/m/s/ms`, không âm, chống tràn).
- **`std.url` (6 hàm)**: `encode`/`decode`, `parse_query`/`build_query`, `parse` (7 thành phần), `join` (RFC 3986).
- **`std.csv` (2 hàm)**: `parse`/`encode` RFC 4180, ô nhiều dòng/ngoặc kép, trả `Result`.
- **`std.regex` (7 hàm)**: `is_valid`/`is_match`/`find`/`find_all`/`replace_first`/`replace_all`/`split`; engine `regex-lite 0.1.9` (ADR `VD-521`), không backtracking nguy hiểm.
- **`std.proc` (1 hàm)**: `run(cmd, args, stdin) -> Result[map[str, str], Error]` qua `Host::ngoai_day_du`; map `{stdout, stderr, code, ok}`; tôn trọng `--strict-caps`/`cap[Proc]`.
- **`std.crypto`**: thêm `sha512`/`sha512_bytes`/`hmac_sha512` (dùng `sha2` sẵn có), hex thường, HMAC RFC 2104 block 128.
- **Bất biến giữ nguyên**: 0 `unsafe`, `VBC1 VERSION = 2` (55 thẻ), `API-CODES = 57`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `size_of::<Value>() == 32`; workspace + `vis-host-wasm` + VS Code `0.2.0`.

## v0.1.1 — 2026-12-09

- **CLI/DX**: `vis run`/`vis test` mặc định chạy **máy ảo bytecode** (+cache), nhanh hơn engine thông dịch **4–19×**; `--interp` giữ engine tham chiếu/debug, `--vm` vẫn được nhận để tương thích script cũ; `vis repl` giữ interp.
- `vis run -e '<mã>'` chạy một đoạn mã ngay; `vis <tệp.vis|.vish> [-- args…]` tự định tuyến như `vis run`; dòng shebang `#!…` ở dòng 1 được bỏ qua.
- **VM**: hỗ trợ tham số variadic `...rest` (gom đối số vị trí còn lại thành `list` tại call-site, không đổi định dạng VBC1).

## v0.1.0 — 2026-12-08 (Phát hành công khai đầu tiên)

Bản phát hành công khai đầu tiên của ViScript. Hợp đồng công khai: `docs/COMPATIBILITY.md` (SemVer `0.x`).

- **Ngôn ngữ lõi**: kiểu tĩnh (`int/float/bool/str/()/list/map/set/Option/Result/Error/Span/chan/stream/dyn Trait`), hàm/closure/generic/trait/impl/enum/match, module `use`, kiểm tra kiểu, bytecode VBC1 (`VERSION=2`, 55 thẻ) và VM/interpreter tương đương.
- **Kiểu & dữ liệu v0.1.0**: `set[T]` (8 phương thức lõi), `stream[T]` kéo lười (9 phương thức lõi), `dyn Trait` dispatch vtable 0 `unsafe`, `Error.span: Span?`.
- **Đồng thời & bộ nhớ**: `async/await`, `chan(0)` rendezvous + `chan(n)` đệm hữu hạn, `SendValue`/`SharedChan` thuần `std::sync`, bộ lập lịch M:N `StealPool` (`VIS_WORKERS`), `CycleTracker` thu hồi chu trình cục bộ (0 `unsafe`), `size_of::<Value>() == 32`.
- **An ninh mặc định**: `--strict-caps` bật mặc định (`--no-strict-caps` để tắt tạm), `NamePolicy::Strict` mặc định, sandbox/capability cho fs/net/proc.
- **Gói & phân phối**: `vis.toml` (parser thuần Rust), MVS, `vis.lock` v3 (`LOCK_PHIEN_BAN=3`, `manifest_hash/sig/checksum_db/deps`), xác minh Ed25519 + SumDB fail-closed (`VS0708`), `vis pkg` (`add/install/update/list/remove/gc/lock/tree/verify/migrate`), `visup` quản lý toolchain.
- **Công cụ**: `vis` (run/check/test/fmt/doc/lsp/repl/pkg/plugin/doctor/version/new), LSP + extension VS Code (grammar, inlay/completion/hover/diagnostic/type_definition), WASI + Plugin ABI V2 (tương thích V1).
- **Bất biến**: 0 `unsafe`, 0 dependency Cargo ngoài mới, DAG 24 crate / 5 tầng, `API-STD=176`, `API-CODES=57`.
