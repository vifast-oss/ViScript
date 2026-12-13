<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R151 — Báo cáo ViScript (Pha A: vệ sinh kiến trúc · ratchet R1 · chống lệch số liệu)

- **Round:** R151 (mở khi bắt đầu **Pha A** theo `VD-764` / [`KE-HOACH-v0.5-v1.0.md`](../KE-HOACH-v0.5-v1.0.md))
- **HEAD:** không ghim cứng — xem `git rev-parse --short HEAD` (`VD-419` §2.3)
- **Ngày:** 2026-12-13
- **Phạm vi:** Pha A — A1 tách `tyck/hop.rs`; A2 ratchet R1-mềm; A3/A4 tách các tệp > 1.000 dòng;
  A5 `vis-state-check`; A6/A7 hardening script + dọn bảng fleet. **Không** mở tính năng mới, không
  đụng tag/release (`VD-600`/`VD-640`), không dựng lại GitHub Actions.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 401/27`; 1 dependency ngoài (`regex-lite`); R8 ≤ 40.

## 1. A1 — tách `crates/vis-types/src/tyck/hop.rs` (`ST-713`)

Mục tiêu: 1.499 dòng → các tệp **≤ 900** dòng, **chỉ di chuyển mã**, 0 đổi hành vi; số ca
`lang_it`/`types_it` giữ nguyên; `gate --fast` PASS + `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`.

Kết quả (1.499 → 4 tệp, tổng 1.521 dòng gồm header/mod):

| Tệp | Dòng | Nội dung |
|---|---:|---|
| `tyck/hop/mod.rs` | 77 | 3 hàm `truc_tiep_*` + `than_truc_tiep`, khai báo mod, re-export `la_kieu_khoa_hop_le` |
| `tyck/hop/hop_nhat.rs` | 489 | `hop_nhat`/`hop_nhat_loi`, `co_show`/`co_impl_trait`/`thoa_dyn_trait`, `dyn_upcast_ok*`, `chua_error*`, `same*`, `chuan`, `generic_family` |
| `tyck/hop/coerce.rs` | 623 | `coerce`/`coerce_cond`/`coerce_e*`/`coerce_cuoi*`, `kiem_kieu_cuoi`, `trich_dest`, `coerce_lit`, `chan_doan_khoa_neu_chua_co` |
| `tyck/hop/resolve.rs` | 332 | `resolve_ann`/`resolve_named`/`resolve_cap`, `dang_ky_sig_phuong_thuc` |

- Chỉ di chuyển mã; **0 đổi** biểu thức/điều kiện/thứ tự chẩn đoán.
- 12 helper trước đây `fn` (private trong một module) nay `pub(super)` để 3 nhóm gọi chéo — vẫn
  **nội bộ** `tyck::hop`, không mở API crate.
- `lang_it` **701 passed**, `types_it` **225 passed** (không đổi số ca).

## 2. A2 — ratchet R1-mềm trong `vis-dev rules` (`ST-714`)

Mục tiêu: tệp `src/` > 1.000 dòng ⇒ đỏ, trừ allowlist ghi **trần dòng hiện tại** (chỉ giảm);
ca âm trong `test/fixtures/run_fixtures.sh`.

Kết quả:

- Thêm `rule_r1_ratchet` (**chỉ** `crates/*/src/**/*.rs`; prune `target/`; bash 3.2, không `declare -A`)
  gọi sau R10 trong `run_rules`; R1 cứng 1.500 giữ nguyên.
- Allowlist [`test/gate/r1-tran-src.txt`](../../test/gate/r1-tran-src.txt) + sidecar `.license`:
  header `đóng băng 8 mục`, mỗi dòng `<path>\t<trần>`; trần = **đúng** `wc -l`.
- Bất biến máy kiểm: thiếu allowlist/trần lệch thực tế/mục thừa/header lệch/ngoài allowlist ⇒ đỏ;
  **tăng trần bị chặn** bằng so với bản ở `HEAD` (hoặc `VIS_R1_BASE`), mục mới > 1.000 ⇒ đỏ.
- Fixtures: 6 ca mới (thiếu allowlist, ngoài allowlist, tăng trần, mục thừa, header lệch, đúng trần xanh);
  `test/fixtures/run_fixtures.sh` **PASS** (30 ca).

## 3. A3 — tách `vm/tests.rs` + `fast_code.rs` (`ST-715a/b`)

Mục tiêu: không tệp `crates/*/src/**/*.rs` nào > 1.000 dòng; **chỉ di chuyển mã**, 0 đổi hành vi.

Kết quả:

- `vm/tests.rs` 1.449 → `vm/tests/` 9 tệp: `mod.rs` 13, `common.rs` 79, `khung.rs` 161,
  `vong_lap.rs` 250, `ghi_tai_cho.rs` 80, `fastop_so_hoc.rs` 225, `fastop_ds.rs` 178,
  `fastop_map.rs` 91, `fastop_khac.rs` 368 (max **368**). Giữ nguyên path `vis_vm::vm::tests`;
  `pub(crate) use common::{f, vm_with_funcs}` để `tests_fastops.rs` cũ không đổi.
  `super::fast_code::*`/`super::fast_exec::*` → `crate::vm::…` vì tầng module sâu thêm 1.
- `fast_code.rs` 1.375 → **318** + `fast_code/{mau_vong_lap.rs 400, mau_map_tail.rs 98,
  mau_ds_so_hoc.rs 635}`. Ba `macro_rules!` (`#[macro_use]`) chứa **nguyên văn** 16 khối mẫu
  theo đúng thứ tự ưu tiên; ngữ cảnh (`ops, pc, n, code, decoded, bw, in_edges,
  no_inner_target, m`) truyền qua **tham số macro** (macro_rules! hygienic với biến cục bộ)
  nên mã sau khai triển **y hệt** bản gốc — kiểm bằng so token: 17.429 token khớp (khác duy nhất
  1 dấu phẩy cuối tuple do `rustfmt`).
- `allowlist R1-mềm`: 8 → 6 mục (xoá `vm/tests.rs`, `vm/fast_code.rs`).
- 43 lib test `vis-vm` xanh; `cargo test --workspace` **4776/0/5**; `vis-diff 100000` **lech=0**.
- **`fast_exec.rs` — thử tách, ĐO RỒI HOÀN NGUYÊN**: hai thiết kế (a) hàm trợ giúp
  `Option<usize>` trong `fast_exec/{map_ds,map_get}.rs`, (b) `include!` nguyên khối `match`
  (`fast_exec/match_fastop.rs`, token **y hệt** 15.420 ký tự) đều cho `.text` **cùng kích thước**
  nhưng binary khác (build tất định — rebuild ra cùng md5) và **fib_iter chậm +2,4…+3,3%**
  (6 vòng xen kẽ, 31–41 mẫu/lượt; `map_lookup` +1,3%, `fib_rec` −0,4%, `map_build` 0%).
  Theo bất biến A/B ≤ 2% của `VD-764` ⇒ **revert**, `fast_exec.rs` giữ 1.130 dòng trong allowlist
  (ratchet chặn phình; lát tách sâu cần refactor có đo lại riêng).

## 4. A4 — tách tệp `vis-types` / `vis-cli` > 1.000 dòng (`ST-716`)

Mục tiêu: đưa 5 tệp còn lại xuống ≤ 1.000 dòng, chỉ di chuyển mã, giữ số ca test.

- `lower/expr/goi.rs` 1.329 → **921** + `goi/inst.rs` **417**: nhóm instantiation record/enum
  (`suy_inst_rec_tu_truong` … `enum_inst_theo`) + `maybe_enum_lit` (nay `pub(crate)` vì
  `expr.rs` gọi từ tầng `goi::inst`). Các hàm còn lại giữ `pub(super)`; 0 đổi thân hàm.
- `types_it` **225 passed**; `gate --fast` PASS; `vis-diff 100000` **lech=0**.

- `tyck/mod.rs` 1.180 → **746** + `tyck/stmt.rs` **443** (`than_value`/`kiem_stmt`/`kiem_than_bo`);
  `impl<'a> Checker<'a>`, 0 nới visibility (`pub(crate)` sẵn).
- `tyck/expr/phu.rs` 1.040 → **698** + `phu/provenance.rs` **351**: chọn **tệp anh em** nên
  `super::super::Checker` giữ nguyên độ sâu, **0 dòng thân hàm** phải sửa; bỏ import `HExpr/HCond/HStmt`
  còn thừa ở `phu.rs`.
- `lower/expr.rs` 1.059 → **988** + `expr/tien_ich.rs` **80** (`first_known`, `giai_escape`,
  `tach_spec`, `bo_opt`); `pub(super) use tien_ich::*;` để `chuoi.rs`/`goi/*` giữ `super::*`.
- `cli/run_cmd.rs` 1.020 → **851** + `run_cmd/co.rs` **271**: `doc_co` + struct `Co` (24 trường),
  mọi `return ExitCode::from(2)`/`usage_run()` thành `Err(...)`; giữ **nguyên** thứ tự parse,
  `.visb` chạy trước `VIS_WORKERS`/kiểm mâu thuẫn (hành vi cũ).
- Allowlist R1-mềm **5 → 1 mục** (chỉ còn `fast_exec.rs` 1.130, hoãn theo A/B > 2%).
- `types_it` **225**, `lang_it` **701**, `cli_it` **608** giữ nguyên; gate PASS; `vis-diff` lech=0.

## 5. A5 — `vis-state-check` (R11) + dọn số liệu (`ST-717`)

Mục tiêu: một con số sai trong sổ điều khiển ⇒ cổng đỏ; dọn toàn bộ lệch hiện có.

- [`bin/vis-state-check`](../../bin/vis-state-check) (python3 stdlib, `--root`/`--quiet`):
  tính **số sống** từ `agent/API-STD.txt` (hàm + module), `agent/API-CODES.txt`,
  `agent/QUEUE.md` (hàng `| ST-`/`| KT-`, ST lớn nhất), `crates/*/tests` (R8),
  `crates/*/src/**/*.rs` (tệp lớn nhất + số tệp > 1.000).
- Neo theo **dòng chuẩn** (`# Trạng thái hiện hành`, `**Kiến trúc & Chất lượng kho**`,
  `3. [reports/]`, `> **Chế độ hiện hành`, `- **Bất biến**`); thiếu dòng/mẫu ⇒ **đỏ fail-closed**;
  cây tạm không có sổ ⇒ bỏ qua (fixtures cũ giữ xanh).
- Tích hợp **R11** trong `vis-dev rules` (sau R1-mềm); `rules --root` là cửa vào fixtures.
- Fixtures 31..34: sổ khớp ⇒ xanh; ghi sai 1 số ⇒ đỏ; thiếu dòng chuẩn ⇒ đỏ; nguồn sống đổi ⇒ đỏ;
  **34/34 PASS**.
- Dọn 12 số lệch: `ACTIVE` 1252→1255/`ST-716`, API-STD 399→401, max `src/` 1465→**1130**
  (`fast_exec`), API 386→401; `STATE` 1252→1255/ST-716 + báo cáo R151; `ROADMAP` API-STD
  `340/26`→`401/27`, `2 tệp >1.000`→`1 tệp` + `fast_exec` 1130, `PHIEN_BAN` thêm `-unk1`;
  `COMPATIBILITY` hàng `v0.4.0` 401→**318/26** (bỏ `std.hash`), ghi rõ `main` 401.
- `gate --fast` PASS (4776/0/5); `vis-diff 100000` **lech=0**.

## 6. A7 — tối gọn `ACTIVE.md` (`ST-718`)

- Chuyển nguyên văn bảng fleet §0.1 (2026-12-10..13) sang
  [`agent/archive/state/ACTIVE-fleet-2026-12-13.md`](../../agent/archive/state/ACTIVE-fleet-2026-12-13.md),
  `agent/archive/INDEX.md` thêm hàng 70; ACTIVE 62 → **58 dòng** (≤ 100).
- Ghi chú fleet tạm dừng (`iceman` 429) giữ 1 dòng + liên kết archive.
- `vis-docs-check`: **566 liên kết / 105 tệp**, OK; `rules` OK (R11 khớp số liệu).

## 7. A6 P0 — chặn xanh giả khi công cụ hỏng (`ST-719`)

Đợt 3 của bin-hardening (`VD-586`/`VD-587`), phần P0:

| Sửa | Trước | Sau | Ca |
|---|---|---|---|
| `vis-dev` R6 | chỉ `rc == 2` mới đỏ; awk chết `rc=1` ⇒ "không có vi phạm" | `rc ≠ 0` ⇒ đỏ kèm `R6: awk hỏng` | 35 |
| `vis-dev` R1 | `wc` trả rỗng mã 0 ⇒ so `-gt` với chuỗi rỗng | numeric-guard cả nhánh gom lẫn từng tệp | 36 |
| `vis-dev` R9 | `sed` hỏng ⇒ pipe rỗng ⇒ "không khớp openat2" | `sed` lỗi ⇒ đỏ `sed lỗi` | 37 |
| `vis-host-suite` | `so_ok` rỗng ⇒ `-ne` lỗi rồi rơi nhánh POSIX exit 0 | không đếm được ⇒ FAIL | 38 |
| `vis-gate-windows` | `local_head` rỗng ⇒ in "HEAD khớp " rồi chạy | `exit 3` BLOCKED-ENV | 39 |

- Fixtures `35..39` (stub chọn-lọc `awk`/`wc`/`sed`/`grep`/`git`), tổng **39/39 PASS**.
- **Chưa làm (P1, ghi nợ)**: `vis-targets` sort/python guard + `-e` có kiểm soát, `vis-soak` tee,
  `vis-jobs` đếm rỗng, `vis-gc-targets` grep rc2 (nguy cơ xoá `target/` đang build) — cần stub
  `cargo`/`ps`/`df` đắt hơn; để lát A6b.
- `gate --fast` PASS **4776/0/5**.

## 8. Tài liệu — trả lời "mã lỗi cấu hình được ngôn ngữ lỗi?"

- [`docs/xu-ly-loi.md`](../../docs/xu-ly-loi.md) §8 mới: **mã ổn định, câu chữ đổi theo ngôn ngữ**;
  chẩn đoán biên dịch dùng `vis explain --lang` (sổ mã vi/en/ja), lỗi chương trình thì giữ mã
  nghiệp vụ + dịch `Error.message`; kèm ví dụ `Error(message: ...)` cho en/ja/vi.
- [`docs/faq.md`](../../docs/faq.md) #9: khuyến nghị không mở `VIS_LANG` cho runtime trước Pha 1
  (chẩn đoán có cấu trúc) — dẫn [`chan-doan-da-ngu.md`](../../docs/chan-doan-da-ngu.md).

- **P1 làm tiếp (`ST-720`)**: `vis-jobs` đếm rỗng ⇒ `exit 3` (trước in bảng rỗng exit 0);
  `vis-targets` `sort` hỏng ⇒ `exit 2` "sort hỏng" (trước báo thiếu crate oan); fixtures 40/41.
  Còn **chưa làm**: `vis-soak` tee, `vis-gc-targets` grep rc2 + `/proc/*/environ` (nguy cơ xoá
  `target/` đang build) — cần stub `ps`/`df`/`tee` và dựng worktree giả, để lát A6c.
- **Tài liệu**: [`docs/xu-ly-cau-hinh.md`](../../docs/xu-ly-cau-hinh.md) §6.1 minh hoạ **mã lỗi
  cấu hình ổn định** + `thong_diep(ma, ngon_ngu)` cho vi/en/ja; `doc-examples` 31 khối OK.

- **`vis-gc-targets` (`ST-721`)**: `grep -F` hỏng (rc 2) từng bị coi là "không khớp" ⇒ có thể
  xoá `target/` đang build; nay tách 2 bước, rc 2 ⇒ `exit 3` "grep lỗi". Fixture 42 (worktree giả
  + stub `git`/`ps`/`grep`). Còn `vis-soak` tee (P1) chờ.
- **`vis-soak` (`ST-722`)**: `tee -a` hỏng từng mất bằng chứng lặng lẽ (dashboard đọc log);
  `ghi_log()` bắt lỗi ⇒ `exit 2`; fixture 43 (LOG là thư mục ⇒ tee lỗi). **Pha A DONE (A1–A7)**.
## 9. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` | **PASS** (fmt + clippy + R1..R4 + self-test + build + doc-examples + smoke 180/180) — workspace **4776/0/5** |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **lech=0** (100000 ca; 93640 chạy; 70,0 s) |
| Số ca `lang_it` / `types_it` | **701 / 225** passed, 0 failed |

## 10. Đề xuất Pha B (chờ Agent 0)

- [`docs/adr/ADR-015-csprng-crypto-random.md`](../../docs/adr/ADR-015-csprng-crypto-random.md) —
  `crypto.random_bytes/random_token/uuid_v4`: PA-A `/dev/urandom` (0 dep, Windows/WASI `VS0604`),
  `API-STD 401 → 404`, kèm kế hoạch test/ca âm.
- [`docs/adr/ADR-016-proc-pid-exit.md`](../../docs/adr/ADR-016-proc-pid-exit.md) —
  `proc.pid() -> int`, `proc.exit(int) -> ()`: PA-A thêm `Host::exit_now` mặc định (0 đụng 295 điểm
  `Abort::`), `API-STD 401 → 403`, exit code 0..=255, `vis test` con process.
- [`docs/adr/ADR-017-time-civil-no-tzdb.md`](../../docs/adr/ADR-017-time-civil-no-tzdb.md) —
  `time.weekday(int) -> int`, `time.add_days(int, int) -> Result[int, Error]`,
  `time.parts(int) -> Result[map[str, int], Error]` (thêm 1 biến thể `Ty::ResultMapStrIntErr`);
  `API-STD 401 → 404`; không tzdb/không kiểu `datetime`.
- [`docs/adr/ADR-018-http-serve.md`](../../docs/adr/ADR-018-http-serve.md) —
  `http.serve`/`http.serve_once` + `HttpReq`; HTTP/1.1 một yêu cầu/kết nối, trần header 64 KiB,
  body 8 MiB, timeout 5 s, chống smuggling CL+TE, handler trap ⇒ 500; PA-A tuần tự (PA-B pool hoãn);
  `API-STD 401 → 404`; thêm 2 biến thể `Ty`.
- Cả bốn **chưa sửa code/API**; `API-STD.txt` chỉ Agent 0 sinh lại sau khi duyệt (`VD-129`).
- **Ví dụ chạy được**: [`vi-du/loi-da-ngu.vis`](../../vi-du/loi-da-ngu.vis) — mã ổn định + câu
  vi/en/ja + `Error.message`; 5 ca × 2 engine. [`vi-du/http-server-thu-cong.vis`](../../vi-du/http-server-thu-cong.vis)
  — HTTP/1.1 một yêu cầu bằng `std.net` (listen/accept/read/write, tự parse dòng đầu, tự tính
  `Content-Length`); 3 ca × 2 engine. Tổng smoke **196/196 PASS**.
- **Phủ tài liệu API**: rà `agent/API-STD.txt` với `docs/**/*.md` — trước lát này **71/401**
  tên hàm không xuất hiện; đã bổ sung bảng ngữ nghĩa cho `str.*` (vị từ/trim/rsplit),
  `list.*`/`map.filter`, `json.as_*`/`pointer_*`, `path.*`/`fs.is_symlink`/`read_link`,
  `env.*`/`io.eprintln`, `math.*`, 9 hàm metadata `sqlite.*`, `http.*_timeout`/`patch`,
  `net.connect_timeout`, `crypto.sha512_bytes`, `rand.bool/float`, `semver.is_valid`.
  Bây giờ **401/401** tên hàm có mặt trong `docs/` (0 thiếu).

## 11. Pha B — B5a: completion phương thức lõi (ST-727)

- `crates/vis-lsp/src/features/goi_y.rs`: `goi_y_phuong_loi` gộp hai nguồn — `FUNCS` (sugar
  `std.<module>.*`) và `builtin_method::METHODS` (phương thức lõi **không** có hàm std tương ứng),
  khử trùng theo label, giữ detail `FUNCS` khi cả hai có. Trước lát này chỉ `set`/`stream` được ghép,
  nên `xs.` thiếu `get`/`push`, `m.` thiếu `entries`, `s.` thiếu `len`.
- Test: cập nhật ca 10 (`completion_them_phuong_thuc_loi`) + 2 ca mới (list có `get`/`push`,
  map có `entries`; `is_empty` không trùng). `cargo test -p vis-lsp`: **185 PASS**.
- Không đụng compiler/runtime/VM, không đổi `API-STD`/`VBC1`/`Value`; `vis-diff` không bắt buộc.
- Phần còn lại của B5 (quick-fix `cap[...]`, gợi ý chẩn đoán có cấu trúc) **chưa làm**.

## 12. Ví dụ bổ sung cho module chưa có mẫu (ST-00)

- [`vi-du/sqlite-metadata.vis`](../../vi-du/sqlite-metadata.vis): `open_with(":memory:", true, 1000)`,
  tạo bảng + index, rồi in `tables`, `primary_keys`, `index_columns`, `explain`,
  `schema_version`, `user_version`, `application_id`, `data_version`, `database_list`.
- [`vi-du/hash-crc32.vis`](../../vi-du/hash-crc32.vis): `hash.crc32` (ISO-HDLC) khớp
  `zlib.crc32` (`"123456789"` ⇒ `3421780262`), dùng làm cache key.
- [`vi-du/ini-cau-hinh.vis`](../../vi-du/ini-cau-hinh.vis): `ini.parse` phẳng `section.key`,
  last-wins, `ini.encode` (khoá không section lên đầu).
- [`vi-du/proc-chay.vis`](../../vi-du/proc-chay.vis): `proc.run` + `proc.run_with` (cwd/env),
  exit ≠ 0 vẫn `Ok` (`code=7, ok=false`); chạy `--no-strict-caps` vì cần `cap[Proc]`.
- [`vi-du/regex-thuc-te.vis`](../../vi-du/regex-thuc-te.vis): `is_match/find/find_all/captures/
  captures_all/group/replace_first/replace_all/split/escape/is_valid`.
- [`vi-du/crypto-hmac.vis`](../../vi-du/crypto-hmac.vis): SHA-256 rỗng, HMAC-SHA256
  `f7bc83f4…` đúng RFC, `ct_eq`, hex round-trip, `sha{256,512}_bytes`.
- [`vi-du/rand-mo-phong.vis`](../../vi-du/rand-mo-phong.vis): `seeded` + int/float/bool/bytes/
  choice/shuffle/uuid (PRNG, cảnh báo không CSPRNG).
- [`vi-du/env-moi-truong.vis`](../../vi-du/env-moi-truong.vis): `os/arch`, home/temp,
  `get/get_or/has/require`, `vars`, `parse` dotenv.
- [`vi-du/math-bo-sung.vis`](../../vi-du/math-bo-sung.vis): `abs_int/atan2/ceil/trunc/round/
  hypot/ln/log2/log10/pi/is_inf`.
- Ba module trước đây không có mẫu nào (`hash`, `ini`, `proc`) nay đã có; smoke tăng
  **196 → 250 ca** (mục tiêu ban đầu 7 ca, sau bổ sung tiếp 5 ví dụ), tất cả **250/250 PASS**;
  mục lục `vi-du/README.md` và link từ `thu-vien-chuan` đã cập nhật.

## 13. Pha B — B5b: quick-fix `cap[...]` cho `main` (ST-728)

- `crates/vis-lsp/src/features/code_action.rs`: khi thân `main` gọi `fs.*`/`net.*`/`proc.*`,
  quick-fix thêm **một lần** các cap còn thiếu vào chữ ký: `cap[Dir] @ p"."`,
  `cap[Net] @ "localhost"`, `cap[Proc]` (tên `dir`/`net_cap`/`proc_cap`, tự tránh trùng).
- Chỉ quét **thân `main`** (hàm phụ không kéo cap vào main); bỏ `obj.fs.read` và module chưa
  `use` (khi đó quick-fix `use std.*` mới đúng); đã khai đủ cap ⇒ không sinh action trùng.
- 4 ca LSP mới (Proc, Dir+Net gộp, không trùng, chỉ thân main) đều áp edit rồi `vis check` xanh;
  `cargo test -p vis-lsp`: **189 PASS**.
- Không đụng `API-STD`/compiler/runtime/VM; phần còn lại của B5 (gợi ý chẩn đoán có cấu trúc)
  **chưa làm**.

## 14. Pha B — B5c: gợi ý sửa có cấu trúc → quick-fix (ST-729)

- `vis_syntax::Diagnostic` thêm `suggestion: Option<Box<Suggestion>>` (`title`, `span`,
  `replacement`); `HExpr::Field` thêm `name_span` để trỏ **đúng tên** phương thức.
- Tyck gắn gợi ý cho 2 chẩn đoán phổ biến: `set.contains` → `has`; `map.get(k, mặc_định)`
  (2 đối số) → `get_or`. Span là tên phương thức, **không** phải cả lời gọi.
- LSP `quickfix_goi_y` đổi gợi ý thành `TextEdit` (kind `quickfix`, title từ máy kiểm);
  2 ca mới áp edit rồi `vis check` xanh (`s.has(1)`, `m.get_or("a", 0)`).
- `cargo test -p vis-lsp`: **191 PASS**; gate PASS **4783** test; không đổi `API-STD`/`API-CODES`.
- Các chẩn đoán khác mới có câu gợi ý dạng chữ (chưa có `Suggestion`) — mở rộng dần ở lát sau.

## 15. B5c mở rộng: gợi ý trường `map`/`str` (ST-730)

- `kiem_field` nhận thêm `name_span`; `goi_y_map_sua` trả thay thế một-span an toàn:
  `length/size/count/len` → `len()`, `isEmpty` → `is_empty()`, `strip` → `trim()`,
  `trimStart/stripStart/lstrip` → `trim_start()`, `trimEnd/stripEnd/rstrip` → `trim_end()`,
  `toUpperCase` → `upper()`, `toLowerCase` → `lower()`.
- Chỉ gợi ý khi tên có thay thế chắc chắn; các ca cần thêm đối số (`containsKey`, `put`, …)
  vẫn chỉ có câu chữ.
- 2 ca LSP mới (`m.length`, `s.isEmpty`) áp edit rồi `vis check` xanh; `vis-lsp` **193 PASS**;
  gate PASS **4785**.

## 16. Pha B — B2/B3/B4: CSPRNG, `proc.pid/exit`, thời gian dân dụng (ST-731)

- **`VD-765`** (chủ dự án uỷ quyền xử lý như Agent 0): duyệt **PA-A** cho `ADR-015` (CSPRNG),
  `ADR-016` (`proc.pid/exit`), `ADR-017` (thời gian dân dụng); `ADR-018` (`http.serve`) duyệt
  nhưng **triển khai sau**.
- `crypto.random_bytes(n)` → `Result[bytes, Error]` đọc `/dev/urandom` (0 dep, 0 `unsafe`),
  `n` trong `1..=65536`; `crypto.random_token(n)` base64url **không padding**; `crypto.uuid_v4()`
  đặt đủ bit version/variant. Nền không Unix ⇒ trap `VS0604`.
- `proc.pid()` → `int` (WASI `0`); `proc.exit(code)` kiểu trả **`never`**, xả stdout đã đệm rồi
  `process::exit`, mã `0..=255` (ngoài miền trap `VS0501`). `Host::exit_now` có mặc định để host
  nhúng (LSP) override.
- `time.weekday(ms)` (0 = thứ Hai), `time.add_days(ms, n)` (`checked_*`, dải `0000..=9999`),
  `time.parts(ms)` (`Result[map[str, int], Error]`, 8 khoá) — thuần UTC, thêm biến thể
  `Ty::ResultMapStrIntErr`.
- **Bằng chứng**: 5 ca `test/std` (80 → **85**) chạy cả hai engine; 1 ca CLI `proc.exit`/`pid`
  hai engine (thoát 7, stdout xả đúng, 256 ⇒ `VS0501`); `host_parity` 95 → **98** hàm host;
  `vi-du/crypto-ngau-nhien.vis` + 6 case smoke (**256/256**); docs 4 trang cập nhật.
- **Cổng**: `gate --fast` PASS **4789** test; `vis-diff 100000` **lech=0**; `API-STD` `401 → 409`,
  module giữ **27**; `API-CODES` không đổi; ADR-015..018 chuyển `ACCEPTED`.
- **Sự cố cổng (ghi lại)**: lần 1 đỏ `host_parity` (bảng 95 thiếu 3 hàm `time`), lần 2 đỏ
  `StdId::COUNT` 401, lần 3 đỏ `FUNCS.len()` 401 + `proc.exit` trả `unit`; đã sửa đúng chỗ
  (không nới test) rồi xanh.

## 17. Pha B — B1: server HTTP/1.1 `http.serve`/`serve_once`/`resp` (ST-732)

- **`VD-766`**: triển khai `ADR-018` PA-A. Parse + dựng đáp thuần byte trong
  `crates/vis-http/src/server.rs` (unit test 6 ca); vòng lặp I/O trong
  `vis-runtime/src/stdlib/http_server.rs` qua `NetHost` + `Host::call`.
- 3 hàm: `http.serve` (vô hạn), `http.serve_once` (một kết nối), `http.resp(status, headers, body)`
  — hàm thứ ba cần vì map literal ViScript **đồng nhất kiểu**, không dựng trực tiếp được map trộn
  `int`/map/str. `Ty::HttpReq`, `Ty::FnHttpReqResp` thêm vào bảng kiểu.
- Trần fail-closed: header 64 KiB/431, body 8 MiB/413, 100 header/431, đọc 5 s/408, CL+TE/400,
  chunked/501; một kết nối một yêu cầu; handler trap ⇒ stderr + 500 rồi tiếp tục; bỏ
  `Content-Length`/`Transfer-Encoding` do handler đặt và tự tính lại. `cap[Net]` ⇒ `VS0604`.
- **Bằng chứng**: 4 ca E2E loopback (`serve_once` parity interp ≡ VM + percent-decode; trap ⇒ 500
  rồi 200; 4 lỗi giao thức rồi vẫn 200; thiếu cap `VS0604` hai engine); `vi-du/http-server.vis`
  chạy thật với `curl`; docs `xu-ly-http.md` §8 + `thu-vien-chuan.md`.
- **Cổng**: `gate --fast` PASS **4799** test, smoke **256/256**; `vis-diff 100000` `lech=0`;
  `API-STD` `409 → 412`, module 27;
  `API-CODES` không đổi; 0 dep/0 `unsafe`.

## 18. Pha B — B6: template `cli`/`http`/`etl` cho `vis new` (ST-733)

- `VD-767`: thêm 3 template cạnh `bin`/`lib`, mỗi khung sinh `main.vis` chạy được + `test/sem/smoke.vis`
  (nên `vis check`/`vis test` xanh ngay).
- `cli`: `std.args` + `std.json`, `--ten`/`--lan`, `main -> int`; `http`: `http.serve_once` +
  `http.resp`, cổng lấy từ `argv[0]` (mặc định 8080), `/health` trả JSON; `etl`: `io.read_stdin` +
  `str.lines`/`parse_int_or`, in dòng/tổng/trung bình.
- **Bằng chứng**: 3 ca `cli_it` mới chạy thật — cli in `Chào Minh!` ×2, etl `1 2 3` ⇒ `tổng: 6`,
  http phục vụ `/health` 200 JSON rồi thoát 0; `st303_cli_dev` **7/7 PASS**; template lạ vẫn exit 2.
- Không đổi `API-STD`/`API-CODES`/`VBC1`/`Value`; docs `cli.md` + `xu-ly-du-an.md`.
- **Cổng**: `gate --fast` PASS **4802**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 19. Pha B bổ sung — `time.parse_with` nghịch đảo `time.format` (ST-734)

- `VD-768`: thêm `time.parse_with(s, fmt) -> Result[int, Error]`. Mỗi specifier đọc đúng số chữ số
  `format` in ra (`%Y` 4; `%m/%d/%H/%M/%S` 2; `%f` 3; `%%`), ký tự khác khớp từng ký tự, phải dùng
  hết chuỗi; thiếu/thừa/ngoài biên ⇒ `Err` dữ liệu; UTC, dải `0000..=9999`.
- 6 ca `test/std/time_parse_with` (đúng, không giờ ⇒ 00:00, `%%` sai, 30-02, thừa ký tự) chạy cả
  hai engine; `host_parity` 101 → **102**; docs `xu-ly-thoi-gian.md` §2 + `thu-vien-chuan.md`.
- `API-STD` `412 → 413`, module 27; `API-CODES` không đổi.
- **Cổng**: `gate --fast` PASS **4802**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 20. `vis doc --format html` — tài liệu tự chứa từ chú thích `##` (ST-735)

- `VD-769`: thêm `--format html` cho tệp đơn và thư mục; escape `& < > " '`, mục lục anchor,
  liên kết `use ./` nội bộ trỏ anchor, CSS inline **tự chứa**, không JS/asset ngoài.
- `--public-only` áp cho cả `md`/`json`/`html`; đầu ra `md`/`json` giữ nguyên byte.
- 1 ca `cli_it` mới: doctype/charset, anchor `#util-vis`, escape `Tiện ích <&>`,
  `pub fn cong(a: int) -> int:` thành `-&gt;`, không chèn `<script>`, public-only ẩn hàm nội bộ.
- Docs `cli.md` + `xu-ly-du-an.md`; không đổi `API-STD`/`API-CODES`/`VBC1`/`Value`.
- **Cổng**: `gate --fast` PASS **4803**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 21. `vis doc --format html --out` — bộ trang tĩnh (ST-736)

- `VD-770`: `--out <thư-mục>` chỉ với `--format html`; ghi `index.html` + `<slug>.html` mỗi tệp,
  liên kết tương đối, mỗi trang có `← Mục lục`, chạy lại **ghi đè**; tệp đơn ghi `index.html`;
  cặp `json`/`md` + `--out` ⇒ exit 2.
- 1 ca `cli_it` mới: index link 2 tệp, escape, quay lại mục lục, ghi đè, từ chối cặp sai, tệp đơn.
- Docs `cli.md` + `xu-ly-du-an.md`; `md`/`json` giữ byte; không đổi API.
- **Cổng**: `gate --fast` PASS **4804**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 22. `vis doc --std` — tra cứu 413 hàm sinh từ `FUNCS` (ST-737)

- `VD-771`: `--std` (không nhận `<path>`) sinh danh sách từ `vis_hir::stdlib::FUNCS` + `chu_ky`,
  nhóm theo `MODULES` (27), sắp tên trong module; `md`/`json`/`html`; `--out` chỉ với `html`.
- 1 ca `cli_it` mới: md `## std.str` + `str.trim(str) -> str`; json `"modules"` +
  `"name":"str.trim"`; html escape `-&gt;`; `--out` ghi `index.html`; `--std` + path exit 2.
- Docs `cli.md` + `thu-vien-chuan.md`; không đổi `API-STD`/`API-CODES`/`VBC1`/`Value`.
- **Cổng**: `gate --fast` PASS **4805**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 23. Tài liệu triển khai webhook + ví dụ nhiều tuyến (ST-738)

- `VD-772`: `docs/xu-ly-http.md` §8.2 — Caddy/nginx TLS + `client_max_body_size 8m`, systemd
  hardening (`NoNewPrivileges`, `ProtectSystem=strict`, `ReadWritePaths`), log `journalctl`,
  dừng SIGTERM (chưa shutdown mềm), healthcheck, cảnh báo không mở cổng trực tiếp.
- `vi-du/webhook-don-gian.vis`: `GET /health` → JSON, `POST /echo` → body, còn lại 404.
- `vis check` xanh; `curl /health` 200 JSON, `POST /echo` 200 `xin chào`; ví dụ **không** vào smoke
  vì `serve` chặn (đã ghi lý do trong tệp). Không đổi API.
- **Cổng**: `gate --fast` PASS **4805**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 24. Hướng dẫn đầu-cuối webhook JSON + timestamp (ST-739)

- `VD-773`: `docs/huong-dan-webhook.md` nối `vis new --template http` → handler `/health` +
  `/hook` (JSON, `ts` UTC qua `time.parse_with`) → 4 lệnh `curl` (200/400/400) → test CI →
  `vis doc . --format html --out site/` + `vis doc --std --out api/` → link triển khai §8.2.
- Code block trong bài đã `vis check` xanh; chạy thật `POST /hook` trả
  `{"ok": true, "ms": 1797154200000}`.
- Link từ `docs/README.md` + `xu-ly-http.md`; `docs-check` **604 liên kết / 110 tệp**; không đổi API.
- **Cổng**: `gate --fast` PASS **4805**, smoke 256/256; `vis-diff 100000` `lech=0`.

## 25. `vis doc --std --module` + đồng bộ help (ST-740)

- `VD-774`: `--module <tên>` (chỉ với `--std`, nhận `std.http`) lọc một module; tên lạ hoặc thiếu
  `--std` ⇒ exit 2. Usage tổng cập nhật `vis new` 5 template + `vis doc <path>|--std … --out …`.
- 1 ca `cli_it` mới: lọc `http` không lẫn `str`; module lạ exit 2; `--module` không `--std` exit 2.
- Docs `cli.md`; không đổi API.
- **Flake sửa kèm**: `new_http_template_phuc_vu_health` dò cổng bằng kết nối riêng; `serve_once` có
  thể nhận kết nối dò rồi thoát ⇒ `ConnectionReset`; gộp dò + request cùng kết nối, lặp **10/10** xanh.
  Cổng đỏ `proxy_resolve` trước đó do `/tmp` chạm `usrquota` (1.410 thư mục `visup-*` + 1,4 GB cache
  `vs3-w2-*`), đã dọn 1,5 GB; chạy riêng 10/10 PASS.
- **Cổng**: `gate --fast` PASS **4806**, smoke 256/256; `vis-diff 100000` `lech=0` (74,2 s).

## 26. `check --json` phát gợi ý sửa có cấu trúc (ST-741)

- `VD-775`: dùng `Diagnostic.suggestion` (B5c) — thêm khoá **tuỳ chọn**
  `suggestion:{title,replacement,line,col,end_line,end_col}`; toạ độ quy từ span byte trên văn bản
  của **tệp chứa chẩn đoán** (module đúng dòng/cột), 1-based, end **exclusive**.
- Không có gợi ý ⇒ khoá vắng mặt; chẩn đoán cũ **byte-identical** (các hằng `KIEU_*` của
  `vd270_check_json` không đổi).
- 1 ca `cli_it` mới: `set.contains` ⇒ `VS0412` + `has` tại 3:13–3:21; `let` sai kiểu không có khoá.
- Docs `cli.md` (hình dạng + `jq`) và `chan-doan-da-ngu.md` (Pha 1 đã làm một phần); không đổi API.

## 27. Mã thoát thật trong template và ví dụ (ST-742)

- `VD-776`: `int` trả về của `main` **không** phải mã thoát, nhưng template `cli`/`http` và
  `vi-du/args-log.vis`/`vi-du/csv-join.vis` dùng `return 1/2` ⇒ lỗi âm thoát 0. Nay template dùng
  `log.error` + `proc.exit(2)`; ví dụ chuyển nhánh lỗi của `main` sang `proc.exit` (csv-join truyền
  mã của `chay` qua `proc.exit(ma)`).
- 7 ca `st303_cli_dev::new_*` PASS; thêm assert `--lan abc` ⇒ exit **2**, cổng `99999` ⇒ exit **2**.
- `args-log --khong-co` RC=2; `csv-join` thiếu tham số RC=2; docs `cli.md`, `xu-ly-du-an.md`,
  `thu-vien-chuan.md` §4.8; không đổi API.
- Smoke `test/vi-du-smoke.sh`: thêm `expect_ma <mã>` (mã thoát kỳ vọng + thông điệp) cho hai ca
  lỗi âm; chạy lại **256/256 PASS** (helper cũ đòi exit 0 nên báo 4 FAIL đúng lúc mã thoát đã thật).

## 28. Hướng dẫn đầu-cuối ETL CSV → JSON (ST-743)

- `VD-777`: `docs/huong-dan-etl.md` — `vis new --template etl`, CSV mẫu, chương trình dùng
  `type DongKQ derives Json`, `csv.parse`/`csv.records`, `list.group_by`, `map.keys_sorted`,
  `list.sort_by_desc`, `json.encode_pretty`, `proc.exit(2)`; output thật, mở rộng, test shell,
  bẫy + bài tập.
- Code block đã `vis check` xanh; chạy thật `Bac 802000 / Nam 530000 / Mien Trung 375000`; tệp
  thiếu/rỗng thoát **2**.
- Link từ `docs/README.md` + `xu-ly-csv.md`; `docs-check` **610 liên kết / 111 tệp**; không đổi API.

## 29. Đồng bộ số API 401 → 413 trong tài liệu (ST-744)

- `VD-778`: `thu-vien-chuan.md` ghi **413 hàm/27 module** và nêu 12 hàm mới (`crypto.random_*`,
  `proc.pid/exit`, `time.weekday/add_days/parts`, `http.serve/serve_once/resp`, `time.parse_with`);
  `COMPATIBILITY.md` 413, bổ sung `std.hash`, `proc` có `pid/exit`; mốc `v0.4.0 = 318` giữ nguyên.
- Không sửa `docs/SPEC.md` (thuộc Agent 0); không đổi API.
- `docs-check` **610 liên kết / 111 tệp**.

## 30. `http.json(status, value)` cho handler (ST-745)

- `VD-779`: `http.json` = `http.resp` + `json.encode` compact + `Content-Type: application/json`;
  giá trị không mã hoá được ⇒ trap như `json.encode`; trường khác kiểu dùng bản ghi
  `derives Json` (`KQ(ok: true, ms: …)`).
- API `413 → 414` (module 27, `API-CODES` 57); `agent/API-STD.txt` sinh lại.
- `test/std/http_json.vis` (87 ca, hai engine); template `http` `/health` dùng `http.json`;
  E2E `/health` ⇒ `{"ok":true}`, `POST /hook` ⇒ `{"ok":true,"ms":1797154200000}`.
- `host_parity`: `HOST_69` 102→103 (`http.json`), 13 ca PASS; `stdid_tests` 414.
- Docs `xu-ly-http.md`, `thu-vien-chuan.md`, `huong-dan-webhook.md`, `cli.md`, `COMPATIBILITY.md`.

## 31. README đồng bộ API 414 + ví dụ webhook `http.json` (ST-746)

- `VD-780`: `README.md` ghi `API-STD = 414` sau `ST-745/VD-779`, bổ sung `serve`/`serve_once`/`resp`/`json`,
  `random_bytes`/`random_token`/`uuid_v4`, `parse_with`/`weekday`/`add_days`/`parts`, `pid`/`exit`.
- `vi-du/webhook-don-gian.vis` `/health` dùng `http.json(200, {"ok": true})`.
- `vis check` ví dụ xanh; docs-check **610 liên kết / 111 tệp**; không đổi API.

## 32. FAQ `http.json` + A/B `str.split` no-go (ST-747)

- FAQ §9 nêu `check --json suggestion`; §13 "Làm sao trả JSON từ server?"; §14 link
  `huong-dan-webhook.md`/`huong-dan-etl.md` (đổi số mục cũ 13 → 14); docs-check **614/111**.
- A/B `str.split` (ghim CPU 2, 5 runs, loadavg 2,2–2,9): baseline **2,999–3,026 ms**; reserve đúng
  số phần **2,881 ms** (−4,0%); reserve 16 chỗ **2,955 ms** (−1,5%). Dưới ngưỡng ≥5% ⇒ **revert**,
  cây mã sạch; ghi bằng chứng để lần sau không thử lại mù.

## 33. `vis-state-check` kiểm README + tài liệu API (ST-748)

- `VD-782`: đọc thêm `README.md`, `docs/thu-vien-chuan.md`, `docs/COMPATIBILITY.md`; neo và so
  `API-STD` + số module với `agent/API-STD.txt`; tệp vắng (cây thử) bỏ qua.
- Cây thật OK; cây thử README `999` ⇒ `SỐ-LIỆU API-STD: sổ ghi 999 ≠ thực tế 414 (README.md:471)`,
  exit 1; fixture mới ca 39.
- `test/fixtures/run_fixtures.sh` **PASS 44** (ca 35 "R11: README lệch bị bắt"); không đổi API.

## 34. Hướng dẫn API JSON + SQLite (ST-749)

- `VD-783`: `docs/huong-dan-api-sqlite.md` — CRUD `/notes` với `http.serve`, `http.json`,
  SQLite; mở DB một lần, `?` + `SqlValue`, `Note derives Json`, `changes`/`last_insert_rowid`,
  201/204/404/405.
- Code block `vis check` xanh và **trùng byte** với chương trình đã chạy thật: `GET` `[]`,
  `POST` 201, `PATCH` done true, `DELETE` 204, 404/405 đúng.
- Link README + `xu-ly-sqlite.md` + `xu-ly-http.md` §8; docs-check **623/112**; không đổi API.

## 35. Đồng bộ mục lục ví dụ + getting-started (ST-750)

- `VD-784`: `vi-du/README.md` bỏ ghi chú "chờ ADR-018" ở `http-server-thu-cong.vis`, thêm
  `http-server.vis` (`serve_once` + `http.resp`/`http.json`) và `webhook-don-gian.vis` (`serve`).
- `getting-started.md` §5 thêm link webhook/ETL/API SQLite; docs-check **626/112**; không đổi API.

## 36. `vis check --fix [--dry-run]` (ST-751)

- `VD-785`: áp `Diagnostic.suggestion` vào tệp chính; sắp theo offset, bỏ chồng lấn, ghi phải→trái,
  kiểm lại và in TAP còn lại. Từ chối CRLF/không NFC (exit 2); `--dry-run` exit 1 nếu còn gợi ý;
  không đi với `--json`/`--stdin`.
- 1 ca `cli_it` mới: `contains`→`has`, dry-run không ghi, CRLF exit 2, cặp cờ sai exit 2.
- Chạy tay: `--fix` ghi `s.has(1)`, TAP `ok`; `--dry-run` in `1 gợi ý sẽ sửa`; usage/help + docs
  `cli.md` cập nhật; không đổi API.

## 37. Bài học A/B + FAQ `check --fix` (ST-752)

- `VD-786`: `xu-ly-hieu-nang.md` §5 thêm ca thật reserve `str.split` — baseline 2,999–3,026 ms,
  reserve đúng phần 2,881 ms (−4,0%), reserve 16 chỗ 2,955 ms (−1,5%), Python 1,35 ms; dưới
  ngưỡng 5% nên loại, ghi kết quả âm.
- FAQ §13 "Có cách tự sửa lỗi không?" (`--fix`, `--dry-run`, tệp chính/NFC-LF); đổi mục 14/15.
- docs-check **627/112**; không đổi API.

## 38. Bảo mật server + CSPRNG trong tài liệu (ST-753)

- `VD-787`: `xu-ly-bao-mat.md` §5 thêm server (loopback, reverse proxy TLS, trần 64 KiB/8 MiB/
  100 header/5 s, auth/rate-limit ở proxy hoặc handler); §6 CSPRNG `crypto.random_bytes`/
  `random_token`/`uuid_v4`; §7 sửa bullet `rand.*` + hai bẫy (mở server trực tiếp, tin input).
- `thu-vien-chuan.md` nhắc `http.json` trong mục server; docs-check **627/112**; không đổi API.

## 39. `check --fix` sửa cả module (ST-754)

- `VD-788`: `TepJson.abs` + gom gợi ý theo `rel`; `sua_mot_tep` sửa từng tệp (NFC/LF, sort offset,
  bỏ chồng lấn, ghi phải→trái); `--dry-run` liệt kê theo tệp; lỗi một tệp không chặn tệp khác.
- 2 ca `cli_it` PASS; chạy tay `main.vis` + `phu.vis`: `phu.vis` `contains`→`has`, TAP `ok`.
- Usage/`DUNG` + `docs/cli.md`; không đổi API.

## 40. Hướng dẫn CLI todo + JSON (ST-755)

- `VD-789`: `docs/huong-dan-cli-todo.md` — `add/list/done/rm` với `todo.json`,
  `Viec derives Json` + `from_json`, `var ds = ds.push(...)`, `proc.exit`, kiểm thử shell,
  bẫy `push` trên `let`/ghi tệp không nguyên tử/không lock.
- Code block `vis check` xanh, trùng byte chương trình đã chạy thật (`add`, `list`, `done`,
  `rm`, lệnh lạ exit 2); link README + getting-started + xu-ly-cli; docs-check **634/113**.

## 41. `check --fix` chèn `use std.<module>` (ST-756)

- `VD-790`: nhận mẫu `VS0301` "module `std.<m>` chưa được `use`", chèn `use std.<m>` sau khối
  chú thích `#` đầu tệp; bỏ qua nếu đã có. `--fix` hỗ trợ span rỗng (chèn) ngoài thay thế.
- 3 ca `cli_it` PASS; chạy tay `--json` thấy `Thêm `use std.json``, `--fix` chèn đúng một dòng,
  kiểm lại `ok`; `docs/cli.md` + FAQ; không đổi API.

## 42. `--fix` chèn `use` sau khối use + test CRLF module (ST-757)

- `VD-791`: vùng chèn đi qua cả dòng `use ` (use cũ trước, use mới sau); thêm ca module CRLF:
  exit 2, stderr NFC/LF, `phu.vis` **không** bị ghi đè.
- 4 ca `cli_it` (`check::fix_`) PASS; `docs/cli.md` cập nhật; không đổi API.

## 43. Log + đo độ trễ quanh handler server (ST-758)

- `VD-792`: `xu-ly-http.md` §8.3 — bọc handler, `time.monotonic_ms`, một dòng
  `method path -> status ms` qua `io.eprintln`, trả nguyên `HttpResp`; 5 lưu ý
  (monotonic/trap/không log body/một dòng/serve tuần tự); FAQ §14 trỏ §8.3.
- Code block `vis check` xanh; chạy thật `curl /health` ⇒ `GET /health -> 200 0ms`.

## 44. `str.escape_html` + mẫu chống XSS (ST-759)

- `VD-793`: `str.escape_html(str) -> str` thoát 5 ký tự `& < > " '`; API-STD 414→415.
  Không idempotent, không phải sanitizer, không dùng cho JSON/URL/`<script>`.
- Unit 3 ca + `test/std/escape_html.vis` (88 ca) khớp interp+VM; stdlib_it 88 ca + differential,
  stdid_tests 4, stdlib_ty 62, API freeze 437 PASS.
- `xu-ly-http.md` §8.4 chạy thật: `curl /` trả `<h1>Chào</h1><p>Chào &lt;script&gt;alert(1)&lt;/script&gt;</p>`;
  bảo mật §5, FAQ §14, chuỗi bảng chọn; số API đồng bộ README/COMPATIBILITY/thu-vien/cli/webhook.

## 45. Retry + backoff cho HTTP GET (ST-760)

- `VD-794`: `xu-ly-http.md` §6.1 — retry GET/HEAD, lỗi mạng/timeout, `429`, `502/503/504`;
  backoff `[0, 200, 500, 1000, 2000]` ms; `get_resp_timeout` tự xét status, tôn trọng
  `Retry-After`; không retry 4xx khác/POST thiếu idempotency.
- Code block `vis check` xanh; chạy thật server 503 ⇒ `ERR hết 5 lần: HTTP 503`; server 200 ⇒ `OK`.

## 46. Hướng dẫn webhook idempotent với SQLite (ST-761)

- `VD-795`: `docs/huong-dan-webhook-idempotency.md` — `su_kien(khoa PRIMARY KEY)`,
  `INSERT OR IGNORE` + số hàng đổi ⇒ `201` lần đầu/`200` trùng; kiểm `Idempotency-Key`
  (header hạ chữ thường), trần 128; 5 bẫy + script shell + 4 bài tập.
- Code block trùng byte chương trình đã chạy thật: `evt-1` ⇒ 201 rồi 200, `evt-2` ⇒ 201,
  thiếu khoá ⇒ 400; DB còn đúng 2 hàng.

## 47. `fs.replace` — ghi đè đích (ST-762)

- `VD-796`: `fs.replace(str, str) -> Result[(), Error]` như `rename` nhưng ghi đè tệp đích;
  Unix `renameat` nguyên tử, Windows xoá-rồi-đổi-tên; API-STD 415→416.
- `FsHost::replace` default + HostThat/FsGuard (`quyen_mo::thay_the`)/FsMock; host parity 104.
- Test 2 engine: thay nội dung, nguồn biến mất, đích mới, thiếu nguồn `Err`, đích thư mục `Err`.
- Sửa docs: `xu-ly-tep.md` §5 (mẫu `write(tmp)` → `replace(tmp, dst)`), bẫy CLI dùng
  `fs.replace` thay `fs.rename`, cheat-sheet; số API đồng bộ.

## 48. Nhập CSV vào SQLite bằng một transaction (ST-763)

- `VD-797`: `docs/huong-dan-csv-sqlite.md` — `diem(ten, lop, diem, PRIMARY KEY(ten, lop))`,
  `ON CONFLICT ... DO UPDATE`, `csv.records` + `parse_float ?? -1.0`, `begin/commit` cả lô,
  `rollback` + `proc.exit(1)` khi dòng hỏng; 8 bẫy + test shell + 4 bài tập.
- Chạy thật: 4 dòng ⇒ `nhap=4`, `hang=3`, `An=9`; dòng `abc` ⇒ exit 1, DB 0 hàng.

## 49. Gọi API phân trang an toàn (ST-764)

- `VD-798`: `docs/huong-dan-phan-trang-api.md` — server 3 trang + client `get_json_timeout`
  lặp tới `next == ""`, trần 10 trang, `get_path_list`/`as_int`, dừng và báo lỗi khi một trang lỗi;
  8 bẫy (`next: null`, URL tương đối, SSRF, next trùng, cursor, retry, rate limit, trùng biên).
- Chạy thật: `[1, 2, 3, 4, 5]`, `15`; code block trùng byte chương trình.

## 50. Xác thực webhook bằng HMAC-SHA256 (ST-765)

- `VD-799`: `docs/huong-dan-webhook-hmac.md` — ký `HMAC-SHA256(secret, ts + "." + body_thô)`,
  cửa sổ 300 s, `ct_eq`, mọi nhánh `401` cùng câu, secret qua `env.require`; 8 bẫy + test shell.
- Chạy thật: chữ ký đúng `200`; sai/ts cũ/thiếu header `401`.

## 51. Playbook gỡ lỗi chương trình ViScript (ST-766)

- `VD-800`: `docs/go-loi-viscript.md` — phân loại 30 giây, thu nhỏ, `check --json` + `explain` +
  `--fix`, so `--interp`/`--vm` + `--time`, `--dump-deps`, quyền (`--audit-caps` không chặn),
  `watch`/`repl`, `doctor --json`; checklist 6 bước + 7 bẫy.
- Mọi output trong bài lấy từ lệnh chạy thật (VS0412 JSON, 207/204 ms, `[audit-caps]`, repl `2`).

## 52. Migration SQLite idempotent (ST-767)

- `VD-801`: `docs/huong-dan-sqlite-migration.md` — bảng `migration(version PRIMARY KEY, ap_luc)`,
  `MAX(version)`, transaction cả lần áp, ghi version cùng transaction; migration 1 tạo `note`,
  migration 2 `ALTER TABLE ... ADD COLUMN done`; 8 bẫy + test shell + 4 bài tập.
- Chạy thật: lần 1 `truoc=0/sau=2/note=0`, lần 2 `truoc=2/note=1`; `PRAGMA user_version` ghi bị
  authorizer từ chối nên dùng bảng.

## 53. Lỗi ứng dụng đa ngữ (ST-768)

- `VD-802`: `chan-doan-da-ngu.md` §7 — mã `E_CFG`/`E_AUTH` ổn định trong log/CI; catalog
  `thong_diep(ma, lang)` vi/en/ja, fallback `vi`; dịch mẫu, không dịch chuỗi ghép; link từ
  `xu-ly-loi.md` §8.
- Chạy thật: 4 ngôn ngữ in đúng, `fr` fallback `vi`.

## 54. Validate JSON đầu vào cho API (ST-769)

- `VD-803`: `docs/huong-dan-api-validate.md` — `type Loi{error, field}`, `POST /users` kiểm
  `ten`/`tuoi`, trả `201`/`422`/`400`/`404`; 8 bẫy + test shell + 4 bài tập.
- Chạy thật: `201` hợp lệ, `422 field=ten`, `422 field=tuoi`, `400` body không JSON, `404` tuyến lạ.

## 55. `vis explain --long` (ST-770)

- `VD-804`: `vis-diag::long_help`/`long_labels` cho 6 mã hay gặp (`VS0101/0204/0301/0412/0414/0604`):
  **Nguyên nhân** + **Cách sửa** vi/en/ja; `--json` thêm `cause`/`fix`; `--lang all` ba khối;
  mã chưa có bảng giữ câu ngắn; `--long --list` exit 2.
- `cli_it` 30 ca PASS; chạy tay đủ vi/en/ja/json/all; mặc định không đổi byte.

## 56. `explain --long` phủ 10 mã (ST-771)

- `VD-805`: thêm mô tả dài cho `VS0201` (token/thụt lề), `VS0401` (số/thứ tự đối số),
  `VS0402` (`match` không vét cạn), `VS0502` (chia/dư 0, float `inf`/`NaN`) — vi/en/ja.
- Tổng 10 mã; `--json` thêm `cause`/`fix`; mặc định không đổi byte; docs cli/chan-doan/FAQ.

## 57. Chạy việc định kỳ (ST-772)

- `VD-806`: `docs/huong-dan-chay-dinh-ky.md` — fixed-delay vs fixed-rate, khoá `fs.mkdir` nguyên tử
  (không tự phá theo mtime vì race), systemd timer (`Persistent=true`) / cron + `flock`.
- Chạy thật: 3 lượt fixed-rate rồi mở khoá; giữ khoá trước ⇒ `bỏ lượt` exit 0; đã thử phá khoá cũ 2 giờ
  nhưng loại khỏi khuyến nghị vì race; 7 bẫy + test shell + 4 bài tập.

## 58. `vis explain --search` (ST-773)

- `VD-807`: `vis explain --search <từ khoá>` lọc 57 mã theo **mã hoặc câu mô tả** vi/en/ja, không phân biệt
  hoa/thường; `--json` trả `{"codes":[…]}`; `--lang all` ba khối; không khớp exit 0; xung đột
  mã/`--list`/`--long` exit 2; usage 3 ngôn ngữ + test `security_it st83` cập nhật.
- `cli_it explain`: thêm ca `explain_search_theo_tu_khoa`; docs `cli.md` §10 + FAQ §9.

## 59. `list.dedup` (ST-774)

- `VD-808`: `list.dedup(list[T]) -> list[T]` bỏ trùng **liền kề**, giữ lần xuất hiện đầu, so
  `Value::eq_value` (list lồng cấu trúc; `NaN != NaN` nên giữ mọi bản); list rỗng `[]`.
- API-STD **416→417**; `test/std/list_dedup` (89 ca) khớp interp+VM; `stdlib_it` thêm 1 ca;
  docs `xu-ly-bien-doi-day` + bảng `thu-vien-chuan`.

## 60. `explain --long` 20 mã (ST-775)

- `VD-809`: thêm Nguyên nhân/Cách sửa vi/en/ja cho `VS0104` (literal/tràn), `VS0109` (thụt lề),
  `VS0302` (trùng khai báo), `VS0303` (kiểu), `VS0403` (trường/phương thức), `VS0413` (`let`),
  `VS0501` (runtime), `VS0503` (index), `VS0507` (tràn), `VS0601` (lệnh); tổng 20 mã.
- `cli_it` quét đủ 20 mã (text + JSON); docs cli/chan-doan/FAQ/lỗi-thường-gặp.

## 61. HTTP server nhiều tuyến + middleware (ST-776)

- `VD-810`: `docs/huong-dan-http-router.md` — tách path/khớp `:id`, 405 kèm `Allow` cho path đã biết,
  404 JSON, middleware đo ms + một dòng log, `POST /users` validate `ten`.
- Chạy thật: `/health` 200, `/users/42` 200 `{"ok":true,"id":"42"}`, `POST /users/42` 405
  `Allow: GET`, path lạ 404; `POST /users` 201/422/400; log `GET /health -> 200 0ms`;
  doc smoke 323 khối OK.

## 62. `vis check --json --with-help` (ST-777)

- `VD-811`: cờ tuỳ chọn `--with-help` (chỉ với `--json`, áp cả `--stdin`) thêm `cause`/`fix` cho
  20 mã có mô tả dài; mã khác vắng khoá; không cờ giữ nguyên byte; thiếu `--json` ⇒ exit 2.
- Test `check_json_with_help_them_cause_fix` (VS0204); docs `cli.md` §2; chạy tay JSON thấy
  `cause`/`fix` đúng sổ mã.

## 63. Cache HTTP ETag/304 (ST-778)

- `VD-812`: `docs/huong-dan-http-cache.md` — ETag mạnh `"sha256(body)"`, so `If-None-Match`
  (danh sách + `*`), `304` không body nhưng giữ `ETag`/`Cache-Control`, `Cache-Control`/`Vary`.
- Chạy thật: 200 + ETag + `public, max-age=60`; tag khớp ⇒ 304; `*` ⇒ 304; tag khác/path khác
  ⇒ 200; 9 bẫy + 4 bài tập; doc smoke 3 khối.

## 64. `explain --long` 30 mã (ST-779)

- `VD-813`: thêm Nguyên nhân/Cách sửa vi/en/ja cho `VS0202` (`%`/pct), `VS0203` (từ khoá bỏ),
  `VS0304` (vòng const), `VS0405` (trường record), `VS0415` (`async` sai chỗ), `VS0416` (range
  không int), `VS0602` (đối số lệnh), `VS0603` (pipeline), `VS0701`/`VS0702` (module); tổng 30.
- `cli_it` quét đủ 30 mã (text + JSON); docs cli/chan-doan/FAQ/lỗi-thường-gặp.

## 65. `--lang` cho `check --with-help` (ST-780)

- `VD-814`: `vis check --json --with-help --lang vi|en|ja` (mặc định vi) — `cause`/`fix` lấy từ
  `long_help(code, lang)` cho 30 mã; `message`/`code` giữ nguyên; thiếu `--with-help` hoặc giá trị
  lạ ⇒ exit 2; usage + DUNG cập nhật.
- Test thêm ca `--lang en` ("omits the type") và `--lang` thiếu `--with-help` exit 2; chạy tay
  en/ja JSON; docs `cli.md` §2.

## 66. `explain --long` 40 mã (ST-781)

- `VD-815`: thêm Nguyên nhân/Cách sửa vi/en/ja cho `VS0103` (ký tự lạ), `VS0108` (nội suy),
  `VS0206` (`let…else`), `VS0207` (khoá trộn), `VS0504` (kênh đóng), `VS0505` (deadlock),
  `VS0506` (task lỗi), `VS0508` (Sendable), `VS0510` (budget), `VS0605` (chạy nền); tổng 40.
- `cli_it` quét đủ 40 mã; docs cli/chan-doan/FAQ/lỗi-thường-gặp.

## 67. Log có cấu trúc (ST-782)

- `VD-816`: `docs/huong-dan-log-cau-truc.md` — `log.*` bốn mức + env, text/JSON một dòng, helper
  `luc()` + `request_id` (`rand.uuid`), `jq`, systemd/cron/rotation, 8 bẫy.
- Chạy thật: text `[info] đơn hàng id=A1 so_luong=3`; JSON `fields` có `luc`/`request_id`;
  `VIS_LOG_LEVEL=warn` chỉ warn/error; doc smoke 328 khối OK.
