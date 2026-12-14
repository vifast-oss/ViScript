<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Tối ưu & Thực thi Phát hành ViScript (`v0.5.0 + Web 5 Ngôn ngữ DONE → v0.5.1 → v0.6.0 → v1.0.0`)

> **Vai trò tệp**: Bản điều phối tổng thể cho **Agent 2** sau khi hoàn tất trọn vẹn **`v0.5.0` Latest** (`R161`), **Sóng W 3 ngôn ngữ** (`ST-829..834`, `R162`) và **Sóng W2 mở rộng 5 ngôn ngữ + máy chủ web ViScript** (`ST-836..838`, `R163`, `VD-864`).
> **Ưu tiên hiện hành (`VD-864`)**:
> 1. **Sóng B — `v0.5.1` Bảo trì lõi & Hoàn thiện sản phẩm (`ST-835`, `ST-839`, `ST-840`)** — đóng dứt điểm các món nợ kỹ thuật từ audit `R160`/`R163` và chuẩn bị cắt bản bảo trì `v0.5.1` sạch không tì vết.
> 2. **Pha 3 — Hiệu năng VM & Runtime → `v0.6.0` (`ST-841..ST-846`)** — đưa ViScript thắng Python ≥ 9/11 bài benchmark runtime và đưa allowlist `R1-mềm` về **0 mục**.
> 3. **Pha 4 — Thư viện sản xuất, Warning, Đa ngữ 5 ngữ đầy đủ & `v1.0.0` (`ST-847..ST-855`)** — bao gồm bài học dogfood thực tế từ `web/server/main.vis` (`http.resp_bytes` phục vụ nhị phân trực tiếp).
> **Luật bất biến**: 0 `unsafe` (R2) · 1 dep ngoài duy nhất `regex-lite` (`VD-521`) · `size_of::<Value>() == 32` · `VBC1 VERSION = 2` · `API-STD = 419/27` · `API-CODES = 57` · `R8 ≤ 40` (hiện `37/40`, **cấm thêm tệp `.rs` cấp 1** dưới `crates/*/tests/`) · `R1-mềm ≤ 1.000` (allowlist duy nhất `fast_exec.rs` 1.130) · commit tiếng Việt có dấu UTF-8 (`VD-453`) · tách `[ST-###]` mã khỏi `[ST-00]` sổ (`VD-279`).

---

## 0. Mốc đã hoàn thành (`R159..R163`, `1372` hàng `QUEUE`, cuối `ST-838` DONE)

- **Pha 1 Core Soundness (`ST-806..ST-813`)**: `SO-NO = 0 mở / 246 đóng`, `self` thật mọi `impl`, đóng `#235`/`#249` (ràng buộc generic `[T: Trait + ...]`), `list[float]` rỗng `.sum()` = `0.0`, K3 `push`, `const` nâng `Option`.
- **Pha 2 Cú pháp & Công thái học — Sóng E (`ST-814..ST-826`)**: 20 method `Option`/`Result` + vá soundness HOF, sugar `bytes`, pipe `|>` đa đối số + `_`, `with` lồng chấm, format spec mở rộng, nối dòng `.method()`, `in`/`not in`, cắt lát `xs[a..b]`, `Config()` mặc định + unit variant theo `expect`, REPL v2, chẩn đoán đa ngữ `MsgId`, LSP inlay + goto xuyên gói + VSIX closure.
- **Phát hành `v0.5.0` (`ST-827..ST-828`, `VD-850..862`, `R161`)**: tắt quick-fix `VS0402` dò chuỗi, vá bug `date=1970-01-01` ở `bin/vis-release`, áp 5 dòng WASI oracle (`vis-targets --wasm` **390/390, rc=0**), gate 3-OS PASS (`ps`/`mps`/`psvn`), phát hành **13 asset** `v0.5.0` Latest (`30cc4b38`), đã dọn nhánh `plan/v050-pre-release`.
- **Sóng W + W2 — Web UI/UX & Đa ngữ 5 ngôn ngữ (`ST-829..834`, `ST-836..838`, `VD-863..864`, `R162..R163`)**:
  - Hero ưu tiên Tải xuống (4 tab OS) + Chạy thử WASM 4 preset trên màn hình đầu; mobile-first responsive CSS + font riêng `:lang(ja)`; logo ViScript gọn + cache bust `?v=sha8`.
  - **5 ngôn ngữ (`vi`/`en`/`ja`/`zh`/`ko`)** đầy đủ ở chẩn đoán (`Lang::Zh`/`Lang::Ko`, 57 mã + 12 mẫu `MsgId`, `--lang` trên `check`/`run`/`explain`/WASM), Web (`/`, `/en/`, `/ja/`, `/zh/`, `/ko/` + `web/i18n/<lang>.js` 61 khoá × 5 tệp + cổng build chống hồi quy), 5 `README`, và 5 bộ `docs/{en,ja,zh,ko}/`.
  - Máy chủ web dogfood bằng chính ViScript + SQLite ([`web/server/main.vis`](../web/server/main.vis)) + đoán ngôn ngữ IP > trình duyệt > `vi`.

---

## 1. Ưu tiên 1 — Sóng B: `v0.5.1` Bảo trì lõi & Hoàn thiện sản phẩm (`ST-835`, `ST-839`, `ST-840`, ~3–4 ngày)

> **Trạng thái 2026-12-14: DONE (`R166`, `VD-874`).** `ST-835`/`ST-839`/`ST-840` + web 5 ngữ `ST-841`/`ST-841b`/`ST-841c` đã xong; `v0.5.1` đã phát hành Latest (2026-12-14), chuyển sang **Pha 3 hiệu năng `ST-842..846`**.

*Ghi chú đánh số (`VD-864`): `ST-836..838` đã dùng cho Sóng W2 (5 ngôn ngữ, `R163`); `ST-835` còn trống nên triển khai trước, nối tiếp bằng `ST-839` và `ST-840`. Toàn bộ Sóng B giữ nguyên `VBC1 = 2`, `API-STD = 419/27`, `API-CODES = 57`.*

| Task | Mục tiêu & Chỗ sửa chính xác | Tiêu chí xong & Cổng bắt buộc |
|---|---|---|
| **ST-835** | **(1) Viết lại LSP quick-fix `VS0402` trên CST (`VD-859`)**: trong [`crates/vis-lsp/src/features/code_action.rs`](../crates/vis-lsp/src/features/code_action.rs), định vị `NodeKind::MatchExpr` / `MatchArm` từ cây CST (KHÔNG quét chuỗi); đọc danh sách nhánh từ `ChanDoan.msg_args`; phát hiện đúng `eol` (`\r\n`/`\n`) và đơn vị thụt lề thật (2 hay 4 dấu cách); chèn an toàn trên arm nhiều dòng, comment/guard chứa `:`, record pattern và `match` trong ngoặc.<br>**(2) Guard thân thiện cho `visup update` (`VD-860`)**: trong [`crates/vis-up/src/self_cmd.rs`](../crates/vis-up/src/self_cmd.rs), nếu `spec` (hoặc `default_toolchain` khi gọi trần) không thuộc `stable|beta|nightly`, in lỗi rõ *"chỉ nhận tên kênh (`stable`), không nhận số phiên bản"* (exit 2) thay vì gọi HTTP nhận 404 khó hiểu. | Test `lsp_code_action.rs` xanh cả 5 ca biên (`VS0402` nhiều dòng, comment `:`, 2-space, CRLF, trong ngoặc) + kiểm tra mã sau khi áp edit **parse & `vis check` sạch**; unit test `visup update 0.5.0` trả exit 2 kèm hướng dẫn rõ; `./vis-dev gate --fast </dev/null` PASS. |
| **ST-839** | **(1) REPL v2 state bền (`ST-824b`)**: trong `vis-interp` + [`crates/vis-cli/src/repl.rs`](../crates/vis-cli/src/repl.rs), bổ sung cơ chế lưu/phát tiếp môi trường biến sống giữa các lượt REPL để đột biến phát sinh bên trong hàm/vòng lặp (`var c = 0; fn inc(): c = c + 1; inc(); inc()`) và `:load` phụ thuộc không bị mất qua lượt.<br>**(2) Preflight `BLOCKED-ENV` (exit 3) (`VD-860`)**: thêm bước kiểm tra công cụ/target (`wasm32-wasip1`, `wasm32-unknown-unknown`, `wasmtime`/`node`) trả **exit 3** kèm nhãn `BLOCKED-ENV: <thiếu gì>` cho `bin/vis-gate-macos`, `bin/vis-gate-windows`, `bin/vis-targets`, `bin/vis-wasm-suite`. | Test `cli_it::repl_term`: gọi `inc()` 2 lần in `2`, vòng `for` cộng dồn giữ giá trị sang lượt sau; thêm ca kiểm âm tính trong `test/fixtures/run_fixtures.sh` xác nhận thiếu target/runtime trả exit 3 (không báo FAIL giả); `vis-diff 100k lech=0`. |
| **ST-840** | **(1) Khép soundness biên HOF + `ADR-019` (`http.head`)**: rà soát lại carve `Unknown`/generic `T` từ audit `hof-review-muse.md` (kiểm tham số closure khi suy được từ ngữ cảnh gọi/instantiation đơn giản) và chốt danh nghĩa kiểu hiển thị cho `http.head` (`ADR-019`) hết rò `{error}`.<br>**(2) Hardening `web/server/main.vis` + Deploy `jp` bản 5 ngữ mới nhất**: thay hàm `esc()` tự viết trong [`web/server/main.vis`](../web/server/main.vis) (đang thiếu `"` và `'`) bằng `str.escape_html` sẵn có trong stdlib; bổ sung hướng dẫn chạy với `--grant` sản xuất tối thiểu (thay vì chỉ `--no-strict-caps`) trong `web/server/README.md`; deploy bản web 5 ngôn ngữ cuối (`ff59ca30`+) lên `jp` qua `vis-web-deploy.sh --apply` và xác minh HTTPS 200 trên cả `/`, `/en/`, `/ja/`, `/zh/`, `/ko/`, `/healthz`. | Test đỏ-trước ở `types_it` + `lang_it`; `vis-diff 100k lech=0`; `vis-parity-sem --with-conformance` 0 lệch; `vis check web/server/main.vis` xanh; log kiểm sống 5 ngữ trên `jp` sạch; chốt báo cáo **`R164`** và hỏi chủ dự án xác nhận có cắt bản bảo trì **`v0.5.1`** hay đi thẳng sang Pha 3. |

---

## 2. Ưu tiên 2 — Pha 3: Hiệu năng VM & Runtime → `v0.6.0` (`ST-841..ST-846`)

*Mục tiêu: thắng Python ≥ 9/11 bài benchmark runtime. Luật cứng (`VD-511`): mỗi tối ưu phải qua đối chiếu cặp Muse + SubQ/Iceman, đo A/B release thực tế trên `ps` (`taskset -c 2`, median ≥ 9 lượt) cải thiện ≥ 5%, hồi quy bài khác ≤ 2%, stdout sha256 12/12 không đổi, `vis-diff 100k lech=0`.*

| Task | Mục tiêu & Trọng tâm kỹ thuật | Tiêu chí đạt |
|---|---|---|
| **ST-841** | **Tối ưu `str_transform` (2,23× Python)**: ASCII fast-path cho `split`/`trim`/`replace`/`upper`/`lower`; xác minh `+=` trên `str` khớp `StrAppendLocal` tránh cấp phát lặp; tái dùng scratch buffer. | `str_transform` giảm ≥ 20% wall-time; không hồi quy `str_concat`/Unicode; `vis-diff 100k lech=0`. |
| **ST-842** | **Direct `derives Json` + single-pass JSON**: sinh trực tiếp đường tuần tự hoá/giải tuần tự hoá (`to_json_str` / `from_json_str`) không dựng cây `Json` trung gian khi có thể, kết hợp tối ưu vòng nóng `vis-core/src/json`. | `json_roundtrip` cải thiện mạnh (mục tiêu < 1,1× Python); parity 100% với `std.json` trên mọi test RFC 8259. |
| **ST-843** | **Tối ưu `VisMap` & `VisSet` (`map_build`, `set_ops`)**: `VisMap::from_entries_sized` cấp phát `HashIndex` 1 lần theo kích thước biết trước; tối ưu đường nóng khoá `str`/`int` tránh `Value::clone` thừa khi tra/chèn. | `map_build` & `set_ops` giảm ≥ 15% wall-time; `size_of::<Value>() == 32` không đổi; `vis-diff 100k lech=0`. |
| **ST-844** | **Fused `stream.map + filter` + key-extractor nhanh**: giảm đóng gói frame khi nối chuỗi `stream.map`/`filter`/`filter_map`; nhận diện lambda trích trường đơn giản (`r => r.field`) cho `sort_by`/`group_by`/`min_by`/`max_by`. | `stream_pipeline` & `sort_records` thắng Python; bảo toàn thứ tự ổn định & trap callback 100%. |
| **ST-845** | **Tách [`crates/vis-vm/src/vm/fast_exec.rs`](../crates/vis-vm/src/vm/fast_exec.rs) (1.130 → ≤ 950 dòng)**: giữ hot-loop `#[inline(always)]`, tách các nhánh cold/fallback sang tệp con; đo A/B đảm bảo `fib_iter` & mọi bench hồi quy ≤ 2% ⇒ **đưa allowlist `R1-mềm` về 0 mục**! | Allowlist R1-mềm rỗng (0 tệp `src/` > 1.000 dòng); A/B ≤ 2%; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-846** | **Monomorphic Inline Cache (IC) trong RAM (hoặc ADR `VBC1 v3`)**: thử nghiệm IC trong RAM cho `GetField`/`CallMethod` trên record và `dyn Trait`; chỉ đề xuất ADR nâng `VBC1 VERSION = 2 → 3` nếu A/B chứng minh tăng ≥ 10% không đạt được thuần RAM. | Báo cáo A/B đầy đủ 12 bài benchmark trên `ps`; chốt mục tiêu thắng Python ≥ 9/11; chuẩn bị mốc hiệu năng `v0.6.0`. |

---

## 3. Ưu tiên 3 — Pha 4: Thư viện sản xuất, Warning, Đa ngữ 5 ngữ đầy đủ & `v1.0.0` (`ST-847..ST-855`)

*Mỗi lát thay đổi `API-STD` hoặc `API-CODES` đều cần ADR ngắn và A0 ký trước khi regen freeze (`api_dong_bang`):*

- **ST-847 — Warning K3/`if let` + Đa ngữ 5 ngôn ngữ đầy đủ**: ADR cấp mã Warning **`VS0417`** (`must_use` bỏ qua giá trị trả về của phương thức thuần) & **`VS0418`** (`if let` irrefutable), đồng bộ `API-CODES.txt` (57→59) ↔ `SPEC.md §7.2` (R10) ↔ `explain` 5 ngôn ngữ; mở rộng `MsgId` phủ 100% `VS01xx..VS07xx` (kể cả trap `VS05xx`) và dịch riêng `long_help` cho `zh`/`ko` (gỡ nợ fallback EN từ `R163`).
- **ST-848 — HTTP server sản xuất + Binary Response (`http.resp_bytes`)**: rút trực tiếp từ kinh nghiệm dogfood [`web/server/main.vis`](../web/server/main.vis) (phải hack `.wasm` qua base64 `"b64:..."` và trả `501` cho ảnh vì `http.serve` chỉ nhận `str`!): bổ sung `http.resp_bytes(status, headers, body: bytes)` phục vụ nhị phân trực tiếp, kèm router param `/users/:id`, query parser, body size limit, CORS và graceful shutdown (`SIGINT`/`SIGTERM`).
- **ST-849 — CSPRNG Windows + Chuẩn hoá API di sản**: ADR riêng bổ sung host CSPRNG cho Windows (gỡ known-limitation `VS0604` của `v0.5.0`); bổ sung `fs.read_raw`/`fs.write_raw` dùng kiểu `bytes` thật (thay `list[int]` 32B/byte) và bản ghi `ProcOut{code: int, stdout: str, stderr: str}` cho `std.proc`.
- **ST-850 — Streaming I/O O(1) RAM**: `fs.read_lines_stream(p) -> stream[str]`, `csv.stream`, `json.decode_lines_stream`.
- **ST-851 — `std.bit` & nhị phân**: 7 phép bit từ `SPEC.md §12` (`bit_and`/`bit_or`/`bit_xor`/`bit_not`/`shl`/`shr`/`ushr`) + đọc/ghi `u16/u32/u64` LE/BE trên `std.bytes`.
- **ST-852 — `sqlite.transaction` & tiện ích DB**: `sqlite.transaction(h, fn(): ...)` tự `COMMIT`/`ROLLBACK` + helper `as_bool` / decode record gọn.
- **ST-853 — CLI / DevOps**: `fs.temp_file` / `fs.temp_dir` (`0700`), `proc.spawn` streaming, `std.term` (bảng/màu tôn trọng `NO_COLOR`, tái dùng `vish-term`).
- **ST-854 — Kiểm thử & Benchmark người dùng**: `assert_eq(a, b)` / `assert_ne` / `assert_err` in diff rõ, `vis test --filter`, `bench fn`.
- **ST-855 — Hệ sinh thái & `v1.0.0` readiness**: registry mẫu `vis pkg`, gỡ legacy `--vm` theo chính sách deprecate, chốt `COMPATIBILITY.md` 1.0 + Pre-Freeze 3-OS + soak 24h + fuzz 8h.

---

## 4. Nhắc việc vận hành cho Agent 2

- **Luôn truyền `</dev/null`** cho `./vis-dev check`, `./vis-dev gate --fast`, `test/vi-du-smoke.sh`.
- **Kiểm đồng bộ sổ bằng máy trước khi push `[ST-00]`**: luôn chạy `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all` để không lọt lệch dòng tiêu đề `ACTIVE.md`/`STATE.md`/`ROADMAP.md`.
- **2 commit `[ST-00]` tách bạch**: commit 1 ghi `QUEUE.md`/`DECISIONS.md`/`DECISIONS-INDEX.md`/`SO-NO.md` → lấy `H_SO`; commit 2 ghi `R<n>-viscript.{md,json,json.license}` với `"head": H_SO` + đồng bộ `ACTIVE.md`/`STATE.md`/`ROADMAP.md`.
- **Không tự tạo tag/Release mới** (`v0.5.1`/`v0.6.0`) khi chưa có xác nhận của chủ dự án; giữ mỗi lát gọn gàng, tránh micro-commit lắt nhắt.
