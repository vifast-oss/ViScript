<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R176: `ST-872b` Module v2.1 & Pha 4B Thư viện chuẩn Sản xuất (`ST-873..877`, `ADR-027..031`, `API-STD 456/29`)

- **Round:** R176 (nối R175)
- **HEAD nghiệm thu:** `a761bdaa` (`[ST-00]` chốt `VD-903` đại tu 0-legacy hệ sinh thái gói/`visup` v2 cho `v0.7.0`); `ST-872b` code `d9a2602e` + docs `081f63bd`; Pha 4B code `b153395b` (`ST-873`), `af2c5ab5` + `e92386f0` (`ST-874`), `7887144a` (`ST-875`), `133c4a53` + `c91e4edf` (`ST-876`), `dd8f66d0` + `3177b983` + `6433a2bb` + `79d2511f` (`ST-877`); docs `[ST-00]` `718408f2`, `cd4a2277`, `f8b06dba`, `6d2a6057`, `8c7bdb01`, `2c10f61a`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-872b` + `ST-873..877` **DONE**; **Pha 4B đóng**; `VD-896..901` đóng; `ADR-024 §6` + `ADR-027..031`; `API-STD = 456/29`, `API-CODES = 59`; Pha 5 (`ST-878..880c`) READY, `ST-881..882` BLOCKED chờ chốt phát hành **`v0.7.0`**; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tóm tắt `ST-872b` & Pha 4B (`ST-873..877`)

| Task | Trạng thái | Commit | Kết quả chính |
|---|---|---|---|
| `ST-872b` | DONE | `d9a2602e`, `081f63bd` | **Module v2.1** (`ADR-024` §6): thống nhất `/` cho mọi đường dẫn (`std/`, `pkg/`, `./`, `../`; cú pháp `.` cũ ⇒ `VS0201` kèm gợi ý); thêm `pub use` & `pub from ... use` làm facade chỉ re-export mục `pub` (chặn private/`pub(test)` ⇒ `VS0301`, trùng facade ⇒ `VS0302`, `pub(test) use/from` ⇒ `VS0201`), hỗ trợ sub-namespace đa tầng + `dyn a.b.Trait`; loader truyền `pub_items`/`pub_ns`, `vis doc --public-only`/LSP completion mở facade; migrate ~844 tệp toàn repo (0 legacy). |
| `ST-873` | DONE | `b153395b`, `718408f2` | `fs.read_raw`/`fs.write_raw` dùng `Value::Bytes` thật; `proc.run_out`/`proc.run_with_out` trả bản ghi `ProcOut{code:int, stdout:str, stderr:str}` (`RecId(3)`, dựng builtin trước prelude `.vish`); CSPRNG Windows `ring::rand::SystemRandom` feature `windows-csprng` (Unix `/dev/urandom`, WASI `VS0604`, gỡ skip `crypto_random.vis`); `API-STD 420→424/27`. |
| `ST-874` | DONE | `af2c5ab5`, `e92386f0`, `cd4a2277` | **Streaming I/O O(1) RAM**: `fs.read_lines_stream(str) -> Result[stream[str], Error]`, `csv.stream(str) -> Result[stream[list[str]], Error]`, `json.decode_lines_stream(str) -> Result[stream[Json], Error]`; `FsHost::open_lines` một lần qua `FsGuard`/openat2/`BufReader`; `StreamSrc::{Lines,JsonLines,CsvRows}`; `stream_pull` tách tệp riêng, lỗi giữa luồng ⇒ trap `VS0501`; CSV RFC 4180 lười (quote nhiều dòng, `""`, CRLF/LF, BOM), NDJSON báo dòng vật lý 1-based; `API-STD 424→427/27`. |
| `ST-875` | DONE | `7887144a`, `f8b06dba`, `6d2a6057` | Module thứ **28** `std/bit` (7 phép bit `band/bor/bxor/bnot/shl/shr/ushr`, `shr` số học/`ushr` logic, `n` ngoài `0..=63` ⇒ trap `VS0501`) + 12 hàm `bytes.read/write_u16/32/64_le/be` (`read` ⇒ `int?`, `u64` bit pattern `i64`; `write` ⇒ `Result[bytes, Error]`, bytes mới, tràn miền/vượt biên ⇒ `Err`); `API-STD 427→446/28`. |
| `ST-876` | DONE | `133c4a53`, `c91e4edf`, `8c7bdb01` | `sqlite.transaction(str, fn() -> Result[T, Error]) -> Result[T, Error]` tự `BEGIN`/`COMMIT`/`ROLLBACK` (callback `Ok` ⇒ commit trả giá trị, `Err` ⇒ rollback trả nguyên lỗi, trap ⇒ rollback best-effort rồi phát lại; chặn lồng; callback sai dạng ⇒ rollback + trap `VS0501`); `sqlite.as_bool(SqlValue) -> bool?` nghiêm `0/1`; `sqlite.row_map(RowSet, int) -> map[str, SqlValue]?` (âm/vượt biên ⇒ `None`, pad `Null`/cột trùng last-wins); `Ty::FnResult`/`Ty::ResultVarErr`; `API-STD 446→449/28`. |
| `ST-877` | DONE | `dd8f66d0`, `3177b983`, `6433a2bb`, `79d2511f`, `2c10f61a` | `fs.temp_dir`/`fs.temp_file` độc quyền 0700/0600 dùng chung helper `vis-core::host::temp`; `proc.spawn(cmd, args, stdin) -> Result[stream[str], Error]` streaming stdout theo dòng qua `Ngoai::chay_dong`/`ProcLines` (cap/allowlist/trần stdin 8 MiB, reap/kill con khi EOF/drop); module thứ **29** `std/term` 4 hàm `supports_color/paint/table/width` tái dùng `vish-term`, tôn trọng `NO_COLOR`/`CLICOLOR=0`/`TERM=dumb`; `API-STD 449→456/29`. |

## 2. Cổng & bằng chứng

- `./vis-dev gate --fast </dev/null`: **PASS** tại các mốc `ST-872b` + `ST-873..877` (`GATE:0`; log `/tmp/opencode/gate{872b,873,874,875,876,877}.log`), gồm fmt, clippy, luật R1..R11 (R1-mềm **0 mục**), L0, build, doc-examples, web-lessons 145/145.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** sau từng lát `ST-873..877` — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 seed=3523158054` (log `/tmp/opencode/diff873..877.log`; 82,99–111,39 s).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`/tmp/opencode/clippy873..877.log`).
- `./bin/vis-targets --wasm` tại `ST-877`: **exit 0** — sem **390/390**, suite **30/30**, conformance **404 ca × 2 engine, 0 hỏng** (`/tmp/opencode/wasm877.log`).
- `vis-docs-check` OK; `vis-state-check` OK; `gen_decisions_index --check` OK (892 mục tới `VD-903`); `check_report.py --all` PASS (172 báo cáo, 1420 hàng QUEUE phủ đủ).
- Test đích: `cli_it/st872b_module_v21` 3 ca (Module v2.1 slash/old-dot/`pub(test)` + facade 1–2 tầng parity interp≡VM/che private+`pub(test)`/không bắc cầu/`VS0301`/`VS0302` + `vis doc --public-only`), `stdlib_it/st873_stdlib` 4 ca, `st874_stream_io` 4 ca, `st875_bit_bytes`, `st876_sqlite` 2 ca (trap rollback trên tệp DB cả 2 engine), `st877_cli_devops` 3 ca; `host_parity` `HOST_69` 107→113; `stdlib_ty`/`stdid_tests` khoá `456/29`.

## 3. Lỗi phát hiện & sửa trong sóng

- **`ProcOut` lệch `RecId` trên `.vish`**: prelude `.vish` (`FileEntry`/`FileEntryLong`/`ProcEntry`) chen trước builtin làm `ProcOut` mất `RecId(3)`. Sửa thứ tự dựng builtin trước `dang_ky_prelude`; thêm test `vis check` `.vish` dùng `proc.run_out` + `o.stdout` (ST-873).
- **Lỗi giữa luồng streaming & R1**: `stream_pull` phải tách tệp riêng để giữ trần R1-mềm; `StreamSrc::Lines` mang nhãn nguồn (`fs.read_lines_stream`/`proc.spawn`) để trap giữa luồng nêu đúng tên gọi; CSV/NDJSON lười giữ các dòng/hàng trước lỗi (khác bản eager all-or-nothing).
- **`proc.spawn` rò tiến trình con**: reader `ProcLines` wait/reap ở EOF và kill+wait khi stream bị drop sớm (`take(2)` không để lại tiến trình con).
- **R1-mềm**: `ST-877` tách `ngoai_stream.rs` (`3177b983`) và sửa `useless_format` (`6433a2bb`), `cargo fmt` (`79d2511f`); max `src/` giữ **995** dòng (`crates/vis-types/src/tyck/expr/goi.rs`), R1-mềm allowlist **0 mục**.
- **Tài liệu/số liệu**: đồng bộ 5 ngữ README + `docs/SPEC.md`/`thu-vien-chuan.md`/`COMPATIBILITY.md` sau từng mốc `API-STD 424 → 427 → 446 → 449 → 456`, module `27 → 28 → 29`; `VD-897..901` + `ADR-027..031`.

## 4. Số đo & bất biến

- Không mở tối ưu hiệu năng mới (`VD-892` tạm hoãn); không chạy lại benchmark 12 bài. Ngưỡng không hồi quy >2% giữ nguyên cho sóng chạm VM/runtime sau.
- Bất biến: **0 `unsafe`**, **0 dependency Cargo mới** (chỉ mở rộng dùng `ring` đã có trong lock cho Windows), `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `FastOp ≤ 32 B`, `API-STD = 456/29`, `API-CODES = 59`, **R8 = 37/40**, R1-mềm **0 mục**, max `src/` **995** dòng (`goi.rs`).
- Quy mô `ST-872b`: ~844 tệp thay đổi (migrate toàn repo sang Module v2.1, 0 legacy); Pha 4B: 5 lát stdlib sản xuất + ~36 hàm mới (420 → 456), thêm 2 module (`std/bit`, `std/term`).

## 5. Golden / fixture / tài liệu đã thêm

- Test tích hợp: `crates/vis-cli/tests/cli_it/st872b_module_v21.rs`; `crates/vis-cli/tests/stdlib_it/{st873_stdlib,st874_stream_io,st875_bit_bytes,st876_sqlite,st877_cli_devops}.rs`; cập nhật `host_parity` (113 hàm), `stdlib_ty`, `stdid_tests`.
- ADR mới: `docs/adr/ADR-027-fs-raw-procout-csprng-windows.md`, `ADR-028-streaming-io-o1-ram.md`, `ADR-029-bit-va-bytes-endian.md`, `ADR-030-sqlite-transaction-va-tien-ich-db.md`, `ADR-031-fs-temp-proc-spawn-std-term.md`; cập nhật `ADR-024 §6` (Module v2.1), `docs/SPEC.md`, `docs/thu-vien-chuan.md`, `docs/COMPATIBILITY.md`, `README*.md` 5 ngữ.
- `agent/DECISIONS.md`: `VD-897..VD-901` (chốt từng `ST-873..877`), `VD-896` (`ST-872b` + `ADR-026`); regen `agent/API-STD.txt` 456 mục/29 module sau từng lát (`[ST-00]`).

## 6. Chặn & bước kế

- Không có blocker kỹ thuật trong `ST-872b` + Pha 4B. `ST-881`/`ST-882` giữ **BLOCKED** chờ chủ dự án duyệt mở Pha Phát hành **`v0.7.0`** (`VD-288`/`VD-902`/`VD-903`); không tự tạo tag/Release.
- Bước kế: mở Pha 5 `ST-878 → ST-879 → ST-880 → ST-880b → ST-880c` theo `ADR-026` (đại tu 100% sạch 0-legacy bởi `VD-903`) + `VD-902`, tự đánh số `R177+`, ghép `--ff-only` vào `main` sau mỗi sóng; dừng trước `ST-881..882` chờ duyệt phát hành `v0.7.0`.
