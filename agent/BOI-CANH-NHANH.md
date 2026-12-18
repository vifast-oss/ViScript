<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào một cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc được repo). Nó tự chứa: bối cảnh, kiến trúc, trạng thái, bất biến, quyết định đã chốt. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-18 (`VD-945`..`VD-977`````````````````) · **Người gửi:** Agent 2/Builder · **Trạng thái:** `v0.11.0` đã phát hành, đã push; GitHub Release `Latest` 14 asset ký Ed25519; web live `build-20261218133646`; **kế tiếp `v0.12.0` (chưa vội `1.0.0`, `VD-950`)**.
> **Cảnh báo:** chỉ quyết định đã ghi trong `agent/DECISIONS.md` mới có hiệu lực; đề xuất mới phải qua phiếu Agent 0.

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, có đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter, playground WebAssembly và website máy chủ viết bằng ViScript.
- Bản hiện hành là **`v0.11.0`** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519 + web live `build-20261218133646`). **Bản kế tiếp: `v0.12.0`** — tiếp tục dòng `0.x`, không vội `1.0.0` (`VD-950`, [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md)). Bề mặt công khai giữ đóng băng: `API-STD = 461` hàm / 29 module, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo mới, không có lệnh `vis migrate`.
- **Đã chốt/làm trong 0.11.0:** (1) tài liệu Markdown trong `docs/` là nguồn duy nhất cho GitHub và website; 3 guide web render động, bỏ 15 HTML nội dung tĩnh; (2) cấu trúc docs Việt-first giữ đủ 5 ngữ; (3) quy trình còn **Agent 0 + Agent 2** (Agent 1 đã nghỉ); (4) agent 0 chỉ chat-only handoff một tệp, `antigravity-planner`/`agy` không còn là Agent 0; (5) dashboard admin tự dùng múi giờ trình duyệt (`vis-tz`/`vis-tz-name`) + nút chọn máy chủ/trình duyệt; (6) **ngôn ngữ SSR hoàn toàn** (nav/switcher/hreflang/meta/`Content-Language`, bỏ `lang-detect.js`), manifest data-driven `languages.json`/`languages-client.json`, nút GitHub theo ngôn ngữ trỏ `README.<lang>.md`; (7) dọn tài liệu/control cũ, archive lịch sử.
- **Agent 0 đã trả lời (`VD-945`):** Q1 A — dời tag local `v0.11.0` sang commit cuối (remote không có tag + chủ dự án xác nhận chưa từng chia sẻ); Q2 A — bỏ hẳn vai Agent 0 của `antigravity-planner`; Q3 A — giữ phạm vi website chỉ 3 guide trong 0.11.0, theo `VD-950` chuyển `ST-1287` mở rộng web docs sang `0.12-3`; Q4 A — giữ sổ lớn cho máy kiểm, theo `VD-950` `ST-1288` vẫn backlog sau `0.12.0`.
- **Không được tuyên bố:** đã có **soak 24h / fuzz 8h** cho `v0.11.0`/`0.12.0`; đã hoàn tất bộ cổng phát hành đầy đủ; sắp phát hành `1.0.0`; `antigravity-planner` còn làm Agent 0; parity compiler/VM là chứng minh hình thức. (3-OS native full, browser QA, soak 10 vòng và fuzz parser 300s/lex 60s **đã PASS** trên commit `bff11fa59` cho `0.11.0`.)

## 1. Dự án là gì

ViScript hướng tới ngôn ngữ lập trình dễ đọc (đặc biệt cho người Việt), an toàn kiểu tĩnh, có công cụ hoàn chỉnh: CLI `vis`, LSP, formatter, REPL, quản lý gói `vis.toml`/`vis.lock`/`$VIS_HOME`, công cụ cập nhật `visup` ký Ed25519, playground WASM và extension VS Code.

Workspace Rust gồm 24 crate xếp 5 tầng DAG: parser/CST (`vis-syntax`), HIR/kiểu (`vis-hir`, `vis-types`), bytecode/VM/interpreter/runtime (`vis-bytecode`, `vis-vm`, `vis-interp`, `vis-runtime`), loader/pkg/up/host/plugin, CLI/LSP/formatter/REPL (`vis-cli`, `vis-lsp`, `vis-fmt`, `vish-edit`, `vish-term`). Website nằm ở `web/server/` và viết bằng chính ViScript (`main.vis` + `lib/*.vis`).

## 2. Thay đổi kiến trúc trọng tâm của `0.11.0`

### 2.1. Tài liệu và website một nguồn

- Toàn bộ tài liệu tiếng Việt nằm trong `docs/vi/`; tiếng Anh lõi `docs/en/`; Nhật/Trung/Hàn lõi `docs/ja|zh|ko/`; đặc tả chuẩn tắc (`SPEC.md`, `SPEC-lex.md`, `COMPATIBILITY.md`, `VISUP.md`, ADR) ở gốc `docs/`; lịch sử trong `docs/archive/`.
- Ba trang guide trên website (`tour`, `getting-started`, `common-errors`) không còn HTML nội dung tĩnh. Markdown tại `docs/<lang>/guide/<slug>.md` là **nguồn duy nhất** dùng chung cho GitHub và web.
- Server ViScript đọc Markdown khi có request, render bằng `web/server/lib/{content,markdown,ssr}.vis` vào shell chung `web/server/static/templates/guide.html`, cache theo URL trong bộ nhớ. Thiếu bản dịch thì fallback `vi`.
- Liên kết tương đối trong Markdown được viết lại khi render: nếu trỏ tới guide khác thì thành route web `/<lang?>/guide/<slug>`; nếu trỏ tới tài liệu/tệp kho khác thì thành link GitHub `blob`/`tree` (giữ đúng ngôn ngữ nếu tệp đích tồn tại; tài liệu chuyên đề chưa dịch vẫn trỏ tới bản tiếng Việt).
- Chỉ thị ví dụ thân thiện GitHub: `<!-- vis:example id="..." -->` (chèn bài học từ `examples.json`) và `<!-- vis:embed title="..." -->` (ô chạy thử). Không còn `:::example{...}` hay fence `vis embed`.
- HTML tĩnh chỉ còn cho layout/ứng dụng: trang chủ, `playground`, `guide/mini-game`, `guide/reference` (sinh từ API) — mọi trang vẫn được SSR chèn i18n/manifest/code/JSON-LD; header `Content-Language` do server trả. **Không còn JS chuyển hướng ngôn ngữ** (`lang-detect.js` đã bỏ); redirect ngôn ngữ chỉ ở server (cookie > IP > `Accept-Language` > mặc định). JS chỉ nâng cấp switcher SSR thành `<select>`.
- Danh sách ngôn ngữ + nhãn điều hướng + `githubUrl`/`countries` nằm ở `web/server/i18n/languages.json` (build sinh `dist/languages.json`, `dist/languages-client.json`, `dist/i18n.json` và nhúng `vis-languages`/`vis-i18n`). Thêm ngôn ngữ tài liệu chỉ cần: thêm `docs/<lang>/guide/*.md`, `web/server/i18n/<lang>.json` cùng tập khóa, và một mục manifest — không sửa renderer/JS. Nút GitHub trên `/en|ja|zh|ko/` trỏ `README.<lang>.md`; `/` trỏ repo gốc.
- Deploy production đóng gói thêm `docs/` vào image và đặt `DOCS_DIR=/app/docs`; build `vis-web-build --apply` kiểm link tĩnh + route động.

### 2.2. Admin dashboard theo múi giờ trình duyệt (`VD-946`)

- `web/server/static/admin/timezone.js` đọc độ lệch múi giờ trình duyệt (`-new Date().getTimezoneOffset()`, phút) và ghi cookie `vis-tz` (ví dụ `420`, `-240`, `330`), tối đa một lần reload nếu cookie cũ/khác.
- Server đọc cookie `vis-tz` hợp lệ trong UTC-12..UTC+14; nếu thiếu/sai thì fallback `ADMIN_TZ_OFFSET` (giờ, mặc định 7) như trước; `vis-tz-name` (IANA, URL-encoded, server lọc ký tự/độ dài) dùng hiển thị.
- Dashboard `/admin` và `stats.csv` tổng hợp ngày/giờ địa phương từ cột `ts` UTC bằng SQLite `strftime`, hiển thị `UTC±HH:MM · tên múi giờ` + nguồn (trình duyệt/máy chủ); `/admin?tz=server` chọn tay múi giờ máy chủ, `/admin?tz=auto` quay lại trình duyệt; giờ “Lượt gần nhất” theo múi giờ người xem; `export.csv` vẫn xuất `ts` UTC.

### 2.3. Quy trình agent

- **Agent 0 (Architect):** chốt đặc tả, ngữ nghĩa, API, phạm vi, phát hành; **chỉ nhận chat-only handoff một tệp** (`agent/BOI-CANH-NHANH.md` hoặc `agent/MAU-BAN-GIAO-A0.md`). Không cần đọc repo. Agent 0 chỉ trò chuyện không tự sửa repo; quyết định ghi vào sổ.
- **Agent 2 (Builder):** đọc repo, viết mã/test/tài liệu, chạy cổng thật, tách commit, cập nhật sổ và báo cáo. Một phiên có thể kiêm nhiệm cả hai vai nhưng bắt buộc tách commit `[ST-00]` (docs/sổ/agent) khỏi `[ST-###]` (mã/test) và nghiệm thu bằng cổng máy tái lập được.
- **Agent 1 (Gatekeeper) đã nghỉ.** Cổng máy thay thế: `./vis-dev gate --fast`, `web-sync-check`, `vis-docs-check`, `vis-state-check`, `report-check`, và `VIS_DIFF_N=100000 ./bin/vis-diff` khi chạm compiler/runtime/VM.
- **`antigravity-planner`/`agy` không phải Agent 0** (`VD-945`). Chỉ dùng khi chủ dự án gọi tên rõ; khi đó bắt buộc đặt `AGY_PLAN_MODEL`, báo cáo ghi model thực tế (`hydrogen-*`), kết quả chỉ là ý kiến tham khảo, không được ghi thành quyết định; không có mặc định/fallback ngầm.
- **Subagent:** quy trình Beam + Iceman đã bỏ; không bắt buộc fleet subagent. Task cơ học phiên chính tự làm; task kiến trúc nhạy cảm có thể nhờ subagent đọc-only nếu có model phù hợp, kết luận cuối luôn dựa trên đo/cổng của phiên chính. Không dùng Agent 1, không dùng `iceman-contributor-free`.

## 3. Tài liệu và vận hành

- **Thứ tự nguồn sự thật:** code + test → `docs/SPEC-lex.md`/`docs/SPEC.md` → `agent/DECISIONS.md` → tài liệu thiết kế (`docs/ViScript-thiet-ke.md`).
- **Quy ước commit:** mọi commit viết tiếng Việt có dấu UTF-8; tách `[ST-00]` (docs/sổ/agent) khỏi `[ST-###]` (mã/test); merge `--ff-only` rồi dọn nhánh; không retag các tag đã phát hành `v0.1.0..v0.10.0`; tag chưa push chỉ dời khi Agent 0 chốt.
- **Luồng một việc:** chốt phạm vi + VD → nhánh `plan/<việc>` → sửa mã/test/docs → `./vis-dev gate --fast` (và `vis-diff 100k` nếu chạm lõi) → commit tách `[ST-###]`/`[ST-00]` → cập nhật `ACTIVE`/`STATE`/`báo cáo` → merge `--ff-only` → xoá nhánh.
- **Tài liệu điều khiển hàng ngày:** `AGENTS.md`, `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/BOI-CANH-NHANH.md`, `agent/MAU-BAN-GIAO-A0.md`; lịch sử tra `agent/archive/INDEX.md`. **Luật Q4:** không nạp toàn bộ `agent/QUEUE.md`, `agent/DECISIONS.md`, `agent/SO-NO.md`; chỉ đọc phần đuôi hoặc tra theo ID liên quan. Không sửa `agent/archive/**` (`VD-142`).
- **Bất biến phát hành:** `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `vis.lock`/store/up v2, `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài mới (ngoại lệ lịch sử `regex-lite`), R8 ≤ 40 (hiện 37/40), tệp `src/` ≤ 1500 dòng (0 tệp > 1.000), không `vis migrate`.

## 4. Trạng thái kiểm chứng hiện tại

- `v0.11.0` đã qua các cổng: `./vis-dev gate --fast` PASS, `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`, clippy workspace, `bin/vis-targets`, WASI suite 30/30 + sem 390/390, `vis-web-build --apply` PASS, `web-sync-check`, `docs-check`, `state-check`, `report-check --all` PASS; báo cáo chi tiết ở `agent/reports/R201-viscript.md` và `R200-viscript.md` (lịch sử R198/R199).
- Đợt nâng cấp cuối (`ST-1289`/`VD-947`: ngôn ngữ SSR, GitHub link theo ngữ, admin timezone IANA/chọn máy chủ) đã chạy: `vis test web/server/lib` 14/14, `vis check web/server/main.vis`, `bin/vis-web-build --apply`, server smoke SSR 5 ngữ/fallback/header + admin cookie/name/manual mode; `gate --fast` và `vis-diff 100k` được chạy lại trên đúng commit cuối trước khi dời tag local `v0.11.0` (kết quả ghi ở báo cáo bàn giao cuối/R201).
- **Đã phát hành GitHub Release `v0.11.0`** (`Latest`, 14 asset, `SHA256SUMS` 13/13 + tải lại verify + install E2E live PASS) và **deploy web** `build-20261218133646` (live 5 ngữ/SSR/wasm khớp local), xem `VD-949`; tag `v0.11.0` giữ nguyên `aa3862e40` (không retag).
- **Đã có 3-OS native full PASS** (`mps` macOS, `psvn` Windows, `ps` Linux @ `bff11fa59`), **browser QA local `agent-browser` PASS**, **soak 10/10 vòng**, **fuzz parser 300s + lex 60s 0 vi phạm**, release staging `vis 0.11.0`. **Chưa chạy soak 24h/fuzz 8h** nên **không tuyên bố đã hoàn tất bộ cổng phát hành đầy đủ**. Push `main` + tag `v0.11.0` được chủ dự án yêu cầu khi các kiểm tra này xanh (`VD-948`).

## 5. Quyết định đã chốt (`VD-945`, phiếu Agent 0 ngày 2026-12-18)

- **Q1 — Tag local `v0.11.0`: A có điều kiện.** `git ls-remote --tags origin 'refs/tags/v0.11.0'` rỗng (remote không có tag); chủ dự án xác nhận chưa từng chia sẻ bản build/link/tag ra ngoài. Chỉ dời tag annotated local `v0.11.0` sau khi `gate --fast` PASS và `vis-diff 100k lech=0` chạy trên đúng commit cuối; nội dung tag + `CHANGELOG` phản ánh cả đợt tinh gọn. Không đụng tag `v0.1.0..v0.10.0`.
- **Q2 — `antigravity-planner`: A.** Bỏ hẳn vai Agent 0; Agent 0 chỉ chat-only handoff; `agy` chỉ tham vấn khi chủ dự án gọi rõ, ghi model thực tế, không phải quyết định; gỡ mặc định/fallback ngầm.
- **Q3 — Website: A.** Giữ đúng 3 guide render động + trang ứng dụng tĩnh trong 0.11.0; theo `VD-950`, `ST-1287` mở rộng render website toàn bộ `docs/` được chuyển sang `0.12-3` (không chờ 1.0.0).
- **Q4 — Sổ lịch sử: A.** Giữ nguyên `QUEUE.md`/`DECISIONS.md`/`SO-NO.md` cho máy kiểm; `AGENTS.md` ghi rõ không nạp toàn bộ, chỉ đọc đuôi/tra ID; theo `VD-950`, `ST-1288` (tách lịch sử/tooling) vẫn backlog sau `0.12.0`, không làm trong `0.12.0`.
- **Push/release/deploy:** đã push thường `main` + tag annotated `v0.11.0` (không `--force`) theo `VD-948`; đã tạo GitHub Release `v0.11.0` (`Latest`, 14 asset, ký Ed25519) và deploy web `build-20261218133646` theo `VD-949`; không retag tag đã công bố, không đụng tag `v0.1.0..v0.10.0`.

## 6. Kế hoạch kế tiếp `v0.12.0` (`VD-950`, chưa vội `1.0.0`)

1. **0.12-0 An toàn/ổn định (P0)**: `ST-1290` vá TOCTOU symlink đọc `fsio` (nợ MEDIUM từ 0.10) + `ST-1291` triệt flake `st972_chunked...` và rà NIT top-level HIR/LSP.
2. **0.12-1 Ngôn ngữ/kiểu (P1)**: `ST-1292` hoàn thiện `path(str) -> path` + thống nhất kiểu `path` (hiện check xanh/runtime `VS0501`, tài liệu lệch).
3. **0.12-2 Hiệu năng có đo (P1)**: `ST-1293` Pha 8 (`set_ops`, `json_roundtrip`, `map_build`, concat interpreter) với baseline/A-B, stdout parity, guard hồi quy >2%.
4. **0.12-3 Web/DX (P2)**: `ST-1287` chuyển từ backlog sang render website toàn bộ `docs/` + `ST-1294` DX `vis fmt` có `MsgId` 5 ngữ/tài liệu JSON-RPC LSP/rà hạn chế.
5. **0.12-4 Phát hành**: mở task riêng khi vào Pre-Freeze/release `0.12.0`; chạy đủ cổng, bump `0.11.0 → 0.12.0`, release asset 4 host + ký Ed25519 + deploy web; không retag `v0.1.0..v0.11.0`.
6. **Không làm trong 0.12.0**: `ref[T]/weak[T]` (đề xuất chuyên đề `0.13.0` sau ADR), `datetime`/`instant` (không triển khai trong `0.x`; giữ `std/time` epoch int UTC), `Future`/`Iterator` tổng quát/`select {}`/thêm module std diện rộng, `ST-1288` (backlog sau 0.12), soak 24h/fuzz 8h dài (để dành mốc `1.0.0`).
7. **Điều kiện mở `1.0.0` (để sau)**: hoàn tất 0.12.0 + chu kỳ dùng thử; chốt quyết định mở; chạy đủ soak 24h/fuzz 8h + 3-OS native + WASI/clippy/`vis-diff` trên đúng commit phát hành. Chi tiết đầy đủ: [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md).

**Tiến độ thực thi 0.12.0 (2026-12-18)**: DONE trên `main` `ST-1290` (`f82bca1c3`, TOCTOU fsio), `ST-1291` (`055e9f2e9`, flake chunked; NIT LSP → `ST-1295`), `ST-1292` (`207677cd9`, `path`/`path(x)`), `ST-1294` (`307634aa6`, fmt MsgId + LSP docs), `ST-1287` (`29c1ae68d`, web 151 tài liệu docs + canonical/hreflang/sitemap), `ST-1293` (`713feb37f`, fast-path concat interp; `str_concat` −81%), `ST-1296` (`a97cc5c28`, `VD-951`, reset VM safety fuel theo từng request HTTP; test 100×100k vòng PASS), `ST-1295` (`427941b2f`, LSP biến cấp kịch bản theo `sym` HIR; `lsp_it` 232/232). Trên cây gộp `0e75993c8`: `gate --fast` PASS, `vis-diff 100k lech=0`, web lib 16/16 + `vis-web-build --apply` PASS (wasm `2fdd941e…`), docs/state/report/web-sync/dag PASS; fuzz dài parser + lex tới 19:00 JST **PASS 0 vi phạm** (parser 1.187.429.142 ca/26.831.188.766 token; lex 949.321.728 ca/17.092.223.711 token, 25/25 kind; log `/home/ps/vislogs/fuzz-012-until19-*.log`); **soak 10/10 vòng PASS** (`859s` trên `d0e078910`, log `/home/ps/vislogs/soak-v012-post-1295-20261218.log`). **Chưa bump/phát hành `0.12.0`; `v0.11.0` vẫn là bản công khai hiện hành.**

**Sóng bổ sung `0.12-5` (`VD-952`, 2026-12-18→10:00 JST 2026-12-19)**: `ST-1297` `PathLike` cho `std/fs`+`std/path` DONE (`219e71bab`, `API-STD` vẫn 461/29), `ST-1298` tìm kiếm tài liệu website từ `docs/` DONE (`e9270fd63`), `ST-1299` nốt hiệu năng Pha 8 + ảnh chụp `docs/BENCHMARKS.md` DONE (`5cb26b675`/`1159e44c2`), `ST-1300` method sugar trên `path` DONE (`097e6f490`), `ST-1301` LSP path DONE (`273949819`), `ST-1302` PathLike stream DONE (`7c9e378f7`), `ST-1303` harness cổng test `http_server` DONE (`fa8586fd8`), `ST-1304` `PathLike` cho `path.join_all` DONE (`9ad5e074c`), `ST-1305` cô lập cache test `net_server` DONE (`a5cd5b634`) — 6/6 task `0.12-5` + harness/mở rộng DONE; gate/diff/web-build/docs/state/web-sync PASS trên `a5cd5b634`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-6` (`VD-953`..`VD-955`, 2026-12-18→10:00 JST 2026-12-19)**: `ST-1306` `PathLike` cho `sqlite.open`/`open_with` DONE (`282e9c2aa`, giữ 461/29), `ST-1307` LSP `textDocument/documentLink` cho module địa phương DONE (`3efd57084`), `ST-1308` `vis doc --std --search <từ khoá>` DONE (`7f9f24ae2`), `ST-1309` `PathLike` cho `cwd` `proc.run_with`/`run_with_out` DONE (`8b5f043de`), `ST-1310` LSP `textDocument/semanticTokens/range` DONE (`01a0e3f0f`), `ST-1311` LSP `codeAction` `source.organizeImports` DONE (`584da5131`, `lsp_it` 238/238); API-STD/reference 5 ngữ/docs đồng bộ. Cổng cuối trên `bd088ddc4`: `gate --fast` PASS, `vis-diff 100k lech=0` (85.9s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`), `vis-soak` 10/10 vòng (840s), docs/state/report/web-sync PASS; chưa bump/tag/push/release `0.12.0`.

**Sóng bổ sung `0.12-7` (`VD-956`, 2026-12-18→10:00 JST 2026-12-19)**: `ST-1312` REPL `:doc` tra thêm khai báo người dùng trong phiên DONE (`fd7ba338d`, `repl::pty_tests` 9/9), `ST-1313` LSP `signatureHelp` hỗ trợ phương thức `impl`/trait DONE (`935b0ad24`), `ST-1314` LSP `documentLink` URL `http(s)` DONE (`e1ec81ddd`, `lsp_it` 240/240); docs CLI 5 ngữ/LSP/COMPATIBILITY đồng bộ. Cổng cuối trên `1f628b2b7`: `gate --fast` PASS, `vis-diff 100k lech=0` (82.0s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-8` (`VD-957`, 2026-12-18→10:00 JST 2026-12-19)**: `ST-1315` REPL Tab hoàn thành đối số `:doc` (khai báo phiên + std/builtin/method + hậu tố sau dấu chấm) DONE (`f02d0aea1`, `repl::completion_tests` 2/2); docs CLI 5 ngữ/SPEC đồng bộ. Cổng cuối trên `0ecf972f8`: `gate --fast` PASS, `vis-diff 100k lech=0` (82.4s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-9` (`VD-958`, 2026-12-18/19→10:00 JST 2026-12-19)**: `ST-1316` `vis explain --search` nhiều từ AND DONE (`d84b7f562`), `ST-1317` `vis doc --std --search` nhiều từ AND DONE (`cae7400d5`); docs 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `482d7fba0`: `gate --fast` PASS, `vis-diff 100k lech=0` (81.9s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-10` (`VD-959`, 2026-12-18/19→10:00 JST 2026-12-19)**: `ST-1318` `vis explain --search` tìm thêm `cause`/`fix` của `--long` 5 ngữ DONE (`70eca5ecb`); docs 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `929a098ba`: `gate --fast` PASS, `vis-diff 100k lech=0` (81.8s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1a2e40b6…`, gzip `2.018.313 B`), `vis-soak` 10/10 vòng PASS (836s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-11` (`VD-960`, 2026-12-18/19→10:00 JST 2026-12-19)**: `ST-1319` `PathLike` cho `cmd` `proc.*` DONE (`585d1923d`), `ST-1320` LSP completion đường dẫn module trong `use`/`from` DONE (`8052522db`); docs 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `02f08c496`: `gate --fast` PASS, `vis-diff 100k lech=0` (87.9s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` 10/10 vòng PASS (843s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-12` (`VD-961`, 2026-12-18/19→10:00 JST 2026-12-19)**: `ST-1321` `vis doc --std --methods` xuất 85 phương thức lõi DONE (`9b9381caa`); docs 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `56d970129`: `gate --fast` PASS, `vis-diff 100k lech=0` (82.4s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-13` (`VD-962`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1322` `vis doc --std --methods --module <receiver>` lọc receiver DONE (`c648c6b71`), `ST-1323` LSP `workspace/symbol` query không phân biệt hoa/thường + nhiều từ AND DONE (`b4c1e4b38`); docs 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `b371d26d1`: `gate --fast` PASS, `vis-diff 100k lech=0` (84.0s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` 10/10 vòng PASS (842s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-14` (`VD-963`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1324` LSP `foldingRange` gộp cụm chú thích `#`/`##` liên tiếp với `kind:"comment"` DONE (`181efaf22` + fix clippy `680d34014`); docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `680d34014`: `gate --fast` PASS, `vis-diff 100k lech=0` (81.0s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`, search-index 151 tài liệu/2.250.020 B), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-15` (`VD-964`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1325` LSP `signatureHelp` hỗ trợ hàm `std/<module>` + phương thức lõi/sugar trên biến có kiểu DONE (`a54612841`); docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `b6e8cb435`: `gate --fast` PASS, `vis-diff 100k lech=0` (81.4s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` 10/10 vòng PASS (841s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-16` (`VD-965`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1326` LSP `hover` hàm `std/<module>` gọi qua module DONE (`252c4ffa2`); docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `fad8f4a72`: `gate --fast` PASS, `vis-diff 100k lech=0` (86.5s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak gần nhất 10/10 trên `b6e8cb435`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-17` (`VD-966`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1327` REPL `:doc <receiver>.` liệt kê thành viên std/method/trường+phương thức phiên DONE (`a7ba39386`); docs CLI 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `7d2bffd8c`: `gate --fast` PASS (sau khi dọn `/tmp` rác test cũ gây `EDQUOT`), `vis-diff 100k lech=0` (83.6s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak gần nhất 10/10 trên `b6e8cb435`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-18` (`VD-967`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1328` LSP `definition` trên đường dẫn module địa phương DONE (`4b755bade`); docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `7f970914f`: `gate --fast` PASS, `vis-diff 100k lech=0` (85.7s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; **soak `01218` ĐỎ ở gate-1 do flake `st972_chunked`** (chưa retry; xanh gần nhất 10/10 trên `b6e8cb435`); chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-19` (`VD-968`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1329` sửa mốc đo `t_a` trước connect trong test `st972_chunked` DONE (`32ef6b27d`), lặp 20/20 PASS; chưa đổi mã sản phẩm. Cổng cuối trên `2bd5a9b0d`: `gate --fast` PASS, `vis-diff 100k lech=0` (82.4s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` **10/10 vòng PASS** (852s), docs/state/report/web-sync PASS; soak đã hồi xanh sau lần đỏ `01218`.

**Sóng bổ sung `0.12-20` (`VD-969`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1330` REPL `:doc Type.field`/`Enum.Variant` DONE (`d1ac0f93e`), `pty_tests` 11/11; docs CLI 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `457c95288`: `gate --fast` PASS, `vis-diff 100k lech=0` (82.8s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak xanh gần nhất 10/10 trên `2bd5a9b0d`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-21` (`VD-970`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1331` Tab `:doc` hoàn thành trường bản ghi/biến thể enum DONE (`0b317cb6b`), `completion_tests` 3/3; docs CLI 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `a9d95778a`: `gate --fast` PASS, `vis-diff 100k lech=0` (83.3s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak xanh gần nhất 10/10 trên `2bd5a9b0d`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-22` (`VD-971`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1332` `vis bench --filter` không phân biệt hoa/thường + nhiều từ AND DONE (`668254461`), `st878` 6/6; docs CLI 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `6cf102eec`: `gate --fast` PASS, `vis-diff 100k lech=0` (82.9s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` **10/10 vòng PASS** (845s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-23` (`VD-972`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1333` LSP hover tên module chuẩn `std/<module>` DONE (`0a7cd2459`), `hover` 37/37; docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `a151d2603`: `gate --fast` PASS, `vis-diff 100k lech=0` (84.4s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak xanh gần nhất 10/10 trên `6cf102eec`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-24` (`VD-973`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1334` LSP hover thành viên namespace module đã `use` DONE (`766c92c4c`); docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `84720f942`: `gate --fast` PASS, `vis-diff 100k lech=0` (81.2s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak xanh gần nhất 10/10 trên `6cf102eec`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-25` (`VD-974`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1335` LSP `signatureHelp` hàm nhập từ module DONE (`20af9cbe7`), `signature_help` 5/5; docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `cc33e6800`: `gate --fast` PASS, `vis-diff 100k lech=0` (84.4s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` **10/10 vòng PASS** (845s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-26` (`VD-975`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1336` LSP `foldingRange` khối điều khiển nhiều dòng DONE (`68d4f7438`), `folding` 3/3; docs LSP/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `91ac4f47f`: `gate --fast` PASS, `vis-diff 100k lech=0` (81.0s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), docs/state/report/web-sync PASS; soak xanh gần nhất 10/10 trên `cc33e6800`; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-27` (`VD-976`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1337` `vis test --filter` không phân biệt hoa/thường + nhiều từ AND DONE (`ae98be732`), `vis_test_filter` 7/7; docs 5 ngữ/SPEC/COMPATIBILITY đồng bộ. Cổng cuối trên `f40e821df`: `gate --fast` PASS, `vis-diff 100k lech=0` (83.7s), clippy workspace `-D warnings` PASS, `vis-web-build --apply` PASS (wasm `1246ae49…`, gzip `2.018.329 B`), `vis-soak` **10/10 vòng PASS** (845s), docs/state/report/web-sync PASS; chưa bump/release `0.12.0`.

**Sóng bổ sung `0.12-28` (`VD-977`, 2026-12-19→10:00 JST 2026-12-19)**: `ST-1338` LSP completion tên hàm sau `from std/<module> use` DONE (`de4b5409e`); docs LSP/SPEC/COMPATIBILITY đồng bộ; chưa bump/release `0.12.0`.

## 7. Từ điển nhanh

- **Agent 0 / Architect:** người/agent chốt ngữ nghĩa, API, SPEC, phạm vi và phát hành; chỉ nhận chat-only handoff, không cần đọc mã.
- **Agent 2 / Builder:** phiên thực thi đọc repo, sửa mã/test/tài liệu, chạy cổng.
- **`VD-xx`:** quyết định thiết kế trong `agent/DECISIONS.md`; **`ST-xx`:** task trong `agent/QUEUE.md`; **`Rxx`:** báo cáo vòng trong `agent/reports/`.
- **`API-STD`:** danh mục hàm chuẩn công khai (`461` hàm / `29` module ở `0.11.0`); **`API-CODES`:** mã chẩn đoán `VSxxxx` ổn định (`59` mã, 5 ngôn ngữ).
- **`VBC1`:** định dạng bytecode phiên bản 2; **`vis.lock` v4:** lockfile không liệt kê `files[]`.
- **`Value` 32B:** kích thước `size_of::<Value>()` bất biến của runtime.
- **`vis-diff 100k`:** sinh 100.000 chương trình so sánh interpreter và VM, yêu cầu 0 lệch.
- **Cổng phát hành đầy đủ:** bộ kiểm 3 OS native + soak/fuzz dài + WASI/clippy trước phát hành chính thức — **chưa đạt cho 0.11.0**.


