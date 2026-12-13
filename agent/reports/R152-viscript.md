<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R152 — Báo cáo ViScript (ST-783: đợt ổn định ngôn ngữ theo audit)

- **Round:** R152 (mở từ `VD-817`, nối R151)
- **HEAD:** không ghim cứng — xem `git rev-parse --short HEAD` (`VD-419` §2.3)
- **Ngày:** 2026-12-13
- **Phạm vi:** sửa các lỗi **ổn định ngôn ngữ** do 4 audit độc lập (2 cú pháp, 2 ngữ nghĩa/typeck/
  interp–VM) tìm ra; **không** thêm API, **không** đổi đặc tả/`VBC1`/`Value`, **không** tối ưu hiệu năng.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-STD = 417/27`;
  `API-CODES = 57`; 1 dependency ngoài (`regex-lite`); R8 = 37/40.

## 1. Audit đầu vào (subagent chỉ đọc, không sửa repo)

| Tệp | Trọng tâm | Kết quả dùng |
|---|---|---|
| `/tmp/opencode/langA_general.md` | cú pháp/`vis fmt` | `fmt` đổi `some/ok/err` ngoài pattern; record pattern hai `:`; nội suy trắng đầu; newtype làm kiểu; `50%` |
| `/tmp/opencode/langA_explore.md` | vòng quét corpus | `--normalize-space` tách `+=`; chú thích DEDENT/EOF; VM `TestRange` chỉ `int`; literal tràn/`percent` `_`; nội suy multi-dòng |
| `/tmp/opencode/langB_general.md` | interp vs VM/typeck | `Show` hàm `<fn tên>` vs `<fn>`; `char` nội suy; `cmd`-block check xanh; named arg builtin |
| `/tmp/opencode/langB_explore.md` | corpus + ngưỡng | `sort_by --desc` lệch; cờ trơn; pipeline gọi hàm; ghi OOB `VS0501` vs đọc `VS0503` |

## 2. Sửa trong lát này (`ST-783`)

### 2.1. Cú pháp / formatter
- `record_pat '{ name: n, .. }'`: `parse_pattern` ăn **một** `:` (SPEC.md §3.4); `name:: n` vẫn đỏ.
- `vis fmt`: chỉ viết hoa `some(`/`ok(`/`err(` trong **pattern** (VD-212) — `fn some`/`h.ok()` giữ nguyên.
- `--normalize-space`: không tách `+= -= *= /= //= %=` (hai token dính); `vis fmt --check --stat test vi-du`
  = **1135 tệp, 0 cần sửa**.
- Chú thích ở biên `DEDENT`/EOF: theo cột gốc + độ sâu token kế tiếp (không đẩy vào khối vừa đóng,
  không kéo chú thích cấp tệp vào thân hàm).
- Nội suy `{ a }` (kể cả `"""…{\n  1 + 2\n}…"""`): bỏ khoảng trắng đầu trước khi parse mảnh.
- `50%` (kể cả `print(50%)`) ⇒ `VS0202` + gợi ý `50pct`.

### 2.2. Ngữ nghĩa / hai engine
- `Show` hàm: `<fn>` ở **cả** interp và VM (VD-241 §7/8).
- Nội suy `char`: VM dùng `show_char` (`A'x'B`) như interp.
- Newtype trong suốt: `type Email(str)` dùng được làm kiểu tham số/biến/trường (trước đây `VS0303`).
- Range pattern `char/str/float/size/duration/percent`: VM dùng `cmp_value` như interp.
- Ghi chỉ số ngoài phạm vi: `VS0503` (cùng mã với đọc, R9) + độ dài.
- Literal tràn: `VS0501`/exit 101 ở VM như interp; `percent` có `_` (`1_0pct`) đọc được.
- `cmd`-block trong script: tyck báo `VS0301` (VS1) thay vì check xanh rồi interp/VM lỗi khác nhau.
- Đối số có tên của hàm dựng sẵn: interp đánh giá như VM; cờ trơn `--desc` = `true`; tên lạ bị
  `VS0301` tĩnh. `|> f(...)` báo `VS0401` (docs `xu-ly-ham.md` §7).

### 2.3. Nạp tệp
- `use .util` là đường dẫn **tương đối** (không thành `/util`); `./util.vis` vẫn là tệp.
- BOM UTF-8 đầu tệp được bỏ qua (không còn `VS0103`).

### 2.4. Lát nối `ST-784` (`VD-818`)
- Range **mở** `18..`: `TestRange` giữ định dạng, `u32::MAX` = sentinel “vô cực”; codegen/verifier/
  VM/interp xử lý đối xứng ⇒ `match 20: 18..` khớp ở **cả hai** engine.
- Lambda trả record `(x: int) -> {a: int} => {a: x}`: `at_lambda` quét type theo độ sâu ngoặc.
- Nội suy `{f(\"abc\")}` và `:` trong chuỗi: `split_spec`/`tach_spec` bỏ qua literal, lowerer giải
  mã escape của chuỗi ngoài trên mảnh.
- `bin/vis-bench`: cột `interp` truyền `--interp` thật (trước đây VM-vs-VM).

## 3. Bằng chứng

- `./vis-dev gate --fast`: **PASS** (check + L0; `vi-du-smoke 256/256`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `DIFF tong=100000 … lech=0` (93.640 ca chạy, 72,6 s).
- `vis fmt --check --stat test vi-du`: 1135 tệp, 0 cần sửa.
- `test/sem`: **550 ca** (500 `.vis` + 50 `.vish`; core **512**), thêm `ham/show-va-noi-suy` chạy
  **cả hai** engine (Show hàm, nội suy `char`, `{ a }`).
- Hồi quy mới: `syntax_it::regress::r02_record_pattern_mot_hai_cham`,
  `vis-fmt` unit (`normalize_space_giu_gan_ghep`, `chu_thich_sau_khoi_*`),
  `lang_it::{vd258_checker, vd260_rest_pattern, vd260_semantics3, p0_newtype}`,
  `cli_it::{fmt_doc_v13, crlf, bundle}`, cập nhật ca `cmd`-block/OOB ở `vis-conformance`,
  `vis-host-native` và các đếm `test/sem` (`sem.rs`, `diag_cmp.rs`, `vis_test.rs`, `roundtrip.rs`,
  `vs_interp.rs`, `fuzz_mutate.rs`).
- Không đổi: `API-STD 417/27`, `API-CODES 57`, `VBC1 VERSION 2`, `Value` 32 B, 0 dependency mới.

## 5. Cổng và kiểm chứng

- `./vis-dev gate --fast` **PASS** sau mỗi lát; `vis-state-check` OK.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` (93.640 ca chạy).
- `vis fmt --check --stat test vi-du`: 0 tệp cần sửa.
- Báo cáo JSON phủ **đủ** mọi hàng `agent/QUEUE.md` (1319 hàng; ST-783/784 DONE) theo
  `test/report/check_report.py`.

## 4. Chưa làm trong lát này (ghi nợ, không hạ chuẩn)

- Range **mở phía dưới** `..x` (văn phạm hiện chỉ có `lo..`), `p"…"` tài liệu nói có escape nhưng mã
  không — **chỉ Agent 0 sửa SPEC-lex/SPEC**.
- Nội suy chứa `}` **bên trong** chuỗi lồng (`{f("a}b")}`) vẫn cần scanner nội suy hiểu string;
  `{if …: …}` bị `tach_spec` cắt tại `:` của `if` (phần lớn ca đã có test).
- `spawn 1` (SPEC ghi `'spawn' postfix` nhưng parser đòi call), `..xs` varargs, `1.2_3`; generic bound
  `[T: Show]` được nhận rồi bỏ im lặng — ưu tiên thấp, ghi ở audit.

## 5. Cổng và kiểm chứng

- `./vis-dev gate --fast` **PASS** sau mỗi lát; `vis-state-check` OK.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: `lech=0` (93.640 ca chạy).
- `vis fmt --check --stat test vi-du`: 0 tệp cần sửa.
- Báo cáo JSON phủ **đủ** mọi hàng `agent/QUEUE.md` (1319 hàng; ST-783/784 DONE) theo
  `test/report/check_report.py`.

## 6. Kế tiếp

- Tiếp tục vá các mục audit còn lại (nội suy chứa `}` trong chuỗi, `..x`, generic bound, `spawn`)
  khi có bằng chứng hồi quy rõ; không đổi đặc tả nếu chưa có quyết định A0.
- Ưu tiên thư viện thường dùng + tài liệu sử dụng chi tiết sau khi danh sách lỗi ngôn ngữ cạn.
