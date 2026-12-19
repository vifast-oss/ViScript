<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào một cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc được repo). Nó tự chứa: bối cảnh, kiến trúc, trạng thái, bất biến, quyết định đã chốt. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-19 (`VD-945`..`VD-1004`) · **Người gửi:** Agent 2/Builder · **Trạng thái:** `v0.11.0` vẫn là bản công khai hiện hành; **`v0.12.0` đang Pre-Freeze** (local PASS, macOS full PASS trên `54fad90ef`, Windows targeted PASS trên `e450062c9`, chờ full cuối + đóng gói/ký/tag/push/GitHub Release/deploy); kế tiếp `v0.13.0` theo `VD-1001`.
> **Cảnh báo:** chỉ quyết định đã ghi trong `agent/DECISIONS.md` mới có hiệu lực; đề xuất mới phải qua phiếu Agent 0.

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, có đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter, playground WebAssembly và website máy chủ viết bằng ViScript.
- **Bản công khai hiện hành**: **`v0.11.0`** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519 + web live `build-20261218133646`). **Đang Pre-Freeze `v0.12.0`** theo `VD-1000`: 50 sóng `0.12-0..0.12-50` DONE; bump `0.12.0` (workspace/wasm/VS Code/web), nhãn cache `0.12.0+v012-2026-12-19-0.12-pathlike-docs-lsp-repl`, khoá cache `e0303eda…`; tài liệu nâng cấp/CHANGELOG/COMPATIBILITY/SPEC/README/docs/web 5 ngữ; **chưa tạo tag/push/GitHub Release/deploy `0.12.0`**.
- **Bất biến công khai**: `API-STD = 461` hàm / 29 module, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo mới, không có lệnh `vis migrate`; `R8 = 37/40`, max `src/` 985 dòng (`crates/vis-lsp/src/features/goi_y.rs`), 0 tệp >1.000 dòng. **Không retag `v0.1.0..v0.11.0`** (và không retag `v0.12.0` sau khi công bố).
- **Quy trình**: Agent 0 (Architect, chat-only handoff một tệp) + Agent 2 (Builder); Agent 1 (Gatekeeper) đã nghỉ; `antigravity-planner`/`agy` **không phải Agent 0** (`VD-945`), chỉ tham khảo khi chủ dự án gọi rõ, mặc định `gemini-helium-xhigh` (`VD-1002`), báo cáo ghi model thực tế, vẫn override `AGY_PLAN_MODEL`. Commit tiếng Việt có dấu, tách `[ST-###]`/`[ST-00]`.
- **Cuốn sổ**: `agent/QUEUE.md` **1766** hàng (cuối `ST-1368`), `agent/DECISIONS.md` tới `VD-1004` (`DECISIONS-INDEX` 993 mục), báo cáo mới nhất [`reports/R202-viscript.md`](reports/R202-viscript.md), nhật ký [`JOURNAL/2026-12-19-v0.12.0-release.md`](JOURNAL/2026-12-19-v0.12.0-release.md).

## 1. Dự án là gì

Workspace Rust gồm 24 crate xếp 5 tầng DAG: parser/CST (`vis-syntax`), HIR/kiểu (`vis-hir`, `vis-types`), bytecode/VM/interpreter/runtime (`vis-bytecode`, `vis-vm`, `vis-interp`, `vis-runtime`), loader/pkg/up/host/plugin, CLI/LSP/formatter/REPL (`vis-cli`, `vis-lsp`, `vis-fmt`, `vish-edit`, `vish-term`). Website nằm ở `web/server/` và viết bằng chính ViScript (`main.vis` + `lib/*.vis`).

## 2. Trạng thái `v0.11.0` (bản công khai hiện hành)

- Tài liệu Markdown trong `docs/` là nguồn duy nhất cho GitHub và website; cấu trúc Việt-first giữ đủ 5 ngữ (`docs/vi|en|ja|zh|ko` + `docs/archive`); guide web render động từ `docs/<lang>/guide/*.md`; ngôn ngữ SSR (nav/switcher/hreflang/meta/`Content-Language`, bỏ `lang-detect.js`), manifest `web/server/i18n/languages.json`, nút GitHub theo ngôn ngữ trỏ `README.<lang>.md`; admin dashboard theo múi giờ trình duyệt (`vis-tz`/`vis-tz-name`, chọn máy chủ/trình duyệt).
- Đã phát hành `v0.11.0` (`aa3862e40`): GitHub Release `Latest` 14 asset ký Ed25519, tải lại verify 13/13 + E2E cài live PASS; web deploy `build-20261218133646`. `v0.11.0` giữ nguyên, không retag.

## 3. Thay đổi & trạng thái `v0.12.0` (Pre-Freeze, `VD-950..1004`)

- **Phạm vi đã xong**: `0.12-0` an toàn (`ST-1290` TOCTOU fsio, `ST-1291` flake/NIT); `0.12-1` kiểu `path(str)->path` thống nhất (`ST-1292`); `0.12-2` hiệu năng có đo (`ST-1293`; `ST-1299` Pha 8 + `docs/BENCHMARKS.md`); `0.12-3` website render toàn bộ `docs/` 5 ngữ + tìm kiếm tài liệu (`ST-1287`, `ST-1298`), `vis fmt` `MsgId` 5 ngữ + tài liệu JSON-RPC LSP (`ST-1294`); 46 sóng bổ sung `0.12-5..0.12-50` (`VD-952..999`): `PathLike = str | path` cho `std/fs`/`std/path`/`sqlite`/`proc`/stream, method sugar trên `path`, mở rộng LSP (hover/completion/signatureHelp/definition/foldingRange/workspace symbol/documentLink/semanticTokens/codeAction/trường bản ghi/biến thể enum/extern cmd/namespace/from local), REPL `:doc` (receiver, member, enum, extern, `std.`, bí danh `std.<module>.<fn>`), `vis doc --std --methods`/`--search`, `vis test --filter`, `vis bench --filter`, `vis explain --search` 5 ngữ, tối ưu fuel runtime web theo request (`ST-1296`), reset cache test.
- **Sóng phát hành `0.12-4`**: `ST-1361` bump `0.12.0` + cache key; `ST-1362` tài liệu phát hành 5 ngữ + `docs/vi/nang-cap-0.11-len-0.12.md`; `ST-1363` Pre-Freeze local; `ST-1367`/`VD-1003` nới timeout fixture cây cháu `300→1500ms` tránh flake macOS; `ST-1368`/`VD-1004` sửa Windows `path.join_all`/`join` + `web/server/lib/content.vis::sua_lien` chuẩn hoá `\\` → `/` trước `path.normalize`. `ST-1364` (full 3-OS cuối), `ST-1365` (build/ký 14 asset + VSIX), `ST-1366` (tag/push/GitHub Release/deploy web) đang hoàn tất.
- **Pre-Freeze local PASS** (`/home/ps/vislogs/release-v0.12.0/`): `gate --fast`; `vis-diff 100k lech=0` (85.3s, seed `3523158054`); `clippy --workspace --all-targets -D warnings`; `vis-targets` + `--wasm` (WASI sem `390/390`, suite `30/30`, conformance `404×2`); `vis-web-build --apply` (wasm `ec953d0f…`, gzip-9 `2.018.200 B`, search-index 152 tài liệu/5 ngữ); `vis-soak` `10/10` vòng OK (`853s`); fuzz parser 300s `37.662.577 ca`/851.086.393 token + lex 60s `5.987.584 ca`/107.801.679 token, 25/25 kind, 0 vi phạm/0 hỏng; browser QA `agent-browser` PASS (redirect/SSR/tour/playground/docs 5 ngữ/search 8 kết quả `PathLike`/admin timezone/locale smoke/0 lỗi console); `vis-vscode-check` OK v0.12.0; `vis-release-assets --self-test` PASS; docs/state/report/decisions-index/web-sync/dag PASS.
- **3-OS**: macOS `mps` full lần 1 đỏ oan do flake `vd270_test_jobs::timeout_giet_cay_chau_giu_ong`; sửa `ST-1367`, macOS full lần 2 trên `54fad90ef` **PASS** (`gate-macos-full2.log` sha256 `27cd2aa4…`, 10:37:59 JST). Windows `psvn` full trên `8809d049c` đỏ 3 test tương thích nền tảng; sửa `ST-1368` (`e450062c9`), Windows targeted `st1292_path`/`st1297_pathlike`/`st880b_pkg_v2::test_web_server_lib_xanh` **PASS** (`win-targeted.log` sha256 `8afe9082…`), `vis test web/server/lib` 16/16 PASS; full gate cuối 3-OS trên commit chốt đang hoàn tất.
- **Chưa chạy soak 24h / fuzz 8h**; không tuyên bố hoàn tất bộ cổng phát hành đầy đủ. Nếu Pre-Freeze lỗi không sửa an toàn được: giữ `v0.11.0` là bản công khai, ghi rõ lý do, không tag/push/release `0.12.0`.

## 4. Quyết định đã chốt (`VD-1000..1004`, 2026-12-19)

- **`VD-1000`**: chốt `0.12.0` ổn/đủ phát hành (không phải `1.0.0`); mở sóng `0.12-4`: bump đồng bộ `0.12.0`, chạy Pre-Freeze đầy đủ, chỉ tag annotated `v0.12.0` trên commit cuối đã qua cổng, push thường `main`+tag (không `--force`, không retag `0.1..0.11`), GitHub Release `Latest` 14 asset ký Ed25519, deploy web theo uỷ quyền `AGENTS.md` §5; sau phát hành lập kế hoạch `0.13.0`.
- **`VD-1001`**: kế hoạch `v0.13.0` — 4 sóng `0.13-0..0.13-3`, trọng tâm `ref[T]`/`weak[T]` sau `ADR-034`, chưa code trước ADR; giữ dòng `0.x`, chưa vội `1.0.0`; không đưa `datetime`/`instant`, `Future`/`Iterator`, `select {}`, `ST-1288` vào nếu chưa có VD riêng. **5 câu chờ Agent 0**:
  - **Q1 — Mô hình**: A (ô nhớ heap + borrow động kiểu `RefCell`, khuyến nghị nghiên cứu), B (kiểm soát tĩnh borrow-like), hay C (giữ identity `ref(x)` như 0.12)?
  - **Q2 — Cú pháp/API**: `ref(x)`/`ref[T]`/`weak[T]` + method `get`/`set`/`upgrade` hay toán tử tự động; lỗi borrow trả `Result` hay trap; có thêm `std.*` không (mặc định **không**, giữ `461/29`)?
  - **Q3 — Bố cục `Value`**: giữ 32B bằng cách nhét handle vào variant hiện có hay mở rộng `Value` (nếu mở rộng phải ADR + đo + cập nhật test kích thước/VBC1/WASM)?
  - **Q4 — Chu trình & `weak`**: cho phép chu trình qua `ref` + phá bằng `weak` hay cấm; hành vi `weak` khi đối tượng chết; tương tác `Send`/worker/WASM?
  - **Q5 — Phạm vi phát hành**: nếu Q1–Q4 chốt A, có mở `0.13-3` phát hành `v0.13.0` hay chỉ land thử nghiệm sau cờ? Khuyến nghị: chỉ mở `0.13-3` khi ADR `ACCEPTED` và toàn bộ test/rủi ro bộ nhớ xanh.
- **`VD-1002`**: `antigravity-planner`/`agy` mặc định `gemini-helium-xhigh` (Gemini Helium XHigh); cập nhật `~/.agents/skills/antigravity-planner/{SKILL.md,scripts/consult.sh}`, `AGENTS.md`, `agent/BOI-CANH-NHANH.md`; vẫn override `AGY_PLAN_MODEL`, in rõ `model=`, không phải Agent 0, kết quả chỉ tham khảo.
- **`VD-1003`** (`ST-1367`): nới timeout fixture `vd270_test_jobs::timeout_giet_cay_chau_giu_ong` `300→1500ms`, bound `5s`, cập nhật TAP/JSON; chỉ đổi test.
- **`VD-1004`** (`ST-1368`): test `path.join`/`join_all` dùng kỳ vọng separator theo `cfg!(windows)`; `sua_lien` chuẩn hoá `\\` → `/` trước `path.normalize` POSIX; không đổi hành vi Linux/macOS/API.

## 5. Kế hoạch `v0.13.0` (`VD-1001`, [`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md))

1. **`0.13-0` ADR & đặc tả (P0, chặn mọi mã `ref`/`weak`)** — `0.13-0a` viết `docs/adr/ADR-034-ref-weak-va-o-nho.md` so sánh A/B/C, chốt mô hình ô nhớ, kích thước `Value`, VBC1/ABI, vòng đời/chu trình, `Send`/worker/WASM, lỗi/Result vs trap, cú pháp/desugaring, tương thích ngược `ref(x)` identity, bảng rủi ro/rollback; `0.13-0b` cập nhật SPEC/COMPATIBILITY/docs 5 ngữ sau khi `ACCEPTED`; chưa đổi code sản phẩm.
2. **`0.13-1` Lõi runtime & kiểu** — `0.13-1a` `Value`/heap ô nhớ + `Ty::Ref`/`Ty::Weak` + lower/tyck (thay `VS0303` bằng chẩn đoán thật), giữ `size_of::<Value>() == 32` hoặc ADR chốt kèm đo; `0.13-1b` đọc/ghi/nâng cấp yếu, `Show`/`eq`/`clone`/pattern/match an toàn, borrow động lỗi rõ, parity interp/VM, `vis-diff 100k lech=0`; `0.13-1c` `Send`/worker/`spawn`/`scope`/`chan` + WASM, test worker/WASM/WASI.
3. **`0.13-2` Công cụ/LSP/REPL/chẩn đoán/hiệu năng** — hover/completion/signatureHelp/inlayHint/typeDefinition/borrow diagnostics 5 ngữ qua `MsgId`/semantic tokens; REPL/`:type`/`fmt`/`vis doc`/`explain`; benchmark + kiểm rò rỉ/chu trình bằng `weak`, cập nhật `docs/BENCHMARKS.md` trung thực.
4. **`0.13-3` Phát hành `v0.13.0`** — chỉ mở khi ADR `ACCEPTED` và mọi test/rủi ro bộ nhớ xanh; Pre-Freeze đầy đủ như `0.12.0`, bump `0.12.0 → 0.13.0`, nhãn cache mới, tài liệu nâng cấp/5 ngữ, VSIX, 14 asset ký Ed25519, GitHub Release `Latest`, deploy web; không retag `v0.1.0..v0.12.0`.
5. **Không làm trong `0.13.0`**: `datetime`/`instant` (giữ `std/time` epoch `int` ms UTC), `Future`/`Iterator` tổng quát, `select {}`, `ST-1288`, `1.0.0`, phá API `std.*` khi chưa có VD/ADR, thêm dependency Cargo/`unsafe`.

## 6. Việc đang chạy & kế tiếp

1. Hoàn tất `0.12.0`: full gate cuối 3-OS trên commit chốt; build 4 host + VSIX + ký Ed25519 14 asset; tag annotated `v0.12.0`; push thường `main` + tag; GitHub Release `Latest`; tải lại verify `SHA256SUMS` 13/13 + E2E cài live; deploy web `--apply` + live check 5 ngữ/wasm/healthz; ghi evidence `VD-1005`/`R202`/journal/`ACTIVE`/`STATE`/`ROADMAP`/`BOI`.
2. Ngay sau khi `v0.12.0` phát hành xong: bắt đầu `0.13-0` (`ADR-034`) và xin Agent 0 trả lời Q1–Q5; **chưa code `ref`/`weak` trước ADR**.
3. Bất biến & vận hành: `API-STD 461/29`, `API-CODES 59`, `VBC1 2`, `vis.lock` v4, `Value 32B`, 0 `unsafe`, 0 dep Cargo mới, `R8 37/40`, 0 tệp `src/` >1.000 dòng, không `vis migrate`; không tuyên bố soak 24h/fuzz 8h nếu chưa chạy thật.
