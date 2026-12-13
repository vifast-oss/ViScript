<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Tối ưu & Thực thi Phát hành ViScript (`v0.5.0 ĐÃ PHÁT HÀNH → Sóng W ST-829..834 → v0.5.1 → v0.6.0 → v1.0.0`)

> **Vai trò tệp**: Bản điều phối tổng thể cho **Agent 2** sau khi **`ViScript v0.5.0` đã phát hành công khai** (`2026-12-13`, tag `v0.5.0`, Latest, 13 asset đã kiểm sống — [`R161-viscript.md`](reports/R161-viscript.md), `30cc4b38`).
> **Ưu tiên hiện hành (`VD-863`)**: Thực thi trọn **Sóng W (`ST-829..ST-834`)** theo chỉ thị chi tiết tại **[`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md)** (cải thiện Web UI/UX ưu tiên Tải xuống & Chạy thử đầu trang + Web/README/Tài liệu 3 ngôn ngữ `VI`/`EN`/`JA`), rồi chuyển tiếp sang **`v0.5.1` (`ST-835..837`)**, **Pha 3 Hiệu năng (`ST-838..843`)**, và **Pha 4 Sản xuất & `v1.0.0` (`ST-844..852`)**.
> **Luật bất biến**: 0 `unsafe` (R2) · 1 dep ngoài duy nhất `regex-lite` (`VD-521`) · `size_of::<Value>() == 32` · `VBC1 VERSION = 2` · `API-STD = 419/27` · `API-CODES = 57` · `R8 ≤ 40` (hiện `37/40`, **cấm thêm tệp `.rs` cấp 1** dưới `crates/*/tests/`) · `R1-mềm ≤ 1.000` (allowlist duy nhất `fast_exec.rs` 1.130) · commit tiếng Việt có dấu UTF-8 (`VD-453`) · tách `[ST-###]` mã khỏi `[ST-00]` sổ (`VD-279`).

---

## 0. Mốc đã hoàn thành (`v0.5.0` Latest — 2026-12-13)

- **Pha 1 Core Soundness (`ST-806..ST-813`)**: `SO-NO = 0 mở / 246 đóng`, `self` thật mọi `impl`, đóng `#235`/`#249` (ràng buộc generic `[T: Trait + ...]`), `list[float]` rỗng `.sum()` = `0.0`, K3 `push`, `const` nâng `Option`.
- **Pha 2 Cú pháp & Công thái học — Sóng E (`ST-814..ST-826`)**: 20 method `Option`/`Result` + vá soundness HOF, sugar `bytes`, pipe `|>` đa đối số + `_`, `with` lồng chấm, format spec mở rộng, nối dòng `.method()`, `in`/`not in`, cắt lát `xs[a..b]`, `Config()` mặc định + unit variant theo `expect`, REPL v2, chẩn đoán đa ngữ `MsgId` (`--lang vi|en|ja`), LSP inlay + goto xuyên gói + VSIX dependency closure.
- **Đóng băng & Phát hành `v0.5.0` (`ST-827..ST-828`, `VD-850..862`, `R161`)**: tắt quick-fix `VS0402` dò chuỗi, vá bug `date=1970-01-01` ở `bin/vis-release`, áp 5 dòng WASI oracle (`vis-targets --wasm` **390/390, rc=0**), gate 3-OS PASS (`ps`/`mps`/`psvn`), đóng gói & phát hành **13 asset** `v0.5.0` Latest trên GitHub Releases (`30cc4b38`).

---

## 1. Ưu tiên 1 ngay lúc này — Sóng W: Web UI/UX & Đa ngữ `VI`/`EN`/`JA` (`ST-829..ST-834`, `VD-863`)

> **Đọc đầy đủ đặc tả thiết kế, bố cục Hero, quy tắc CSP/SEO/i18n và tiêu chí nghiệm thu tại [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).**

| Task | Nội dung tóm tắt | Cổng nghiệm thu |
|---|---|---|
| **ST-829** | `vis-host-wasm` đọc `VIS_LANG=vi|en|ja` + `web/worker.js`/`web/i18n.js`; **thiết kế lại `web/index.html` (VI) đưa Hộp Tải xuống 4 tab OS + Khung Chạy thử WASM 4 preset `v0.5.0` lên ngay màn hình đầu (above-the-fold)**; dọn chữ nội bộ dev, gộp gọn phần thân, thêm `:lang(ja)` CSS, cải tiến `web/playground.html`. | `bin/vis-web-build --apply` PASS (gzip ≤ 2 MiB); `vis-targets --wasm` **390/390, rc=0**; kiểm duyệt desktop 1440×900 + mobile 390×844 không tràn ngang, 0 lỗi CSP/console. |
| **ST-830** | **Website Tiếng Anh (`/en/`)**: `web/en/{index,playground}.html`, `web/en/guide/{tour,getting-started,common-errors,reference}.html`, `web/examples-i18n.json` (EN), cập nhật `bin/vis-web-build` (copy `en/` + kiểm link nội bộ `dist/`) & `web/deploy/nginx.conf`. | `bin/vis-web-build --apply` PASS; `/en/playground.html` trả lỗi WASM bằng **tiếng Anh**; chuyển đổi `VI ↔ EN` đúng trang, 0 câu Việt sót. |
| **ST-831** | **Website Tiếng Nhật (`/ja/`) + SEO & Deploy `jp`**: `web/ja/{index,playground}.html`, `web/ja/guide/{tour,getting-started,common-errors,reference}.html`, hoàn thiện `ja` trong `web/i18n.js` & `web/examples-i18n.json`, đồng bộ `hreflang` (`vi`/`en`/`ja`/`x-default`) + `web/sitemap.xml`, deploy `jp` qua `vis-web-deploy.sh --apply`. | `/ja/playground.html` trả lỗi WASM bằng **tiếng Nhật**, font Nhật sắc nét; `curl -sI` kiểm 200 + CSP + `no-cache` trên `/`, `/en/`, `/ja/`, `/healthz`. |
| **ST-832** | **README 3 ngôn ngữ**: tinh chỉnh `README.md` (thêm thanh `VI · EN · JA`, nổi bật Tải xuống + Chạy thử web, giữ 11/11 `readme-examples`), viết mới `README.en.md` và `README.ja.md` tự nhiên, khớp số liệu `v0.5.0`. | Khối mã trong `README.en.md`/`README.ja.md` qua `vis check`; `./vis-dev check </dev/null` PASS (gồm `readme-examples` 11/11 + `vis-docs-check`). |
| **ST-833** | **Tài liệu lõi Tiếng Anh (`docs/en/`)**: 5 tệp `{README,getting-started,tour,cli,stdlib-overview}.md` (SPDX R3, thư mục con để giữ `doc-examples` `BLOCK_COUNT = 31`). | `vis-docs-check` OK; `./vis-dev check </dev/null` PASS; smoke mọi khối `.vis` trong `docs/en/` 0 lỗi. |
| **ST-834** | **Tài liệu lõi Tiếng Nhật (`docs/ja/`) + Chốt `R162`**: 5 tệp `{README,getting-started,tour,cli,stdlib-overview}.md` (+ tuỳ chọn `from-python.md`/`diagnostics-and-errors.md`), chốt `R162` + `ACTIVE`/`STATE`/`ROADMAP`, đẩy `origin/main`. | `vis-docs-check`, `vis-state-check`, `check_report.py --all`, `./vis-dev check </dev/null` PASS; smoke khối `.vis` trong `docs/ja/` 0 lỗi. |

*(Lưu ý quy trình: gom gọn mỗi lát, **không** tạo vòng xoáy hàng trăm micro-commit trên cùng 1 tệp tài liệu; đồng thời nhớ dọn nhánh cũ `plan/v050-pre-release` trên local/`origin` theo `VD-288` nếu vẫn còn.)*

---

## 2. Ưu tiên 2 — `v0.5.1` Dọn nợ thực chiến từ audit R160 (`ST-835..ST-837`, ~3–4 ngày)

*Gom gọn các điểm chưa hoàn hảo mà audit R160 phát hiện vào 1 bản bảo trì nhanh `v0.5.1` trước khi sang Pha 3 Hiệu năng:*

| Task | Mục tiêu & Giải pháp chuẩn | Tiêu chí xong |
|---|---|---|
| **ST-835** | **(1) Viết lại LSP quick-fix `VS0402` trên CST**: định vị `NodeKind::MatchExpr` / `MatchArm` từ cây CST thay vì quét chuỗi; phát hiện đúng EOL (`\r\n`/`\n`) của buffer và đơn vị thụt lề thật (2 hay 4 dấu cách); chèn an toàn với arm nhiều dòng, comment chứa `:`, guard `if`, record pattern và `match` trong ngoặc (`VD-859`).<br>**(2) Guard thân thiện cho `visup update`**: trong [`crates/vis-up/src/self_cmd.rs`](../crates/vis-up/src/self_cmd.rs), nếu `spec` không thuộc `stable|beta|nightly` (kể cả khi `default_toolchain` đang là số version `"0.5.0"`), in thông báo rõ *"chỉ nhận tên kênh (`stable`), không nhận số phiên bản"* (exit 2) thay vì gọi HTTP nhận 404 khó hiểu (`VD-860`). | Test âm tính đủ 5 ca biên (`VS0402` nhiều dòng, comment `:`, 2-space, CRLF, trong ngoặc) + kiểm mã sau edit parse & `vis check` sạch; unit test `visup update 0.5.0` trả exit 2 kèm hướng dẫn. |
| **ST-836** | **(1) REPL v2 state bền (`ST-824b`)**: thêm API duy trì môi trường biến sống giữa các lượt trong `vis-interp` để đột biến sinh trong hàm/vòng lặp (`inc()`, `for` cộng dồn) và `:load` phụ thuộc không bị mất qua lượt.<br>**(2) Preflight `BLOCKED-ENV` (exit 3)**: thêm bước kiểm tra công cụ/target (`wasm32-wasip1`, `wasm32-unknown-unknown`, `wasmtime`/`node`) trả **exit 3** kèm `BLOCKED-ENV:` cho `bin/vis-gate-macos`, `bin/vis-gate-windows`, `bin/vis-targets`, `bin/vis-wasm-suite` (`VD-860`). | Test `repl_term`: `var c = 0; fn inc(): c = c + 1` → gọi `inc()` 2 lần in `2`; fixture âm tính `A6` xác nhận thiếu target trả exit 3 thay vì FAIL giả. |
| **ST-837** | **Khép nốt soundness biên HOF + `ADR-019` (`http.head`)**: rà soát lại carve `Unknown`/generic `T` từ `hof-review-muse.md` (kiểm tham số closure khi suy được từ bối cảnh gọi hoặc instantiation đơn giản) và chốt danh nghĩa kiểu trả về `http.head` (`ADR-019`) tránh rò `{error}` trên hover/docs. | Test đỏ-trước ở `types_it` + `lang_it`; `vis-diff 100k lech=0`; `parity-sem` 0 lệch. |

---

## 3. Pha 3 — Hiệu năng VM & Runtime → `v0.6.0` (`ST-838..ST-843`)

*Mục tiêu: thắng Python ≥ 9/11 bài benchmark runtime. Luật cứng (`VD-511`): mỗi tối ưu phải đo A/B thực tế ≥ 5%, hồi quy bài khác ≤ 2%, stdout sha256 12/12 không đổi, `vis-diff 100k lech=0`.*

- **ST-838**: Tối ưu `str_transform` (2,23× Python) — ASCII fast-path cho `split`/`trim`/`replace`/`upper`/`lower`, xác minh `+=` trên `str` khớp `StrAppendLocal`, tái dùng scratch buffer.
- **ST-839**: **Direct `derives Json`** (`to_json_str` / `from_json_str`) + tối ưu single-pass JSON parser/serializer trong `vis-core/src/json` (tăng tốc `json_roundtrip` và workload REST/ETL thật).
- **ST-840**: `VisMap::from_entries_sized` cấp phát `HashIndex` 1 lần + tối ưu đường nóng khoá `str`/`int` tránh `Value::clone` (`map_build` & `set_ops`).
- **ST-841**: Fused `stream.map + filter` giảm đóng gói frame + nhận diện key-extractor đơn giản (`r => r.field`) cho `sort_by`/`group_by`/`min_by`/`max_by` (`stream_pipeline` & `sort_records`).
- **ST-842**: Tách [`crates/vis-vm/src/vm/fast_exec.rs`](../crates/vis-vm/src/vm/fast_exec.rs) (1.130 dòng → ≤ 950 dòng, giữ hot-loop `#[inline(always)]`, tách cold fallback, đo A/B hồi quy ≤ 2%) → đưa allowlist `R1-mềm` về **0 mục**.
- **ST-843**: Nghiên cứu & thử nghiệm **Monomorphic Inline Cache (IC)** trong RAM (hoặc đề xuất ADR `VBC1 VERSION = 3` **chỉ khi** A/B ≥ 10%) cho `GetField`/`CallMethod` trên record và `dyn Trait`.

---

## 4. Pha 4 — Thư viện chuẩn sản xuất, Warning, Đa ngữ 100% → `v0.6.0 / v1.0.0` (`ST-844..ST-852`)

- **ST-844**: **Warning K3/`if let` + Đa ngữ `MsgId` 100%** — ADR cấp mã **`VS0417`** (`must_use` bỏ kết quả phương thức thuần) & **`VS0418`** (`if let` irrefutable), đồng bộ `API-CODES.txt` (57→59) ↔ `SPEC.md §7.2` (R10) ↔ `explain` vi/en/ja; mở rộng `MsgId` phủ toàn bộ `VS01xx..VS07xx` (kể cả trap runtime `VS05xx`).
- **ST-845**: **CSPRNG Windows + Chuẩn hoá API di sản** — ADR riêng cho host CSPRNG Windows (gỡ known-limitation `VS0604` của `v0.5.0`); bổ sung `fs.read_raw`/`fs.write_raw` dùng `bytes` thật (thay `list[int]` 32B/byte) và `ProcOut{code: int, stdout: str, stderr: str}` cho `std.proc`.
- **ST-846**: **Streaming I/O O(1) RAM** — `fs.read_lines_stream(p) -> stream[str]`, `csv.stream`, `json.decode_lines_stream`.
- **ST-847**: **`std.bit`** (7 phép bit từ `SPEC.md §12`) + đọc/ghi số nhị phân `u16/u32/u64` LE/BE trên `std.bytes`.
- **ST-848**: **`sqlite.transaction(h, fn(): ...)`** (tự `COMMIT`/`ROLLBACK`) + helper `as_bool` / decode record gọn.
- **ST-849**: **HTTP server sản xuất** — router param `/users/:id`, query parser, body size limit, CORS, graceful shutdown (`SIGINT`/`SIGTERM`).
- **ST-850**: **CLI / DevOps** — `fs.temp_file` / `fs.temp_dir` (`0700`), `proc.spawn` streaming, `std.term` (bảng/màu tôn trọng `NO_COLOR`, tái dùng `vish-term`).
- **ST-851**: **Kiểm thử & Benchmark người dùng** — `assert_eq(a, b)` / `assert_ne` / `assert_err` in diff rõ, `vis test --filter`, `bench fn`.
- **ST-852**: **Hệ sinh thái & `v1.0.0` readiness** — registry mẫu `vis pkg`, gỡ legacy `--vm` theo chính sách deprecate, chốt `COMPATIBILITY.md` 1.0 + Pre-Freeze 3-OS + soak 24h + fuzz 8h.

---

## 5. Nhắc việc vận hành cho Agent 2

- **Luôn truyền `</dev/null`** cho `./vis-dev check`, `./vis-dev gate --fast`, `test/vi-du-smoke.sh`.
- **2 commit `[ST-00]` tách bạch**: commit 1 ghi `QUEUE.md`/`DECISIONS.md`/`DECISIONS-INDEX.md`/`SO-NO.md` → lấy `H_SO`; commit 2 ghi `R<n>-viscript.{md,json,json.license}` với `"head": H_SO` + đồng bộ `ACTIVE.md`/`STATE.md`/`ROADMAP.md`.
- **Không tự tạo tag/Release mới** (`v0.5.1`/`v0.6.0`) khi chưa có xác nhận của chủ dự án; web tĩnh trên `jp` được phép deploy sau khi qua đủ cổng Sóng W trong [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).
- **Quy tắc fleet (`AGENTS.md` §7)**: mọi việc giao model khác `opencode-go/muse-ember-1.1-free` bắt buộc có bản đối chiếu Muse Ember 1.1; giữ mỗi lát gọn gàng, tránh micro-commit lắt nhắt.
