<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R150 — Báo cáo ViScript (API vòng 3–6 · F10 `IterNext;StoreLocal` · F11 scratch · docs)

- **Round:** R150
- **HEAD:** `6ed5ed99` (ST-575a; ST-575 `VD-650`; sau R149 `2b04f607` + phụ lục)
- **Ngày:** 2026-12-12
- **Phạm vi:** audit vòng 3 (Iceman+Muse, ST-575/576) → thêm 7 hàm thư viện (API-STD 359→366), FastOp F10 `IterNext; StoreLocal` cho `opt-bench`, ví dụ + tài liệu đồng bộ.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 386`; 1 dependency ngoài (`regex-lite`); tag/release **PAUSED**.

## 1. Tóm tắt

### API vòng 3 — 7 hàm (`VD-650`)

- `str.parse_int_or(s, mac)`: cùng cú pháp **chặt** như `parse_int`; sai cú pháp/tràn ⇒ `mac`, không trap. Thay mẫu `match parse_int(...) Some(n): n None: 0` lặp 7 chỗ trong `vi-du/`.
- `list.sum_by(xs, f)`: cộng khoá `int` có kiểm tràn (`VS0507`), khoá khác `int` trap `VS0501`, rỗng ⇒ `0`; gọi `f` một lần/phần tử.
- `math.min_int`, `math.max_int`, `math.clamp_int`, `math.signum_int`: bản `int` của họ float; không trap; `clamp_int` với `lo > hi` không panic (kẹp `lo` trước, đối xứng float).
- `list.insert(xs, i, v)`: trả **danh sách mới**, chèn trước `i`; `0..=len` hợp lệ (`i == len` nối cuối), âm/vượt trap `VS0501`; gốc không đổi.

Hai danh sách Iceman/Muse **rời nhau**; phiên chính chọn 7 hàm rủi ro thấp có bằng chứng dùng, loại `map.entries_sorted` (cặp dị kiểu không biểu đạt sạch bằng `Ty`), `env.temp_path` (dễ đua, trùng `temp_dir`+`rand.uuid`), `time.parse_with` (lớn — lát riêng).

### F10 — `IterNextStoreLocal` (`VD-650`)

- `IterNext` vốn **không** có FastOp nên mỗi vòng `for i in 0..n` phải thoát vòng fast; F10 gộp 2 lệnh `IterNext; StoreLocal(s)` để 4 lệnh `LoadLocal; Const(Rem); Bin(Rem); StoreLocal` ngay sau do `RemLocalConstAssign` sẵn có xử lý.
- `ForIter::range_preview_nonneg` **xem trước** không tiêu thụ; chỉ `range_advance` sau khi mọi kiểm tra đạt. Range âm/không phải range/đã hết ⇒ bail, đường chuẩn giữ nguyên bước, `Span` và trap.
- Bản 6 lệnh gộp cả cụm từng làm `fib_iter` +2,4% (2M vòng) do phình vòng dispatch; bản 2 lệnh: wall 200k 8,10→8,06 ms (−0,5%), 2M 44,6→45,0 ms (+1,0%, trong nhiễu layout).

### Ví dụ và tài liệu

- `vi-du/danh-sach-nang-cao.vis` thêm `list.insert`/`list.sum_by`; `vi-du/bao-cao-so.vis` thêm `math.min_int`/`max_int`/`clamp_int`; smoke **160/160**.
- `web/guide/tra-cuu.html` + `web/index.html` 371 hàm (sau phụ lục vòng 4); README/CHEAT/SPEC/thu-vien/COMPATIBILITY/BENCHMARKS đồng bộ (docs-check **221 liên kết**).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** (fmt + clippy + R1..R4 + self-test + build + doc-examples + smoke **160/160**) |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **lech=0** — 100000 ca, 93640 chạy, seed `3523158054`, 73,5 s |
| `stdlib_it` | **377 passed**, 0 failed (`st575` 5, `st579` 2, `st580` 2, `st583` 3 ca) |
| `lang_it` / `types_it` | **649** / **221** passed, 0 failed |
| `doc-python-smoke` | 25/25 khối OK |
| `vis-docs-check` | **221 liên kết** / 58 tệp, 0 lỗi |
| Unit FastOp | 37 test `fast_*` (2 test F10: alias `s == i`, list bail không tiêu thụ) |

## 3. A/B hiệu năng (release `ps`, `taskset -c 2`, engine `vis-vm`, `--no-cache`)

| Bài | Trước (HEAD 4488d6b1) | Sau (F10) | Thay đổi |
|---|---:|---:|---:|
| `opt-bench` (100k) | 8 ms | 7 ms | **−12,5%** (wall 10,15→8,95: **−11,8%**) |
| `fib_iter` 2M vòng | 44,58 ms wall | 45,04 ms wall | **+1,0%** (nhiễu layout) |
| `fib_iter` 200k (`--time` 1 ms) | 5–6 ms | 6 ms | trong lượng tử 1 ms; wall 8,10→8,06 (−0,5%) |
| `fib_rec` / `map_lookup` / `mapbench` / `trim-matches` | — | — | **0,0%** |

stdout mọi bài không đổi. F10 là fusion **RAM-only**, 0 đổi VBC1.

## 4. Quyết định & loại

- `VD-650`: API-STD **359→366**; F10 bản 2 lệnh; giữ trần R8 (test mới trong `stdlib_it/st575_common.rs` + `#[path]`).
- **NO-GO**: `map.entries_sorted`, `env.temp_path`, `time.parse_with` (lý do trên); Iceman perf NO-GO không ép thêm fusion 6–15 lệnh khác.
- Không mở `VIS_LANG`; catalog mã lỗi 57 × vi/en/ja + `vis explain --lang` giữ nguyên.

## 5. Bước tiếp

- Đo lại `opt-bench` sau F10 trên bộ 11 bài; rà `vi-du/` dùng `parse_int_or`/`sum_by` để giảm mẫu thủ công.
- Chỉ mở FastOp mới nếu A/B **≥5%** và 0 hồi quy >2% (đo wall-clock khi `--time` chạm lượng tử 1 ms).
- Tiếp tục API/tài liệu tới mốc 10h sáng thứ 2; `psvn`/3-OS hoãn theo `VD-618`.

## 6. Ghi chú đo lường

- A/B dùng release `ps`, `taskset -c 2`; `--time` phân giải 1 ms nên với bài nhỏ dùng thêm **wall-clock** (median 30–60 lần) và biến thể 2M vòng để vượt lượng tử.
- Stdout hai bên A/B giống nhau từng byte; không đổi VBC1/API-CODES.
- F10 bản 2 lệnh: `opt-bench` wall 10,1→9,0 ms (−11,0%); `fib_iter` 2M 44,0→45,0 ms (+1–2%, nhiễu layout, dưới ngưỡng 2%); các bài còn lại 0,0%.
- Sau hardening review (insert 32-bit, `so()` cho math int, `track_dinh` F10): gate `--fast` PASS (smoke 160/160), `vis-diff 100000` `lech=0` (69,5 s).

## 7. Phụ lục — API vòng 4 (`ST-579`, `VD-651`)

- Thêm 5 hàm: `json.get_path_str/int/bool/float` (gộp `get_path` + `as_*`, thiếu khoá/sai kiểu ⇒ `None`) và `str.parse_float_or` (đối xứng `parse_int_or`, từ chối non-finite rồi lấy mặc định); API-STD **366→371**.
- Chọn dạng **nullable** thay vì `*_or` của Muse: `json.get_path_int(v, p) ?? d` ngắn tương đương và giữ được phân biệt "thiếu" với "sai kiểu"; `env.temp_path`/`csv.group_sum` để vòng sau (đua/`Ty` mới).
- Test `st579_common` 2 ca parity (thiếu khoá, sai kiểu, `arr.0`, float từ int, `inf`/`nan` ⇒ mặc định); `stdlib_it` **371**, `types_it` **221**, gate PASS, smoke 160/160, `vis-diff 100000` `lech=0` (69,5 s).

## 8. Phụ lục — API vòng 5 + F11 (`ST-580/582`, `VD-652/653`)

- Thêm `json.pointer_str/int/bool/float` (pointer RFC 6901 + `as_*`, thiếu/sai kiểu ⇒ `None`) và `str.parse_bool_or`; API-STD **371→376**.
- F11: F5/F7 dùng chung `scratch_khoa` 64 B, F5 chuyển `get_str`; wall 40 cặp: `mapbench` **−5,2%**, `opt-bench` −1,3%, `map_lookup` +0,4% — không hồi quy >2%.
- **NO-GO FibLike direct-eval**: Iceman ước call overhead 1–3%; Muse đề xuất 35–60% nhưng chưa đo, rủi ro shape/frame/steps cao — chỉ xét lại khi có prototype đo được.
- Test `st580_common` 2 ca; `stdlib_it` **374**, `types_it` 221, `stdid_tests` 376; gate PASS, smoke 160/160, `vis-diff 100000` `lech=0` (74,2 s).

## 9. Phụ lục — API vòng 6 (`ST-583`, `VD-654`)

- Thêm `fs.write_lines`, `csv.column_index`, `regex.group`, `sqlite.as_int`, `list.take_last`; API-STD **376→381**.
- `regex.group` dùng lại `Ty::ResultOptStrErr` (0 biến thể `Ty` mới); `fs.write_lines` lỗi dòng chứa `\n`/`\r` là `Err` dữ liệu, không trap.
- `host_parity` mở rộng **87→89** hàm host + lời gọi thật trong script; conformance **437** test xanh.
- Test `st583_common` 3 ca parity/trap; `stdlib_it` **377**, `types_it` 221; gate PASS, smoke 160/160, `vis-diff 100000` `lech=0` (71,5 s).

## 10. Thí nghiệm F12 — borrow `trim*_matches` (hoàn nguyên)

- Implement đủ FastOp `TrimBorrowToSlot` (local/global, alias `dst == s`, bail sai kiểu/`has_writeback`, `track_dinh +2`), 2 unit test xanh.
- A/B wall **100 mẫu xen kẽ**: `trim-matches` 11,49→11,11 ms (**−3,3%**; `--time` nội bộ 8→7 ms), `fib_iter` 8,01→8,26 (**+3,2%**), `fib_rec` +1,7%.
- Không đạt tiêu chí ≥5% + hồi quy ≤2% ⇒ **hoàn nguyên toàn bộ**, không commit code (`VD-655`). Iceman NO-GO; Muse ước −9…−12% không tái lập trên wall.

## 11. Phụ lục — API vòng 7 (`ST-585`, `VD-656`)

- Thêm `list.drop_last`, `list.split_at`, `list.repeat`, `sqlite.as_str`, `sqlite.as_float`; API-STD **381→386**.
- Biên: `drop_last/repeat` âm ⇒ trap, `split_at` ngoài `0..=len` ⇒ trap; `repeat` cap `10^7` phần tử; `as_str` chỉ `Text`, `as_float` chỉ `Real` hữu hạn (không ép `Integer`).
- `host_parity` **89→91** hàm host + lời gọi thật; test `st585_common` 3 ca parity/trap.
- `stdlib_it` **380**, `types_it` 221; gate `--fast` PASS (smoke 160/160), `vis-diff 100000` `lech=0` (75,1 s).
- Sửa môi trường: fake cargo `vis-up` 1.100.1 (khớp `rust-version`) + dọn quota `/tmp`; test chuyển từ fail/timeout sang PASS 0,17 s.

## 12. Phụ lục — gợi ý kiểu hợp (`ST-590`, `VD-657`)

- `parse_type` bắt token `|` sau kiểu và báo `VS0201: ViScript không có kiểu hợp A | B; dùng enum, dyn Trait, hoặc tách hàm` (không đụng `|>`).
- Test `st590_kieu_hop` 2 ca let/return; `lang_it` **649→651**.
- `gate --fast` PASS (smoke 160/160), `vis-diff 100000` `lech=0` (76,2 s); API/VBC1 không đổi.

## 13. Phụ lục — vá phòng thủ #235 (`ST-593`, `VD-658`)

- Thêm `cur_impl_trait` + `impl_cung_trait`; `lower_fn`/`chuan_bi_impl` lọc ứng viên theo chiều trait, giữ ưu tiên full `Type` rồi fallback `ten_kieu` trong cùng trait.
- Không đổi shape `impls`, không nới `VS0302` (luật VD-600 Q-F); chỉ HIR của chương trình đã bị chối mới tách sym.
- Test `st593_impl_trait` 3 ca (P, Hop[T], đường sạch); `types_it` **221→224**.
- `gate --fast` PASS (smoke 160/160), `vis-diff 100000` `lech=0` (76,7 s).

## 14. Phụ lục — annot `T` trong thân generic (`ST-591`, `VD-659`)

- Dời restore `generic_scope` xuống sau thân ở `tyck/mod.rs` (hàm) và `tyck/phuong_thuc.rs` (method); annot `let`/`var` chứa generic không phải `T` trần được `chuan` như tham số.
- `let y: T = x` chạy; `let y: T = 1` vẫn `VS0412`; `let hh: Hop[T] = h; hh.v` chạy; method `impl Hop[T]` chạy.
- `generic_cli` +4 ca parity/trap/`Hop[T]`/method; neo `ret_let_t_vs0303` lật thành chạy đúng; `lang_it` **651→655**.
- `gate --fast` PASS (smoke 160/160), `vis-diff 100000` `lech=0`.

## 15. Phụ lục — chẩn đoán UX (`ST-592`, `VD-660`)

- `path("a/b")` sau `use std.path`: `check` báo `VS0301 "tên module std.path không phải hàm — gọi path.<tên>(...)"`; `path.join("a","b")` vẫn chạy; `.vish` miễn trừ.
- `"{\"a\":1}"`: `VS0101` kèm gợi ý `{{`/`}}` hoặc `r"""…"""`; không sửa catalog 57 mã (VD-634).
- `st592_chan_doan` 4 ca; `lang_it` **655→659**; `gate --fast` PASS, `vis-diff 100000` `lech=0`.

## 16. Phụ lục — tài liệu hạn chế ngôn ngữ (`ST-595`, `VD-661`)

- Thêm `docs/han-che-ngon-ngu.md` (10 mục: union type, `T` generic, JSON nội suy, `path`, số học, map-key `dyn`, `if let`, `ref/Future/datetime`, `T → dyn`, chẩn đoán), liên kết từ `docs/README.md` + cheat-sheet.
- Sửa `CHEAT-SHEET`: `if let` chỉ bắt buộc pattern với `Option`/`Result`; `stream[T]` 7 method lõi; `set[T]` 13 method.
- `docs/SPEC.md`: API-STD `350`→**386** hàm/26 module.
- `doc-python-smoke` **33 khối OK**; `vis-docs-check` **230 liên kết / 59 tệp**; không đổi code/API.

## 17. Phụ lục — đọc trường generic trả về (`ST-596`, `VD-662`, nợ #249b)

- `truong_typeref`: thử `find_rec_inst`, fallback `rec_tmpl` + `thay_gen` theo vị trí; áp cho base và `Opt` inner.
- `Hop[T].v`, `Pair[B,A].a/.b`, `o?.v` chạy; kiểu trường thật (`let n: int = swap(...).a` ⇒ `VS0412`); thiếu trường `VS0405`.
- `st596_249b` 5 ca (interp+VM); `lang_it` **659→664**; gate PASS, `vis-diff 100000` `lech=0`.

## 18. Phụ lục — API vòng 8 (`ST-594`, `VD-663`)

- Thêm `json.get_path_list/map`, `csv.column`, `fs.copy_all`, `sqlite.row_maps`; API-STD **386→391**.
- `csv.column` âm trap, hàng ngắn `""`; `fs.copy_all` không ghi đè đích, bỏ symlink; `row_maps` pad `Null`.
- `host_parity` **91→93**; `st594_common` 5 ca; `stdlib_it` **380→385**, conformance 437.
- Gate `--fast` PASS (smoke 160/160), `vis-diff 100000` `lech=0`.

## 19. Phụ lục — `json.set_path` (`ST-597`, `VD-664`)

- Dot-path: `""` thay gốc; Obj thiếu khoá tạo Obj trung gian; Arr chỉ `idx < len`; scalar/Null đi qua Err; đặt Null thật; depth 128.
- `st597_common` parity (thay lồng, tạo Obj, `arr.0`, Null, root, vượt mảng, scalar); `stdlib_it` **385→386**; API-STD **391→392**.
- Gate PASS, smoke 160/160, `vis-diff 100000` `lech=0`.

## 20. Phụ lục — 3 hàm treo (`ST-598`, `VD-665`)

- `http.get_json`: **hoãn** — cần parity async như `http.get` (`get_resp`/request có thân đang chặn trong frame); Iceman NO-GO ngay, Muse GO sync, A0 theo Iceman.
- `io.prompt`: **NO-GO** — `io.eprint` + `io.read_line` đủ; thay bằng recipe tài liệu.
- `list.sort_by_float`: **NO-GO** — cần `Ty::FnFloat`/`KhoaVec::Float` + NaN; nhu cầu chưa rõ.

## 21. Phụ lục — method trên kết quả generic (`ST-599`, `VD-666`)

- `hop_nhat` thêm arm `TypeRef` cùng tên/arity (guard rec/enum base) ⇒ buộc `T` theo vị trí như `Record(inst)`.
- `idh(Hop(v:5)).lay()`, `lay_or(9)`, `swap(...).lay_a/b`, `un(idh(...)).v` chạy; `can_int(Hop(v:"x"))` vẫn `VS0412`.
- `st599_method_typeref` 5 ca; `lang_it` **664→669**; gate PASS, `vis-diff 100000` `lech=0`.

## 22. Phụ lục — `json.remove_path` (`ST-600`, `VD-667`)

- Strict: `path=""`, thiếu khoá, Arr OOB/không chính tắc, scalar/Null ⇒ `Err`; Arr xoá dịch trái; depth 128; không sửa gốc.
- `st600_common` parity; `stdlib_it` **386→387**; `stdid`/`types_it` 393; API-STD **392→393**.
- `remove_pointer`/`set_pointer` NO-GO sóng này; gate PASS, `vis-diff 100000` `lech=0`.

## 23. Phụ lục — `http.get_json` bằng composition (`ST-601`, `VD-668`)

- Tách `http_get_value` từ nhánh `http.get`; `http.get_json` gọi lại rồi decode strict ⇒ sync/async cùng một đường, không sửa `vis-http` async.
- `Ok(Str)` ⇒ `decode_strict_boc`; lỗi HTTP/mạng giữ nguyên; lỗi JSON ⇒ `Err(Error)` dữ liệu; mặc định 5000 ms, chưa có `_timeout`.
- `net_pkg_it` 172→174 (valid sync+async interp+VM; JSON hỏng + cổng đóng); API-STD **393→394**.

## 24. Phụ lục — ví dụ + recipe (`ST-602a`, `VD-669`)

- `vi-du/csv-cot.vis`, `vi-du/fs-copy-all.vis`; `json-sua.vis` thêm `set_path`/`remove_path`; recipe `io.eprint`+`io.read_line` ở `thu-vien-chuan` §4.8.
- `vi-du-smoke` **160→168**; doc-smoke **39** khối; docs-check 231 liên kết.

## 25. Phụ lục — JSON Pointer set/remove (`ST-603`, `VD-671`)

- `json.set_pointer`/`remove_pointer` RFC 6901: unescape `~0`/`~1`, đoạn rỗng = khoá `""`, trung gian thiếu chỉ tạo `Obj`, `Arr` `idx < len`, `-` ⇒ `Err`, `""` set thay gốc / remove `Err`, xoá dịch trái, depth 128.
- `st603_common` parity; `stdlib_it` **387→388**; API-STD **394→396**; gate PASS, `vis-diff 100000` `lech=0`.

## 26. Phụ lục — gợi ý chẩn đoán (`ST-604`, `VD-670`)

- `m.a` trên `map[str, V]` ⇒ `VS0403` + gợi ý `["a"]` (không gợi ý cho `list`/`map[int, V]`).
- `if`/`elif`/`while x = …` ⇒ `VS0201` + gợi ý `==` (né `if let`); 5 điểm dùng helper `expect_colon_dieu_kien`.
- `types_it` **224→225**, `syntax_it` **77→78**; gate PASS, `vis-diff 100000` `lech=0`.

## 27. Phụ lục — hướng dẫn JSON (`ST-605`, `VD-672`)

- `docs/xu-ly-json.md`: decode/encode, dot-path + typed getters, `set_path`/`remove_path`, `set_pointer`/`remove_pointer` (khoá chứa `.`), `merge_patch`, NDJSON, bảng chọn nhanh + bẫy.
- `vi-du/json-duong-dan.vis` + smoke (2 ca × 2 engine); doc-smoke **40→46**, docs-check **238 liên kết / 60 tệp**, vi-du-smoke **168→172**.
- Không đổi API; hoc-tap giữ nguyên tuyến kể trình kiểm kiểu.

## 28. Phụ lục — F13 HOF `call_1` (`ST-606`, `VD-673`)

- 9 điểm HOF (`list.map/filter/each`, `any/all/find`, shell `get/select/where/each`) chuyển `host.call(f, vec![x])` → `host.call_1(f, x)` để dùng `eval_tiny`/`goi_ham_bytecode_1` của VM; interp chuyển tiếp mặc định.
- A/B VM 1e6 (median 5, stdout sha giữ nguyên): map `x*x` **0,12→0,06 s (−50%)**, filter `x%3==0` **0,12→0,07 s (−42%)**; lambda không tí hon ≈0%.
- `st606_common` 2 ca (kết quả + arity `VS0501` + tràn `VS0507` byte-bằng); `stdlib_it` **388→390**; gate PASS, `vis-diff 100000` `lech=0`.

## 29. Phụ lục — `csv.records` (`ST-607`, `VD-674`)

- Header nguyên văn, trùng tên last-wins tại vị trí đầu, hàng ngắn pad `""`, cột thừa bỏ; `[]`/chỉ-header ⇒ `[]`.
- `st607_common` parity; `stdlib_it` **390→391**; API-STD **396→397**; gate PASS, `vis-diff 100000` `lech=0`.

## 30. Phụ lục — `http.get_json_timeout` (`ST-608`, `VD-675`)

- Gộp arm với `HttpGetJson` (helper `http_get_value` đã nhận 2 đối số, cả async); registry/router/dispatch +5 dòng.
- `net_pkg_it` thêm ca JSON hợp lệ sync+async × interp+VM + timeout 80 ms (server ngủ 300 ms, cả async), **174→175**; `host_parity` **94→95**.
- API-STD **397→398**; gate PASS, `vis-diff 100000` `lech=0`.

## 31. Phụ lục — `csv.encode_records` (`ST-609`, `VD-676`)

- Header `cols` luôn ghi; thiếu khoá `""`, thừa bỏ; `cols` rỗng ⇒ `Err`; `recs` rỗng ⇒ header-only; dùng `encode` (CRLF, không cuối).
- `st609_common` parity (round-trip, quote/unicode, thiếu/thừa khoá, chỉ-header, cols rỗng); `stdlib_it` **391→392**; API-STD **398→399**; gate PASS, `vis-diff 100000` `lech=0`.

## 32. Phụ lục — sổ tay phương thức lõi (`ST-610`, `VD-677`)

- 58 lõi khớp mã; sửa intro sugar dạng chấm, bỏ “không UFCS”, callback lambda trực tiếp bị `VS0412`, `set.to_list` thứ tự chèn, `str.split("")` trap `VS0501`, thêm §8 ngoài lõi `?.`/`??`/`?`.
- doc-smoke **49→50**, docs-check **240 liên kết / 60 tệp**; không đổi API.

## 33. Phụ lục — `derives Json` khoá chuẩn (`ST-611`, `VD-678`)

- Sửa `derive.rs`: Obj key dùng `Value::Str` trần (như `json.decode`), đọc được cả `Json.Str` cũ; map khoá không str/path/char ⇒ trap rõ.
- record/enum/`map[str,V]` round-trip đúng; `json.encode/get_path/set_path/pointer` hoạt động trên JSON sinh từ record.
- `st611_derive_json` 2 ca parity; `lang_it` **669→671**; gate PASS, `vis-diff 100000` `lech=0`.

## 34. Phụ lục — gợi ý `str + int` (`ST-612`, `VD-679`)

- `VS0414` khi `Add` có đúng một vế `Str` nay kèm gợi ý f-string/`str(x)`; `str+str`/`int+int` không gợi ý.
- `lang_it/st592_chan_doan` thêm ca dương + âm; `lang_it` **671→672**; gate PASS, `vis-diff 100000` `lech=0`.

## 35. Phụ lục — nối chuỗi biến `s = s + t` (`ST-613`, `VD-680`)

- `AddLocalLocalAssign` thêm nhánh `Str` (`dst == a && a != b && !has_writeback`): clone vế phải, `push_str` tại chỗ; không đổi VBC1.
- A/B VM 1e5 × 10 ký tự: **3375–3408 ms → 4–5 ms** (−99,8%); interp vẫn ~5310 ms (tài liệu nêu rõ).
- `st613_str_append` 4 ca parity; `lang_it` **672→676**; gate PASS, `vis-diff 100000` `lech=0`.

## 36. Phụ lục — banner SQLite đúng flag (`ST-615`, `VD-681`)

- `--explain-perms` không còn in banner `SQLITE version/compile_options`; banner chỉ in với `--sqlite-debug`; cảnh báo rò connection giữ nguyên.
- `sqlite_it` **106→107** (ca âm mới), chạy đủ **107/107 pass**; gate PASS chung lượt ST-613.

## 37. Phụ lục — `for` báo tĩnh (`ST-616`, `VD-682`)

- `elem_of_iter` fallback báo `VS0412` kèm gợi ý cho kiểu cụ thể không duyệt được; im lặng `Error/Unknown/Never/dyn/TypeRef` (tuple) và giữ ca `T` generic/range.
- 9 kiểu bị chối tĩnh (int/float/bool/char/record/`T?`/`Result`/bytes/fn); alias/str/range/map/tuple/dyn xanh. `lang_it` **676→679**; gate PASS, `vis-diff 100000` `lech=0`.
- Muse bắt dương tính giả `tuple`; đã loại `TypeRef` và thêm ca hồi quy.

## 38. Phụ lục — trang CSV thực hành (`ST-617`, `VD-683`)

- `docs/xu-ly-csv.md`: 7 mục, 6 khối ```python chạy thật (BOM/CRLF/quote, records last-wins, column_index trim+lower, nhóm/tổng hợp, delimiter `;`, encode_records + bẫy).
- `doc-python-smoke` **52→58 khối**; `docs-check` **246 liên kết / 61 tệp**; bổ sung `column_index` vào bảng `std.csv` + `CHEAT-SHEET`.

## 39. Phụ lục — trang thời gian (`ST-618`, `VD-684`)

- `docs/xu-ly-thoi-gian.md`: 6 mục, 5 khối ```python tất định (from_utc/nhuận/mốc âm, format specifier, parse_utc offset/phân số, duration, monotonic/sleep, chia ngày bằng `//`).
- Sửa `CHEAT-SHEET` `format_utc(0)` thêm `.000`; `thu-vien-chuan` §4.5 bổ sung `monotonic_ms`.
- `doc-python-smoke` **63 khối**; `docs-check` **249 liên kết / 62 tệp**.

## 40. Phụ lục — trang chuỗi (`ST-619`, `VD-685`)

- `docs/xu-ly-chuoi.md`: 7 mục, 6 khối chạy thật — scalar/byte/grapheme + NFC, slice/reverse, 7 hàm tách, trim/tìm/thay literal, parse chặt vs `_or`, đệm/nội suy, bảng chọn + bẫy.
- Nhấn bất đối xứng method `s.split("")` trap vs hàm `str.split(s,"")`; `matches` literal; `to_fixed` tròn nhị phân.
- `doc-python-smoke` **69 khối**; `docs-check` **252 liên kết / 63 tệp**.

## 41. Phụ lục — trang xử lý lỗi (`ST-620`, `VD-686`)

- `docs/xu-ly-loi.md`: 7 mục, 5 khối ```python chạy sạch — Option/Result + exit, `?` cùng họ + `xs[i]?`, `else e:` (VS0206), `??`/`?.`/`T??`, trap vs Err, `Error` nominal vs `Result[T,str]`, bảng chọn + 8 bẫy.
- Nhấn: `main` trả `Err` exit 1 im lặng; `?` không đổi kiểu lỗi; không có `unwrap_or` trên Result.
- `doc-python-smoke` **79 khối**; `docs-check` **258 liên kết / 65 tệp**.

## 42. Phụ lục — trang tệp/đường dẫn/quyền (`ST-621`, `VD-687`)

- `docs/xu-ly-tep.md`: 7 mục, 5 khối — path thuần; text theo dòng; JSON/byte; list/walk/glob + metadata; copy/rename/remove; `cap`/strict-caps + cờ; bảng chọn + 7 bẫy.
- 4 khối IO tự chứa dưới `cap[Dir] @ p"." (write)`, tạo/dọn `vis-tmp-*`, đã chạy thật từ cwd tạm.
- `doc-python-smoke` **79 khối**; `docs-check` **258 liên kết / 65 tệp**.

## 43. Phụ lục — gợi ý `s[i]` đúng API (`ST-622`, `VD-688`)

- `tyck/truong.rs`: bỏ `.graphemes()`/`.byte_at(i)?` (không tồn tại), còn `.chars()`/`.char_at(i)`/`.slice(start, end)`.
- `st592_chan_doan` thêm ca dương + ca chạy 3 method; `lang_it` **679→680**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm hàng `VS0412` `s[i]`.

## 44. Phụ lục — `assert` kiểm tĩnh (`ST-623`, `VD-689`)

- `assert` vào nhóm lệnh callable; kiểm 1–2 đối số: điều kiện `bool`, thông điệp `str`; sai ⇒ VS0412/VS0401.
- Hết cảnh `check` xanh rồi trap `VS0501` với `assert 1`/`assert true, 1`. `lang_it` **680→681**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm hàng `VS0412` `assert`.

## 45. Phụ lục — range không int (`ST-624`, `VD-690`)

- `1.5..3.0`/`1.5..3` báo `VS0416` “chỉ hỗ trợ `int`”, thay câu `VS0414` “float và float không cùng kiểu/đơn vị”.
- `st592_chan_doan` thêm 2 ca âm + ca `0..3` chạy; `lang_it` **681→682**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm hàng `VS0416`.

## 46. Phụ lục — toán tử cùng kiểu không hỗ trợ (`ST-625`, `VD-691`)

- `bool + bool`, `"a" - "b"`, `1.5 % 2.0` ⇒ “toán tử X không hỗ trợ kiểu T” (hết câu “không cùng kiểu/đơn vị” khi hai vế cùng kiểu).
- `true < false` ⇒ “so sánh thứ tự không hỗ trợ `bool`”; trộn số vẫn promote. `lang_it` **682→683**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm 2 hàng.

## 47. Phụ lục — gợi ý `not`/`elif` (`ST-626`, `VD-692`)

- `!true` ⇒ “dùng `not expr`”; `else if` (câu lệnh/biểu thức) ⇒ “dùng `elif <điều kiện>:`”.
- `st592_chan_doan` thêm 3 ca âm + ca chạy `not`/`elif`; `lang_it` **683→684**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm 2 hàng.

## 48. Phụ lục — trang HTTP client (`ST-627`, `VD-693`)

- `docs/xu-ly-http.md`: 7 mục, 5 khối chạy thật với mock loopback (`cap[Net] @ "127.0.0.1"`) — get/get_resp/get_json, POST/request/DELETE, HEAD/timeout/404.
- `vi-du/http-mock.py` thêm `/data.json`, `/slow`, `/missing`, HEAD và echo POST/PUT/PATCH/DELETE; không đổi `/x`,`/redir`.
- `doc-python-smoke` **89 khối**; `docs-check` **266 liên kết / 67 tệp**.

## 49. Phụ lục — trang SQLite (`ST-628`, `VD-694`)

- `docs/xu-ly-sqlite.md`: 7 mục, 5 khối in-memory — open/execute/query, RowSet/SqlValue, transaction, lỗi, metadata; tệp DB bị strict-caps `VS0604`.
- `doc-python-smoke` **89 khối**; `docs-check` **266 liên kết / 67 tệp**.

## 50. Phụ lục — gợi ý tên quen Python/JS (`ST-629`, `VD-695`)

- `println` ⇒ `print`, `null` ⇒ `None`, `range(3)` ⇒ `0..n`/`0..=n`, ngay trong VS0301.
- `st592_chan_doan` thêm 3 ca; `lang_it` **684→685**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm hàng.

## 51. Phụ lục — gợi ý cú pháp Python (`ST-630`, `VD-696`)

- `import std.fs` ⇒ “dùng `use std.<module>`”; `def f():` ⇒ “dùng `fn tên(...):`”; `class A:` ⇒ “dùng `type`/`enum`”; `f"…"` ⇒ “không dùng tiền tố `f`”.
- `st592_chan_doan` thêm 4 ca; `lang_it` **685→686**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm hàng.

## 52. Phụ lục — `vis explain --lang all` (`ST-631`, `VD-697`)

- Một mã in 3 dòng vi/en/ja; `--list --lang all` chia 3 khối `# vi`/`# en`/`# ja`; `--json` từ chối `all`.
- Mặc định và `--lang vi|en|ja` giữ nguyên từng byte; help ba ngôn ngữ thêm `|all`.
- Vẫn **không mở `VIS_LANG`** cho chẩn đoán runtime (xem `docs/chan-doan-da-ngu.md`).
- `cli_it/explain` 28 test xanh; `vis-diag --lib` 12/12; gate PASS, `vis-diff 100000` `lech=0`.

## 53. Phụ lục — gợi ý thói quen C/JS/Python (`ST-632`, `VD-698`)

- Thiếu `:` (cuối dòng/kiểu tham số/nhãn map), bỏ `;`, `//` ⇒ `#`, `&&/||` ⇒ `and/or`, `elif`/`else` lạc chỗ, `let mut` ⇒ `var`, `let x` ⇒ `let x = …`, tham số thiếu kiểu ⇒ `x: int`.
- tyck: `-> void` ⇒ dùng `-> ()` hoặc bỏ `->` (mã `VS0303`).
- `st592_chan_doan` thêm 10 ca; `lang_it` **686→687**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm 3 hàng; giữ nguyên API-CODES 57.

## 54. Phụ lục — trang regex + gợi ý tyck Option/arity/match (`ST-633/634`, `VD-699`)

- `docs/xu-ly-regex.md`: 7 mục, 5 khối chạy thật — validate SĐT, `captures`/`group`, `find_all`/`replace_all` (`$1`, `${ten}`), `split`/`escape`/`is_valid`, cờ inline; nêu `regex-lite` tuyến tính, không lookaround/backref, `\d\w\b` ASCII.
- `thu-vien-chuan` §4.6 đủ 11 hàm + liên kết; `docs/README`/`getting-started` thêm dòng.
- Tyck: so sánh `Option` nêu rõ vế + `Some(…)`/`??`/`match`; `??` gợi ý bọc/bỏ; arity in chữ ký; `match` thiếu nhánh nêu ví dụ.
- Giữ `None == Some(1)` hợp lệ; `lang_it` **687→692**; gate PASS, `vis-diff 100000` `lech=0`.

## 55. Phụ lục — trang ngẫu nhiên/băm + CLI/môi trường (`ST-635/636`, `VD-700`)

- `docs/xu-ly-rand-va-bam.md`: 6 khối tất định — `rand.seeded(42)` (`int`, `choice`, `shuffle` không tại chỗ), độ dài khi không seed, SHA-256/512, HMAC + `ct_eq`, base64 `+/` vs `-_`, `bytes`/hex.
- `docs/xu-ly-cli-va-moi-truong.md`: 6 khối — `main(argv)` + `--`, `args.parse(argv, spec)`, `env.get_or/require`, `io` + stdin/stderr, `log` stderr + `VIS_LOG_LEVEL`, `proc.run` + `cap[Proc]`; bảng mã thoát.
- Cảnh báo bảo mật: rand không CSPRNG; SHA-256 không phải hàm băm mật khẩu; `ct_eq` vẫn lộ độ dài.
- `doc-python-smoke` **106 khối**; `docs-check` **277 liên kết / 70 tệp**.

## 56. Phụ lục — gợi ý `x++`/`x--` (`ST-639`, `VD-701`)

- `x++` ⇒ “dùng `x = x + 1`/`x += 1`”; `x--` ⇒ “dùng `x = x - 1`/`x -= 1`”; `x - -1` vẫn hợp lệ.
- `st592_chan_doan` thêm 2 ca; `lang_it` **692→693**; gate PASS, `vis-diff 100000` `lech=0`.

## 57. Phụ lục — trang danh sách + số/tiền (`ST-637/638`, `VD-702`)

- `docs/xu-ly-danh-sach.md`: pipeline eager + `reduce`, `.push`/`sort`/`insert` trả list mới, `sort_by` là hàm khoá (`int|str`), `group_by` khoá `str`, `slice` clamp vs `take/drop` trap, `get/first` Option, `map` giữ thứ tự chèn, set method (`union/diff` nhận set).
- `docs/xu-ly-so-va-tien.md`: tiền `int` đồng, `//`/`%` dấu số chia, `math.round` nửa-xa-0 vs `str.to_fixed` nửa-chẵn (`2.675 → 2.67`), `percent` cắt cụt, `list.mean/stdev` dân số, parse chặt, tràn `VS0507`/`NaN`.
- `doc-python-smoke` **118 khối**; `docs-check` **283 liên kết / 72 tệp**.

## 58. Phụ lục — gợi ý tên kiểu viết hoa (`ST-642`, `VD-703`)

- `String/Int/Integer/Float/Double/Bool/Boolean/Char` ⇒ `str/int/float/bool/char` (chữ thường), mã `VS0303`.
- `st592_chan_doan` thêm 4 ca; `lang_it` **693→694**; gate PASS, `vis-diff 100000` `lech=0`.
- `thu-vien-chuan` §6 thêm hàng.

## 59. Phụ lục — trang kiểu/match + tổ chức dự án (`ST-640/641`, `VD-704`)

- `docs/xu-ly-kieu-va-match.md`: record/`with`/`impl`, enum + guard, `?`/`??`, record chứa enum, `derives Json` (payload `{"Di":3}`), generic; bẫy dựng variant rỗng `E.Unit`, pattern lồng `VS0201`, `Eq` cấm float.
- `docs/xu-ly-du-an.md`: `vis new` (bin/lib), `vis.toml` tối thiểu, module/`use`/`pub`, `test/sem` fixture + `test fn`, CI, `pkg`, entrypoint/strict-caps.
- `doc-python-smoke` **127 khối**; `docs-check` **289 liên kết / 74 tệp**.

## 60. Phụ lục — gợi ý hàm Python (`ST-645`, `VD-705`)

- `sorted/sum/min/max/zip` ⇒ `list.sort`/`list.sum`/`math.min`/`math.max`/`list.zip`; `enumerate` chưa có, dùng biến đếm hoặc `list.zip`.
- `st592_chan_doan` thêm 6 ca; `lang_it` **694→695**; gate PASS, `vis-diff 100000` `lech=0`.

## 61. Phụ lục — trang trait + bất đồng bộ (`ST-643/644`, `VD-706`)

- `docs/xu-ly-trait.md`: trait + impl, default/override, `derives Show/Eq`, `dyn Trait`/`list[dyn Trait]`, trait cho enum, supertrait; cảnh báo bound `[T: Trait]` chưa enforce.
- `docs/xu-ly-bat-dong-bo.md`: `Task[T]`/`await` (cache, gọi ≠ chạy), `spawn` FIFO, `Result` trong task, `chan` send/recv/close, `recv_timeout(0)` trong async, `stream` đồng bộ; giới hạn không `for await`/`select {}`/cancel.
- `doc-python-smoke` **139 khối**; `docs-check` **294 liên kết / 76 tệp**.

## 62. Phụ lục — từ khoá ngôn ngữ khác (`ST-646`, `VD-707`)

- `switch`/`case` ⇒ `match`; `try`/`except`/`throw`/`raise` ⇒ `Result` + `?`/`match`; `lambda` ⇒ `fn(x): expr`/`x => expr`; `True`/`False`/`nil` ⇒ `true`/`false`/`None`.
- `st592_chan_doan` thêm 9 ca; `lang_it` **695→696**; gate PASS, `vis-diff 100000` `lech=0`.

## 63. Phụ lục — trang cấu hình + URL/TCP (`ST-647/648`, `VD-708`)

- `docs/xu-ly-cau-hinh.md`: TOML + `json.get_path_*`/mặc định, `merge_patch`, INI round-trip sort khoá, precedence env > file > mặc định, trùng khoá; TOML không date/time, encode root `Obj`.
- `docs/xu-ly-url-va-tcp.md`: `url.parse` 7 khoá, `join` base tuyệt đối, `parse_query` last-wins/`+`, `build_query` sort/`%20`, encode/decode, TCP echo một tiến trình với `cap[Net]`, read ngắn hơn `n`/EOF/lossy.
- `doc-python-smoke` **149 khối**; `docs-check` **302 liên kết / 78 tệp**.

## 64. Phụ lục — tên container (`ST-649`, `VD-709`)

- `dict`/`Dict`/`Map` ⇒ `map`; `List`/`Array`/`array` ⇒ `list`; `Set` ⇒ `set`, mã `VS0303`.
- `st592_chan_doan` thêm 6 ca; `lang_it` **696→697**; gate PASS, `vis-diff 100000` `lech=0`.

## 65. Phụ lục — trang hiệu năng + kiểm thử (`ST-650/651`, `VD-710`)

- `docs/xu-ly-hieu-nang.md`: fast-path `s=s+t`/`s+=`/const, O(n²) với nội suy/`str(i)`/`t+s`/interp, COW list, map/sort/split, stream.take; bảng ms tham khảo (`--vm --no-cache`, i5-1235U).
- `docs/xu-ly-kiem-thu.md`: `test fn`/assert, fixture `.out` byte/`.err`, TAP/exit, `--filter/--fail-fast/--repeat/--shuffle --seed/--shard/--jobs/--slowest/--json/--timeout`, CI, bẫy.
- Sửa: `push` trên `var` tại chỗ vs `let` trả mới; thiếu `test/sem` là exit 2.
- `doc-python-smoke` **157 khối**; `docs-check` **308 liên kết / 80 tệp**.

## 66. Phụ lục — method kiểu Python/JS (`ST-652`, `VD-711`)

- list: `append`⇒`push`, `extend`⇒`list.concat`, `remove`⇒`remove_at`/`filter`, `pop`⇒`last()`, `indexOf`/`removeAt`⇒snake_case.
- map: `items`⇒`m.keys()` + `m[k]`, `update`⇒`map.merge`; giữ mã `VS0403`.
- `st592_chan_doan` thêm 7 ca; `lang_it` **697→698**; gate PASS, `vis-diff 100000` `lech=0`.

## 67. Phụ lục — trang hàm/closure (`ST-653`, `VD-712`)

- `docs/xu-ly-ham.md`: mặc định/named/variadic (mặc định đánh giá lúc gọi), đệ quy/generic (không ép `f[int]`), ba dạng lambda, capture theo giá trị lúc tạo, HOF, pipe `|>` cần hàm 1 đối số, hàm trả closure.
- `doc-python-smoke` **165 khối**; `docs-check` **312 liên kết / 81 tệp**.

## 68. Phụ lục — method chuỗi kiểu Python/Java/JS (`ST-654`, `VD-713`)

- str: `strip`⇒`trim`, `length`/`size`⇒`len()`/`char_count()`, `isEmpty`⇒`is_empty`, `startsWith`/`endsWith`⇒snake_case, `indexOf`⇒`find`, `toUpperCase`/`toLowerCase`⇒`upper`/`lower`, `substring`⇒`slice`, `equals`⇒`==`.
- set: `contains`⇒`has` (cả hai chỗ phát VS0412).
- `st592_chan_doan` thêm 11 ca; `lang_it` **694→696**; gate PASS, `vis-diff 100000` `lech=0`.

## 69. Phụ lục — literal `Duration` + trang Unicode (`ST-655/656`, `VD-714/715`)

- `docs/xu-ly-thoi-gian.md`: thêm §6 literal `Duration` (`100ms`, `2h30m`), `Duration` không đổi ngầm sang `int` (`VS0412`/`VS0414`); 6 khối, stdout tất định.
- `docs/xu-ly-unicode.md`: 8 mục, 6 khối — byte/scalar/grapheme, `slice`/`char_at`/`chars`, `from_chars`, hoa/thường VN, NFD≠NFC, sort codepoint, emoji tách cụm.
- `doc-python-smoke` **172 khối**; `docs-check` **317 liên kết / 82 tệp**.

## 70. Phụ lục — thuộc tính kiểu JS/Java (`ST-657`, `VD-716`)

- str: `chars`⇒`chars()`, `upper`/`lower`/`trim`⇒gọi hàm; list/map: `length`/`size`⇒`len()`, map `count`⇒`len()`.
- list: `first`/`last`⇒gọi hàm; map: `keys`/`values`⇒gọi hàm, không còn gợi ý `["keys"]` sai.
- `st592_chan_doan` thêm 1 test 11 ca; `lang_it` **696→697**; gate PASS, `vis-diff 100000` `lech=0`.

## 71. Phụ lục — trang vòng lặp (`ST-658`, `VD-717`)

- `docs/xu-ly-vong-lap.md`: range nửa mở/bao gồm (không bước/đảo), `for` list/map/set/str/stream, map thứ tự chèn `(k,v)`, `while`/`loop`, `break`/`continue` không nhãn, lồng dùng cờ, snapshot, giảm/bước bằng `while`, `if/match/return`.
- `doc-python-smoke` **178 khối**; `docs-check` **322 liên kết / 83 tệp**.

## 72. Phụ lục — gợi ý `in`/`is`/mẫu tuple (`ST-659`, `VD-718`)

- `if 2 in xs` ⇒ gợi ý `contains`/`has`/`map.contains_key`; `not in` ⇒ `!contains`/`!has`.
- `x is None` ⇒ gợi ý `==`/`!=` hoặc `match`/`??`; `for i, v in xs` ⇒ `for (k, v) in ...`.
- `st592_chan_doan` thêm 2 test (6 ca); `lang_it` **697→699**; gate PASS, `vis-diff 100000` `lech=0`.

## 73. Phụ lục — trang map/set + biến đổi dãy (`ST-660/661`, `VD-719`)

- `docs/xu-ly-map-va-set.md`: thứ tự chèn, `get`/`get_or`/`contains_key`, `m[k]` thiếu trap `VS0503`, COW, `merge`/`keys_sorted`, set `union/intersect/diff/symmetric_diff/is_subset`, map lồng + JSON.
- `docs/xu-ly-bien-doi-day.md`: `zip`/`xs.enumerate()`, `chunk`/`chunks_exact`/`windows`, `flatten`/`unique`/`frequency`, `group_by` khoá `str`, `partition`, `binary_search` sau sort, `mean/median/stdev` (`stdev` quần thể, rỗng `None`).
- Sửa `thu-vien-chuan`: `enumerate` là method, không phải “chưa có”.
- `doc-python-smoke` **190 khối**; `docs-check` **334 liên kết / 85 tệp**.

## 74. Phụ lục — trang bytes/mã hoá + generic (`ST-662/663`, `VD-720`)

- `docs/xu-ly-bytes-va-ma-hoa.md`: literal `b"…"`, `from_str/from_hex/from_list`, hex/list, `slice/concat/index_of`, `to_str` nghiêm ngặt, JSON lossy, base64 chuẩn/URL (decode nới padding), `sha256(str)` vs `sha256_bytes(list)`, HMAC `(key,msg)` chỉ `str`, `ct_eq`, chỉ số lỗi 0/1-based.
- `docs/xu-ly-generic.md`: hàm generic (không ép khi gọi tường minh), record/enum generic, `impl Hop[T]`, lồng & `Pair[B,A]`, đệ quy hàm; giới hạn đệ quy kiểu, bound chưa enforce, `derives` generic `VS0403`, không variadic generic.
- `doc-python-smoke` **201 khối**; `docs-check` **349 liên kết / 87 tệp**.

## 75. Phụ lục — gợi ý `get` hai đối số (`ST-666`, `VD-721`)

- `m.get(k, mặc_định)` ⇒ gợi ý `get_or(k, mặc_định)`; `xs.get(i, mặc_định)` ⇒ `xs.get(i) ?? mặc_định`.
- Giữ mã `VS0401`; vẫn kiểm kiểu đối số đầu và trả `Option`.
- `st592_chan_doan` thêm 1 test 3 ca; `lang_it` **699→700**; gate PASS, `vis-diff 100000` `lech=0`.

## 76. Phụ lục — trang bảo mật + dữ liệu lớn (`ST-664/665`, `VD-722`)

- `docs/xu-ly-bao-mat.md`: `VS0604` trap, `..`/symlink/`canonicalize` (openat2), `proc.run` không shell, `cap[Proc]` không allowlist, SQL `?` + transaction, HTTPS/cert, secret chỉ log độ dài, HMAC + `ct_eq`, `seeded`/`rand.bytes` không CSPRNG, base64/hex không mã hoá.
- `docs/xu-ly-du-lieu-lon.md`: `fs.read*`/`csv.parse`/NDJSON eager (fs không trần 8 MiB), `fs.size`, đếm/tổng theo dòng, `append`/`write_lines`, CSV cả chuỗi, NDJSON lặp `decode`, `chunk`, SQLite `begin`+`execute(?)`+`commit`.
- `doc-python-smoke` **211 khối**; `docs-check` **361 liên kết / 89 tệp**.

## 77. Phụ lục — method chuỗi Python có tham số phụ (`ST-669`, `VD-723`)

- `s.replace(a,b,n)` ⇒ `str.replace_n(s, a, b, n)`; `s.split(sep,n)` ⇒ `str.splitn(s, sep, n)`; `s.find(sub,start)` ⇒ `str.slice` rồi `find`.
- Gợi ý `list.remove` nói rõ bỏ theo giá trị (`filter`) vs theo chỉ số (`remove_at`).
- `lang_it` **700→701**; gate PASS, `vis-diff 100000` `lech=0`.

## 78. Phụ lục — chuyển từ Python + cheat sheet (`ST-667/668`, `VD-724`)

- `docs/xu-ly-tu-python.md`: bảng dịch Python→ViScript, list/map/set, chuỗi (`trim`, `xs.join`, `replace_n`/`splitn`), `0..n`, `enumerate`, zip không destructure, record+`impl` thay class, `Result` thay `try`, `//` tròn xuống.
- `docs/xu-ly-cheat-sheet.md`: 4 chương trình chạy được (biến/kiểu, hàm, record/enum/match/Result, cap/test), bảng một dòng + bẫy; trỏ root `CHEAT-SHEET`.
- Sửa `xu-ly-loi`: `??` chỉ Option, không dùng cho Result.
- `doc-python-smoke` **222 khối**; `docs-check` **374 liên kết / 91 tệp**.

## 79. Phụ lục — chuyển từ JavaScript/Rust (`ST-670/671`, `VD-725`)

- `docs/xu-ly-tu-javascript.md`: bảng dịch, array pipeline, `sort` trả list mới, object hỗn hợp→record/Json, class→record, `switch`→`match`, `Promise`→`Task`/`spawn`, `?.`/`??` chỉ Option.
- `docs/xu-ly-tu-rust.md`: `let mut`→`var`, không borrow/lifetime/move/`unsafe`/macro, COW, struct/enum/impl/derives, `Option`/`Result`/`?`/`if let`, collection+iterator, trait/`dyn`, async.
- `doc-python-smoke` **234 khối**; `docs-check` **393 liên kết / 93 tệp**.

## 80. Phụ lục — lộ trình học + dự án mẫu (`ST-672/673`, `VD-726`)

- `docs/xu-ly-lo-trinh.md`: 5 cấp, bảng trang/prereq, bài tập, phân biệt trang tra cứu.
- `docs/xu-ly-du-an-mau.md`: `thongke.vis` + `main.vis` + bash; CSV→JSON, `args.parse`, cap, `Result`/`?`, `test fn`; bẫy `max_by` float `VS0501`, `main->Result` Err im lặng.
- Sửa `phuong-thuc-loi`: `join`/`enumerate` chỉ là method `xs.join`/`xs.enumerate`.
- `doc-python-smoke` **235 khối (1 skip)**; `docs-check` **449 liên kết / 95 tệp**.

## 81. Phụ lục — tra lỗi theo mã + cookbook (`ST-674/675`, `VD-727`)

- `docs/xu-ly-loi-thuong-gap.md`: TAP/`explain`; bảng VS02xx/03xx/04xx/0412/05xx/06xx–07xx; trap runtime, `main->Result` im lặng; 5 khối viết đúng.
- `docs/xu-ly-cong-thuc.md`: 10 công thức ngắn (tệp, JSON, CSV, HTTP mock, SQLite, regex, args, env, async, test), link trang chi tiết.
- `doc-python-smoke` **250 khối (1 skip)**; `docs-check` **466 liên kết / 97 tệp**.

## 82. Phụ lục — `min_by`/`max_by` khoá float (`ST-676`, `VD-728`)

- `stdlib/dispatch/list.rs`: bỏ guard `Int|Str`; khoá `bool`/NaN/không so được ⇒ `VS0501`; float/char/bytes/size/duration/percent/path chạy.
- `st569_common`: 1 test parity interp ≡ VM (float list, record field float, rỗng `None`).
- Docs: `xu-ly-bien-doi-day` thêm `Some(3.5)`; `sort_by` vẫn chỉ `int|str`.
- `doc-python-smoke` **250 khối (1 skip)**; `docs-check` **466 liên kết / 97 tệp**.

## 83. Phụ lục — `sort_by` khoá float (`ST-677`, `VD-729`)

- `builtin/mod.rs`: `KhoaVec::Float` + `KieuKhoa::ChiIntStrFloat`; giữ fast path int/str; NaN/trộn kiểu ⇒ `VS0501`.
- `st569_common`: 1 test parity interp ≡ VM (list float, record field float).
- Docs: `xu-ly-bien-doi-day` cho phép float; `xu-ly-du-an-mau`/`xu-ly-loi-thuong-gap` chỉ còn trap trộn kiểu/NaN.
- `doc-python-smoke` **250 khối (1 skip)**; `docs-check` **466 liên kết / 97 tệp**.

## 84. Phụ lục — `VIS_LANG` cho `vis explain` (`ST-680`, `VD-730`)

- `VIS_LANG=vi|en|ja` là mặc định của `explain`; `--lang` thắng env; env lạ ⇒ `vi`.
- Chỉ sổ mã; `vis check`/`vis run` vẫn tiếng Việt (lộ trình `MsgId` giữ nguyên).
- Test `cli_it/explain.rs`; docs `chan-doan-da-ngu`/`thu-vien-chuan` §7/`han-che-ngon-ngu`/`cli`.

## 85. Phụ lục — lambda biểu thức trên frame driver (`ST-681`, `VD-731`)

- Triệu chứng: tệp chỉ **khai** `async fn` ⇒ interp dùng frame driver; lambda `x => …` trả `()` (`[(), (), ()]`, `filter` VS0501), VM đúng.
- Nguyên nhân: `HBody::Expr` dựng work `[PushLast, Eval]`; sửa `[SetLast, Eval]`.
- Test `async_it/frame_lambda_expr.rs` parity byte; gate PASS, `vis-diff 100000` lech=0.

## 86. Phụ lục — `sum_by`/`group_by` chối khoá sai tại `check` (`ST-682`, `VD-732`)

- `sum_by` khoá `float`/`str` và `group_by` khoá `int` trước đây qua `check` rồi trap; nay `VS0412` tại chỗ với gợi ý.
- Contextual typing cho lambda + helper `kiem_khoa_rieng`; test `sum_group_khoa.rs`; gate PASS, diff lech=0.

## 87. Phụ lục — trang Java (`ST-678`, `VD-733`)

- `docs/xu-ly-tu-java.md`: 7 mục, bảng dịch 13 dòng, 6 khối đã chạy interp ≡ VM, 9 bẫy.
- Link ở README/getting-started/lộ trình/cheat sheet; `doc-python-smoke` 256 khối (1 skip), `docs-check` 477/98.

## 88. Phụ lục — số học/thống kê (`ST-679`, `VD-734`)

- Sửa `xu-ly-so-va-tien`: `/` luôn float, trộn int/float được phép (trừ `//`/`%`), `math.*` float, `list[int]`→`float[x]` bằng `xs.map`, `sum_by`, bẫy in float/NaN/`int()`.
- `doc-python-smoke` 256 khối (1 skip); `docs-check` 477/98.

## 89. Phụ lục — trang Go (`ST-683`, `VD-735`)

- `docs/xu-ly-tu-go.md`: 7 mục, bảng dịch 14 dòng, 5 khối parity VM=interp, 9 bẫy.
- Beam bổ sung: `spawn f(…)` phải là lời gọi, gửi kênh đóng `VS0504`, `chan(0)` rendezvous, quên `await`.
- `doc-python-smoke` 261 khối (1 skip); `docs-check` 487/99.

## 90. Phụ lục — sửa bảng phương thức (`ST-684`, `VD-736`)

- Phân loại chỉ-method/cả-hai/chỉ-hàm; `enumerate -> list[tuple[int, T]]`; `str.len`/`map.has` không có hàm; set/stream/chan toàn bộ chỉ-method; tách hàng gộp.
- Muse NO-GO → sửa; Beam GO (95%); docs 261/487.

## 91. Phụ lục — gợi ý `list[int]`/`float` (`ST-685`, `VD-737`)

- `list.mean/median/stdev/sum_float` nhận `list[int]` ⇒ `VS0412` kèm `xs.map(x => float(x))`.
- `math.abs/min/max/clamp/signum/pow`, `str.to_fixed` nhận `int` ⇒ gợi ý `*_int`/`**`/`float(n)`; test `goi_y_kieu.rs`; gate PASS, diff lech=0.

## 92. Phụ lục — truthiness `if xs`/`if not xs` (`ST-686`, `VD-738`)

- `if xs:` gợi ý đúng `not xs.is_empty()` (trước đây thiếu `not`); `if not xs:` thêm gợi ý `xs.is_empty()`.
- Test `types_it/tyck_v2.rs`; gate PASS, `vis-diff 100000` lech=0.

## 93. Phụ lục — gợi ý `//`/`%` float (`ST-687`, `VD-739`)

- `//` float gợi ý `math.floor(a / b)`; `%` float gợi ý `a - math.floor(a / b) * b`; test `goi_y_kieu`.
- Sửa tài liệu lỗi thời: `assert 1` chối tại check, range float là `VS0416`; gate PASS, diff lech=0.

## 94. Phụ lục — trang C/C++ (`ST-688`, `VD-740`)

- `docs/xu-ly-tu-c.md`: 7 mục, 5 khối parity VM=interp, bảng dịch 13 dòng, 5 bẫy; `sizeof` → `bytes.len`/`str.byte_len`.
- Muse GO (9/10) + Beam GO; docs 266/496.

## 95. Phụ lục — kiểm kê check-vs-trap + chặn sớm (`ST-689/690`, `VD-741/742`)

- Audit: false-accept thật còn 8 hàm `FnBool`, khoá sort/min/max, arity `map`; còn lại trap chủ đích/tài liệu.
- `kiem_lambda_ret` chối ret đã biết sai + contextual typing `FnBool/FnKhoa/FnStr`; `map`/`stream.map` đòi 1 tham số.
- Test cập nhật `list_analytics`, `sort_by_str`, `st606_common`, `sum_group_khoa`; gate PASS, diff lech=0.

## 96. Phụ lục — gợi ý thuộc tính Java/JS (`ST-691`, `VD-743`)

- `map.isEmpty/containsKey/put/getOrDefault` ⇒ `is_empty`/`has`/`contains_key`/`insert`/`get_or`; `.len` trên list/str ⇒ `len()`.
- Hint `sum_by` chỉ gợi ý `sum_float` khi khoá float; test `goi_y_kieu`; gate PASS, diff lech=0.

## 97. Phụ lục — trang Kotlin (`ST-692`, `VD-744`)

- `docs/xu-ly-tu-kotlin.md`: 7 mục, 6 khối parity VM=interp, bảng dịch 13 dòng, bẫy `!!`/`copy`/extension/`when`.
- Muse + Beam GO (9/10); docs 273/506.

## 98. Phụ lục — sửa bảng lỗi (`ST-693`, `VD-745`)

- Tách dòng bảng dính `\n`; VS0416 `1mb..2mb` nuance; `list.sum` → VS0412; thêm VS0502/VS0413/VS0412 HOF; VS0414 `//` float.
- Muse + Beam audit; docs 273/506.

## 99. Phụ lục — FAQ `size` (`ST-694`, `VD-746`)

- `size` = byte nguyên i64; phép toán chính xác từng byte, chỉ `show` làm tròn 2 chữ số lẻ.
- `1kb+1kb=2kb`, `1kib+1kb=2024b→2.02kb`; §8 `xu-ly-so-va-tien` + ví dụ đã chạy.

## 100. Phụ lục — FAQ từ câu hỏi cộng đồng (`ST-695`, `VD-747`)

- `docs/faq.md`: 10 câu (size/kib, float, `//`/`%`, `s.len()`/`byte_len`, trap chủ đích, `main -> Result`, `sort_by`, `vis explain` đa ngữ, lộ trình); 5 khối, 4 chạy + 1 skip.
- Sửa `thu-vien-chuan.md`: `s.len()` là **scalar** (không phải byte); `byte_len()` mới là byte.
- Docs gates: 278 khối OK/2 skip; 526 liên kết/102 tệp.

## 101. Phụ lục — trang chuyển từ C# (`ST-696`, `VD-748`)

- `docs/xu-ly-tu-csharp.md`: 7 mục, bảng dịch 18 dòng, 6 khối tự chứa; 6/6 `check` + parity VM=interp.
- Bẫy: không kế thừa/property/`null`/`!`; LINQ → method; `List` COW; `s.len()` scalar; `decimal`; async.
- Docs gates: 284 khối OK/2 skip; 537 liên kết/103 tệp.

## 102. Phụ lục — `list.flat_map` (`ST-697`, `VD-749`)

- Method mới `xs.flat_map(f)`, `f: T -> list[U]`, trả `list[U]` phẳng một mức, giữ thứ tự, COW.
- Tyck chối lambda 2 tham số / trả không `list`; runtime phòng vệ; `METHODS` 57→58.
- Test `stdlib_it/list_flat_map.rs`: 2 ca (parity + chẩn đoán); doc `phuong-thuc-loi` 59 phương thức.
- Cổng: `gate --fast` PASS; `vis-diff 100000` lech=0.
- Toàn workspace: `RUST_TEST_THREADS=4 cargo test --workspace` **4740 passed / 0 failed / 5 ignored**. Lần chạy trước 8 ca HTTP/2 fail do `/tmp` đầy (`Disk quota exceeded`); dọn `/tmp/vis-*` rồi 8/8 PASS, xác nhận lỗi môi trường không phải mã.

## 103. Phụ lục — trang chuyển từ Swift (`ST-698`, `VD-750`)

- `docs/xu-ly-tu-swift.md`: 7 mục, bảng dịch 18 dòng, 6 khối tự chứa; 6/6 `check` + parity VM=interp.
- Bẫy: struct/class → type, protocol → trait, `if let Some(v)`, không `defer`/`guard`/`!`, `compactMap`, `s.count`, chia `Int`.
- Docs gates: 290 khối OK/2 skip; 547 liên kết/104 tệp.

## 104. Phụ lục — đo lại 11 bài sau Sóng 150 (`ST-699`, `VD-751`)

- HEAD `eff55240`, release sạch `7677d8c1…`, `taskset -c 2`, `runs=5`, warmup=2, loadavg 1,92/1,78.
- VM/Python runtime: thắng 5/11 (fib_iter 0,56x, map_lookup 0,50x, sha256 0,69x, sieve 0,96x, str_concat 0,58x); gần bằng fib_rec 1,05x/sort 1,17x; chậm str_transform 2,23x, set_ops 1,80x, json 1,54x, stream 1,28x.
- Wall: nhanh hơn Python 11/11; Rust -O dẫn 1,27x–38x.
- Cập nhật `docs/BENCHMARKS.md` mục đầu + README 11 micro-benchmark.

## 105. Phụ lục — `filter_map` cho list + stream (`ST-700`, `VD-752`)

- `list.filter_map(f)` và `stream.filter_map(f)` với `f: T -> U?`: bỏ `None`, giữ `Some`; list COW, stream lười (test `take(2)` không chạm phần tử panic).
- Contextual typing tham số lambda; tyck chối lambda 2 tham số/trả không `Option`; runtime phòng vệ.
- Test `stdlib_it/list_filter_map.rs` + `stream_filter_map.rs` 4 ca; `METHODS` 58→60; docs 61 phương thức.
- Cổng: `gate --fast` PASS; `vis-diff 100000` lech=0.

## 106. Phụ lục — `std.hash.crc32` (`ST-702`, `VD-753`)

- `hash.crc32(bytes) -> int`: CRC-32/ISO-HDLC IEEE; khớp Python `zlib.crc32`/Go `crc32.ChecksumIEEE`; `0..=4294967295`; không mật mã.
- Vector: `""` 0, `"123456789"` 3421780262, fox 1095738169, `"Tiếng Việt"` 1010232344; parity interp=VM.
- API-STD `399→400`, module `26→27`; `StdId::COUNT` 400; SPEC §8.3/COMPATIBILITY/CHANGELOG/docs cập nhật.
- Cổng: `gate --fast` PASS; `vis-diff 100000` lech=0.

## 107. Phụ lục — gợi ý `bytes` cho `hash.crc32` (`ST-703`, `VD-754`)

- `hash.crc32("x")` ⇒ VS0412 kèm `bytes.from_str(s)`; `hash.crc32([1,2])` ⇒ `bytes.from_list(xs)` (nêu `Result`).
- Test `stdlib_it/hash.rs` assert gợi ý; gate PASS, diff lech=0.
- Kiểm cấu trúc bổ sung: `cargo clippy --workspace --all-targets -- -D warnings` **0 warning**; `vis-dev rules` OK; `vis-dag-check` OK (24 crate/5 tầng).

## 108. Phụ lục — `vis watch` (`ST-704`, `VD-755`)

- `vis watch [--poll <ms>] [--once] <check|run|test> <tệp|thư-mục> [-- args…]`: polling metadata (mtime+len, đệ quy, bỏ target/.git/.vis/node_modules), debounce, chạy lại cùng binary `vis`; stderr cho watcher.
- `--once` trả mã thoát lệnh con; `--poll` mặc định 300 ms/tối thiểu 50; sửa race fingerprint trước lần chạy đầu.
- Test: 3 unit + 3 E2E (once ok/lỗi, `--` args, live A→B2); gate PASS, diff lech=0.

## 109. Phụ lục — `map.entries()` (`ST-705`, `VD-756`)

- `m.entries()` trả `list[tuple[K, V]]` theo **thứ tự chèn**, không đổi `m`; method-only (API-STD giữ 400/27).
- Tyck suy `K`/`V` (khoá `str` + `int`, giá trị `int`); runtime dùng chung mã hoá tuple `Value::list` như `list.enumerate` nên `for (k, v) in m.entries()` chạy cả interp lẫn VM.
- Test `stdlib_it/map_entries.rs` 4 ca: parity (thứ tự/rỗng), map gốc + khoá `int`, suy kiểu từng phần tử, chặn `entries(1)` và `[1].entries()`.
- Docs: `phuong-thuc-loi.md` 62 phương thức (map 7), `thu-vien-chuan.md` ví dụ + gợi ý thay `items`.

## 110. Phụ lục — `map.from_entries` (`ST-706`, `VD-757`)

- `map.from_entries(list[tuple[K, V]]) -> map[K, V]`: nghịch đảo `m.entries()`; khoá trùng **last-wins**, giữ vị trí chèn đầu; dựng O(n) qua `VisMap::from_pairs` (không COW lặp).
- Tyck: `hop_nhat` thêm nhánh `tuple` ở vị trí **tham số** (trước chỉ xử lý ở vị trí trả qua `thay_gen`) ⇒ suy `K`/`V`; `list[list[int]]` bị chối `cần tuple[K, V]`.
- Test `stdlib_it/map_entries.rs` 6 ca (4 entries + 2 from_entries); API-STD 400→401, 27 module.
- Docs: README/COMPATIBILITY/SPEC §8.3+§12/thu-vien-chuan 401 + `from_entries`; `phuong-thuc-loi` ghi nghịch đảo.
- FAQ câu 10 (duyệt map bằng `entries`, dựng map bằng `from_entries`, tránh COW O(n²)); doc-smoke **292 khối OK/2 skip**, docs-check **549 liên kết/104 tệp**.
- Đo release (`taskset -c 2`, 20.000 cặp, median 7 lần): `map.from_entries` **2 ms** so với vòng `m = m.insert(...)` **16 ms** (~8x); 2.000 cặp: 0 ms so với 1 ms.
- Thêm mục thực hành: `xu-ly-map-va-set` §1/§7 (`entries`/`from_entries`, last-wins, O(n)); `xu-ly-hieu-nang` §5 (method `insert` COW vs `from_entries` 2 ms/18 ms, phân biệt dạng hàm `map.insert` được VM tối ưu).
- Toàn workspace sau ST-706: `RUST_TEST_THREADS=4 cargo test --workspace` **4752 passed / 0 failed / 5 ignored**.
- `xu-ly-cong-thuc` thêm công thức 11–13: `entries`/`from_entries` + top-N, bytes/hex/SHA-256, stream lười `take`; doc-smoke **295 khối OK/2 skip**, docs-check **552 liên kết/104 tệp**.

## 111. Phụ lục — gợi ý API map mới + cố định harness HTTP/2 (`ST-707`, `VD-758`)

- DX: `m.items()` ⇒ gợi ý `m.entries()`; `xs.to_map()`/`toMap()` ⇒ `map.from_entries(xs)`; test `lang_it/st592_chan_doan` cập nhật + thêm ca.
- Harness `http2_it`: snapshot `hard_link` thay `rename` (không đè binary đang exec ⇒ hết `ETXTBSY`); soak chỉ assert fd/thread khi soak thật (`VS3_W2_SOAK_SECS >= 60`/`VS3_W2_SOAK_STRICT`), smoke 5 giây bỏ đếm toàn cục (tránh đỏ oan khi test song song).
- Bằng chứng: `h2_async_spike` 3× **15 pass/1 ignore**; `gate --fast` PASS; `vis-diff 100000` lech=0.

## 112. Phụ lục — `vis watch` chặn thư mục với `check`/`run` (`ST-708`, `VD-759`)

- `vis check`/`run` nhận tệp; trước đây `vis watch check <thư mục>` để lệnh con báo `VS0201 Is a directory`. Nay `parse` chặn sớm: exit 2 + câu "`check` cần tệp, không nhận thư mục … (dùng `test` cho thư mục)".
- `test` vẫn nhận thư mục; usage thêm dòng phân biệt; 4 E2E `cli_it/watch.rs`.
- Docs: SPEC §9.12, `cli.md` §2b, `xu-ly-du-an` §4.1, CHANGELOG; gate PASS, diff lech=0.

## 113. Phụ lục — benchmark `map_build` (`ST-709`, `VD-760`)

- Bài thứ 12 `test/bench/compare/map_build`: dựng 20.000 cặp bằng `map.from_entries` / `dict(pairs)` / `HashMap::from_iter`; chỉ đo thân dựng map.
- `runs=5`, `warmup=1`, `taskset -c 2`, HEAD `c136a8b2`: vis-vm **2 ms**, python **0,902 ms**, rust **0,623 ms** (vm/python 2,22x, vm/rust 3,21x). Bài bất lợi cho ViScript (Value 32 B + chỉ mục) — khoá hồi quy, không phải tuyên bố thắng.
- `bin/vis-bench-compare --self-test` **12 case × 5 engine PASS**; README/BENCHMARKS cập nhật bộ 12 bài.

## 114. Phụ lục — `vis repl :doc` + một nguồn `ten_ty` (`ST-710`, `VD-761`)

- `vis_hir::stdlib::ten_ty` là nguồn duy nhất in kiểu; test `api_dong_bang` bỏ bản sao `kieu_ty`, dùng hàm này (API-STD vẫn khớp).
- `stdlib::chu_ky` in chữ ký std/builtin/method; REPL thêm `:doc str.split`, `:doc map.entries`, help + test PTY (5/5).
- Docs: `cli.md` §6, `SPEC.md` §9.9, `thu-vien-chuan` §1, CHANGELOG; gate PASS, diff lech=0.

## 115. Phụ lục — `vis bundle` + `.visb` phase 1 (`ST-711`, `VD-762`)

- Container `VISB` v1 kind=1 (nguồn): magic/version/kind/main_rel/danh sách `(rel,text)`/sha256 toàn khối; `rel` theo `goc_khoa` (loader lộ `goc_khoa`), kèm `vis.lock` + `.vis/pkg/…` khi dùng gói.
- `vis bundle <entry> [-o ra.visb] [--force]` từ chối khi còn lỗi, đường dẫn nguy hiểm/trùng/tên Windows hoặc vượt trần; ghi qua tệp tạm + rename.
- `vis run x.visb` kiểm sha → giải nén tạm 0700 + sentinel `.git` → chạy lại binary `vis` với nguyên cờ/argv; chẩn đoán hiện `<gói>!<rel>`; exit theo con (128+sig).
- 5 unit + 7 E2E (kể cả `use pkg.*` với `vis.lock` v3 + `.vis/pkg` thật, và lock giả ở thư mục cha); gate PASS; `vis-diff 100000` lech=0; không thêm dependency/`unsafe`, API-STD vẫn 401/27.

## 116. Phụ lục — `vis bundle --verify` / `--list` (`ST-712`, `VD-763`)

- `--verify` giải mã + kiểm định dạng/sha256, in `OK — n tệp, byte, main=…`, exit 0; hỏng ⇒ exit 2.
- `--list` in `<rel>\t<số byte>` mỗi tệp ra stdout (thứ tự đã sắp khi đóng), tổng kết ra stderr; không đi với `-o`/`--force`.
- Dùng chung `GoiNguon::giai_ma` ⇒ mọi kiểm an toàn (đường dẫn/trần/UTF-8) áp y hệt lúc chạy; 8 E2E bundle; gate PASS, diff lech=0.
- `[ST-712b/c]` hardening: 4000 đột biến ngẫu nhiên (cắt cụt + sửa thân rồi tính lại sha) không panic; header bom `n_files=u32::MAX`/`len=u64::MAX` bị chặn trước cấp phát ⇒ 7 unit codec; E2E thêm cap[Dir] theo cwd (trap VS0604 ở cả nguồn/gói), chạy song song, tên tệp UTF-8, sai magic, `-o` trùng tệp đầu vào (không ghi đè nguồn) ⇒ **14 E2E** bundle.
