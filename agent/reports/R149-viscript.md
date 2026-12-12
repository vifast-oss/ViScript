<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R149 — Báo cáo ViScript (API vòng 2 · `get_str` map · ví dụ mới)

- **Round:** R149
- **HEAD:** `38bc2e1f` (ST-569; ST-567 `69e1efcf`; ST-568 `1c014858`; ST-561g `cfe70dd7`)
- **Ngày:** 2026-12-12
- **Phạm vi:** sau R148 — thêm 8 hàm thư viện (API-STD 351→359), tối ưu `VisMap::get_str` cho F6/F7, mở rộng ví dụ `time.format`/`list.stdev`/`fs.modified`, audit API/perf vòng 2 (Iceman+Muse).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 359`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-568 (VD-645) — `VisMap::get_str` trong F6/F7

- Hai arm `MapGetInterpRemAddAssignToSlot` và `MapGetInterpAddAssignToSlot` đổi `m.get(&Value::Str(khoa.clone()))` → `m.get_str(&khoa)`, bỏ cấp phát `String`/`Value` mỗi vòng; cùng hàm băm, hit/miss/bail giữ nguyên.
- A/B release `ps` (median 21): `map_lookup` **10→8 ms (−20%)**, `opt-bench` **9→8 ms (−11,1%)**; `mapbench/listbench/trim-matches/fib_iter` 0,0%; `fib_rec` 20 ms hai bên.

### ST-567 (VD-646) — predicate list + xoá tiền tố/đuôi str

- `list.count`, `list.take_while`, `list.drop_while` (gọi callback một lần/phần tử, dừng ở `false` đầu; lỗi callback lan truyền); `str.remove_prefix`, `str.remove_suffix` (**không lỗi**: khớp ⇒ phần còn lại, không khớp/tiền tố rỗng ⇒ nguyên `s`).
- 2 ca `st567_common` parity interp≡VM; API 356.

### ST-569 (VD-647) — `list.min_by/max_by/remove_at`

- `min_by`/`max_by` gọi khoá một lần/phần tử, so `cmp_value`, rỗng ⇒ `None`, hoà giữ **phần tử đầu**, khoá `int|str` như `sort_by`; `remove_at` trả danh sách mới, âm/ngoài biên trap `VS0501`.
- 2 ca `st569_common` (gồm trap biên cả hai engine); API 359.

### ST-561g — ví dụ mới

- `vi-du/thoi-gian.vis` dùng `time.format`; `thong-ke.vis` dùng `list.stdev`; `tep-walk.vis` dùng `fs.modified`; smoke **144/144**.

### Audit vòng 2

- Iceman+Muse đề xuất 10 hàm; giao nhau `list.count`; chốt 8 hàm, **loại `map.entries`** (kiểu cặp dị kiểu không biểu đạt sạch bằng `Ty`), hoãn `remove_at` (đã làm sau) và các hàm trùng method.
- Perf: hai báo cáo đồng thuận `get_str`; Iceman NO-GO fusion mới cho top 3 (dispatch đã bão hoà), Muse NO-GO fuse fib_rec.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại ST-568/567/569 (smoke **144/144**) |
| `vis-diff` 100000 | **lech=0** ×3: `get_str` 69,0 s · ST-567 75,4 s · ST-569 69,4 s (seed `3523158054`) |
| Test đích | `st567_common` 2 ca, `st569_common` 2 ca, 8 unit `fast_map*` |
| `api_std_khop_code` | **PASS** (API-STD 359 khớp registry) |
| Docs | `vis-docs-check` 220 liên kết; doc-python 25/25 |

## 3. Sổ nợ

- SO-NO giữ **252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng**; còn mở #225/#234/#235/#237/#249/#250.
- `map.entries` NO-GO; `time.format`/`fs.modified`/`list.stdev` đã xong.

## 4. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=359/26; 1 dependency ngoài (`regex-lite`).
- Cặp `VD-511`: audit API vòng 2 + perf vòng 2 (Iceman/Muse), phiên chính implement + A/B + gate/diff.
- `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`).

## 5. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest.
- Tiếp theo:
  1. Rà `vi-du/` dùng API mới (min_by/max_by/remove_at, take_while) và thêm cookbook.
  2. Cân nhắc `list.remove_at` method-form? (không bắt buộc); `map.entries` chờ thiết kế `Ty` cặp.
  3. `fib_rec` ~20 ms: không còn cửa sổ fusion >5%, chỉ xét frame reuse khi có thiết kế an toàn.
  4. Nợ #249/#250/#234/#237 khi có thiết kế.

## 6. Ghi chú đo lường

- A/B dùng release `ps`, `taskset -c 2`, median 9–21; `--time` phân giải 1 ms nên xen kẽ ≥15 cặp cho lát nhỏ.
- Stdout hai bên A/B giống nhau từng byte; không đổi VBC1/API-CODES.
- Sau head, `vi-du/danh-sach-nang-cao.vis` (min_by/max_by/count/take_while/drop_while/remove_at) + 3 grep ×2 engine ⇒ smoke **150/150**, docs-check **221** liên kết.
- Sau head, `vi-du/danh-sach-nang-cao.vis` + smoke 150/150; `ST-570` (VD-648) gộp 4 lệnh rotate local: fib_iter **7→5 ms (−28,6%)**, các bench khác 0%; diff 100k `lech=0`.
- `ST-573` (VD-649) vá review: min_by/max_by khoá hỗn hợp trap, fs.modified floor pre-1970 + chối FIFO, F6 alias key, fuse chết; 35 test fast_, gate PASS, smoke 150/150, diff 100k `lech=0`.
- `ST-573b`: test Rust khoá pre-1970 (`FileTimes`, −500 µs ⇒ `-1`) + FIFO ⇒ `Err`; `vi-du/bao-cao-so.vis` dùng `map.keys_sorted`; gate PASS, smoke 150/150.
- Thử F9 `i % c == 0` (6 lệnh, fib_iter): A/B median 13 **0,0%** ⇒ **hoàn nguyên**, không commit (tiêu chí <5%). Bài còn lại không có cửa sổ fusion ≥5% an toàn.
- `chuoi-unicode.vis` dùng `str.reverse`/`remove_prefix`/`remove_suffix` (thay đảo thủ công) ⇒ smoke **154/154**.
