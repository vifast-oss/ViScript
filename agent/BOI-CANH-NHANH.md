<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào một cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc được repo). Nó tự chứa: bối cảnh, kiến trúc, trạng thái, bất biến, việc cần quyết và đề xuất. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-18 (`VD-944`) · **Người gửi:** Agent 2/Builder · **Trạng thái:** `v0.11.0` local, chưa push remote.
> **Cảnh báo:** mục “Đề xuất” là khuyến nghị, chưa phải quyết định. Chỉ câu trả lời của Agent 0 mới chốt.

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, có đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter và playground WebAssembly.
- Bản hiện hành là **`v0.11.0`** (nhánh `main` local; tag annotated local, **chưa push**). Bề mặt công khai giữ đóng băng: `API-STD = 461` hàm / 29 module, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo mới, không có lệnh `vis migrate`.
- **Mục tiêu đợt này:** (1) tài liệu Markdown trong `docs/` là nguồn duy nhất cho GitHub và website, guide web render động, bỏ HTML nội dung tĩnh trùng lặp; (2) tinh gọn tài liệu/quy trình còn **Agent 0 + Agent 2** (Agent 1 đã nghỉ); (3) xoá tài liệu cũ gây nhiễu; (4) đánh giá và thay thế `antigravity-planner` khỏi vai Agent 0; (5) cung cấp gói bàn giao chat-only một tệp (chính tệp này).
- **Đã làm:** 5 ngôn ngữ tài liệu giữ đủ (Việt canonical); 15 trang guide Markdown `docs/<lang>/guide/{tour,getting-started,common-errors}.md`; renderer động ViScript đọc `docs/`; shell chung `web/server/static/templates/guide.html`; manifest ngôn ngữ `web/server/i18n/languages.json`; xoá 15 HTML nội dung tĩnh; deploy chép thêm `docs/` (`DOCS_DIR`); cổng `web-sync/docs-check/state-check/web-build` xanh.
- **Quyết định cần Agent 0:** (a) chốt dời tag local `v0.11.0` sang commit cuối (vì chưa push) hay bump bản kế; (b) xác nhận bỏ `antigravity-planner` khỏi vai Agent 0 và chỉ dùng chat-only handoff; (c) xác nhận phạm vi website chỉ render 3 guide (các tài liệu khác vẫn trên GitHub); (d) xác nhận giữ các sổ lịch sử lớn (`QUEUE.md`/`DECISIONS.md`) để máy kiểm, chỉ tinh gọn tài liệu điều khiển hàng ngày.
- **Không được tuyên bố:** đã push remote; đã chạy Pre-Freeze 3-OS/soak/fuzz đầy đủ cho `v0.11.0`; `antigravity-planner` còn model `neon`; hay parity compiler/VM là chứng minh hình thức.

## 1. Dự án là gì

ViScript hướng tới ngôn ngữ lập trình dễ đọc (đặc biệt cho người Việt), an toàn kiểu tĩnh, có công cụ hoàn chỉnh: CLI `vis`, LSP, formatter, REPL, trình quản lý gói `vis.toml`/`vis.lock`/`$VIS_HOME`, công cụ cập nhật `visup` ký Ed25519, playground WASM và extension VS Code.

Workspace Rust gồm 24 crate xếp 5 tầng DAG: parser/CST (`vis-syntax`), HIR/kiểu (`vis-hir`, `vis-types`), bytecode/VM/interpreter/runtime (`vis-bytecode`, `vis-vm`, `vis-interp`, `vis-runtime`), loader/pkg/up/host/plugin, CLI/LSP/formatter/REPL (`vis-cli`, `vis-lsp`, `vis-fmt`, `vish-edit`, `vish-term`). Website nằm ở `web/server/` và viết bằng chính ViScript (`main.vis` + `lib/*.vis`).

## 2. Thay đổi kiến trúc trọng tâm của `0.11.0`

### 2.1. Tài liệu và website một nguồn

- Toàn bộ tài liệu tiếng Việt nằm trong `docs/vi/`; tiếng Anh lõi `docs/en/`; Nhật/Trung/Hàn lõi `docs/ja|zh|ko/`; đặc tả chuẩn tắc (`SPEC.md`, `SPEC-lex.md`, `COMPATIBILITY.md`, `VISUP.md`, ADR) ở gốc `docs/`; lịch sử trong `docs/archive/`.
- Ba trang guide trên website (`tour`, `getting-started`, `common-errors`) không còn HTML nội dung tĩnh. Markdown tại `docs/<lang>/guide/<slug>.md` là **nguồn duy nhất** dùng chung cho GitHub và web.
- Server ViScript đọc Markdown khi có request, render bằng `web/server/lib/{content,markdown,ssr}.vis` vào shell chung `web/server/static/templates/guide.html`, cache theo URL trong bộ nhớ. Thiếu bản dịch thì fallback `vi`.
- Liên kết tương đối trong Markdown được viết lại khi render: nếu trỏ tới guide khác thì thành route web `/<lang?>/guide/<slug>`; nếu trỏ tới tài liệu/tệp kho khác thì thành link GitHub `blob`/`tree`.
- Chỉ thị ví dụ thân thiện GitHub: `<!-- vis:example id="..." -->` (chèn bài học từ `examples.json`) và `<!-- vis:embed title="..." -->` hoặc fence `vis embed` (ô chạy thử). Không còn `:::example{...}`.
- HTML tĩnh chỉ còn cho layout/ứng dụng: trang chủ, `playground`, `guide/mini-game`, `guide/reference` (sinh từ API) — mọi trang vẫn được SSR chèn i18n/code/JSON-LD.
- Danh sách ngôn ngữ + nhãn điều hướng nằm ở `web/server/i18n/languages.json` (build sinh `dist/languages.json` + `dist/i18n.json`). Thêm ngôn ngữ tài liệu chỉ cần: thêm `docs/<lang>/guide/*.md`, `web/server/i18n/<lang>.json` cùng tập khóa, và một mục manifest — không sửa renderer.
- Deploy production đóng gói thêm `docs/` vào image và đặt `DOCS_DIR=/app/docs`; build `vis-web-build --apply` kiểm link tĩnh + route động.

### 2.2. Quy trình agent

- **Agent 0 (Architect):** chốt đặc tả, ngữ nghĩa, API, phạm vi, phát hành; có thể chỉ trò chuyện, không đọc code. Nhận gói tự chứa như tệp này hoặc theo mẫu `agent/MAU-BAN-GIAO-A0.md`. Agent 0 chỉ trò chuyện không tự sửa repo; quyết định ghi vào sổ.
- **Agent 2 (Builder):** đọc repo, viết mã/test/tài liệu, chạy cổng thật, tách commit, báo cáo. Một phiên có thể kiêm nhiệm cả hai vai nhưng bắt buộc tách commit `[ST-00]` (docs/sổ) khỏi `[ST-###]` (mã/test) và nghiệm thu bằng cổng máy tái lập được.
- **Agent 1 (Gatekeeper) đã nghỉ.** Không còn bước duyệt tay của Agent 1; cổng máy thay thế: `./vis-dev gate --fast`, `web-sync-check`, `vis-docs-check`, `vis-state-check`, `report-check`, và `VIS_DIFF_N=100000 ./bin/vis-diff` khi chạm compiler/runtime/VM.
- **`antigravity-planner` không còn là Agent 0.** Kiểm tra 2026-12-18: binary `agy` chỉ còn model `gemini-4-hydrogen-{low,medium,high,xhigh}`; model `gemini-4-neon-high` không còn nên script cũ bị fallback sang hydrogen xhigh, không đủ vai Agent 0. Quyết định đề xuất: bỏ vai trò Agent 0 của nó; chỉ dùng như công cụ tham vấn tạm thời khi chủ dự án gọi tên rõ và khai báo model thực tế, không mặc định. Gói bàn giao chat-only thay thế là tệp này.
- **Subagent:** quy trình Beam + Iceman đã quá hạn và model free không còn; không bắt buộc fleet subagent. Task cơ học phiên chính tự làm; task kiến trúc nhạy cảm có thể giao subagent đọc-only nếu provider có model phù hợp, nhưng kết luận cuối luôn dựa trên đo/cổng của phiên chính. Không dùng Agent 1, không dùng `iceman-contributor-free` đã lỗi/bị huỷ.

## 3. Tài liệu và vận hành

- **Thứ tự nguồn sự thật:** code + test → `docs/SPEC-lex.md`/`docs/SPEC.md` → `agent/DECISIONS.md` → tài liệu thiết kế (`docs/ViScript-thiet-ke.md`).
- **Quy ước commit:** mọi commit viết tiếng Việt có dấu UTF-8; tách `[ST-00]` (docs/sổ/agent) khỏi `[ST-###]` (mã/test); merge `--ff-only` rồi dọn nhánh; không retag các tag đã phát hành `v0.1.0..v0.10.0`.
- **Luồng một việc:** chốt phạm vi + VD → nhánh `plan/<việc>` → sửa mã/test/docs → `./vis-dev gate --fast` (và `vis-diff 100k` nếu chạm lõi) → commit tách `[ST-###]`/`[ST-00]` → cập nhật `ACTIVE`/`STATE`/`báo cáo` → merge `--ff-only` → xoá nhánh.
- **Tài liệu điều khiển hàng ngày:** `AGENTS.md` (luật gốc), `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/BOI-CANH-NHANH.md`, `agent/MAU-BAN-GIAO-A0.md`; lịch sử tra `agent/archive/INDEX.md`. `agent/QUEUE.md` và `DECISIONS.md` rất lớn: chỉ đọc phần đuôi/ID liên quan, không nạp toàn bộ vào ngữ cảnh.
- **Bất biến phát hành:** `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `vis.lock`/store/up v2, `Value` 32B, 0 `unsafe`, 0 dependency Cargo ngoài mới (ngoại lệ lịch sử `regex-lite`), R8 ≤ 40 (hiện 37/40), tệp `src/` ≤ 1500 dòng (0 tệp > 1.000), không `vis migrate`.

## 4. Trạng thái kiểm chứng hiện tại

- `v0.11.0` local đã qua (trước đợt tinh gọn cuối này): `./vis-dev gate --fast` PASS, `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`, clippy workspace, `bin/vis-targets`, WASI suite 30/30 + sem 390/390, `vis-web-build --apply` PASS, docs/state/web-sync/report checks PASS. Bằng chứng lịch sử ở `agent/reports/R199-viscript.md`.
- Đợt tinh gọn hiện tại (Markdown web động + quy trình Agent 0/2) đã chạy lại: `vis test web/server/lib` (13/13), `vis check web/server/main.vis`, `bin/vis-web-build --apply`, server smoke các route `/guide/*` và bản dịch, `test/web-sync-check.py`, `vis-docs-check`, `vis-state-check`. `./vis-dev gate --fast` và `vis-diff 100k` chưa chạy lại sau khi chốt commit cuối — phải chạy trước khi tuyên bố hoàn tất phát hành.
- Chưa có bằng chứng 3-OS native/soak/fuzz dài cho `0.11.0`; không tuyên bố đã đạt Pre-Freeze đầy đủ nếu chưa chạy.

## 5. Quyết định cần Agent 0 (đề xuất kèm sẵn)

### Q1 — Tag local `v0.11.0`

**Chuyện gì:** tag annotated local `v0.11.0` đang trỏ một commit trước đợt tinh gọn cuối; tag chưa từng push remote.
**Lựa chọn:** (A) sau khi gate xanh, dời tag local `v0.11.0` sang commit cuối (an toàn vì chưa công bố); (B) giữ tag cũ và bump `0.11.1` cho đợt này; (C) để nguyên tag, không phát hành đợt này.
**Đề xuất:** **A** nếu coi đây vẫn là bản `0.11.0` chưa công bố; nếu đã lỡ chia sẻ tag/bản `v0.11.0` ra ngoài thì chọn **B**. Không bao giờ dời tag đã push.

### Q2 — Vai trò `antigravity-planner`

**Chuyện gì:** `agy` chỉ còn model hydrogen (`low/medium/high/xhigh`); không còn `neon`, nên vai Agent 0 dựa vào neon không còn đúng.
**Lựa chọn:** (A) bỏ hẳn vai Agent 0 của `antigravity-planner`, dùng chat-only handoff một tệp; (B) giữ làm công cụ tham vấn phụ, bắt buộc ghi rõ model hydrogen khi dùng; (C) tìm nhà cung cấp model khác thay thế.
**Đề xuất:** **A**; nếu cần thêm góc nhìn thì dùng **B** có kiểm soát, không để nó tự quyết thay Agent 0.

### Q3 — Phạm vi website

**Chuyện gì:** hiện website chỉ có 3 trang guide render từ Markdown (tour/getting-started/common-errors) cùng các trang ứng dụng tĩnh; các tài liệu chuyên đề khác vẫn chỉ trên GitHub.
**Lựa chọn:** (A) giữ phạm vi hiện tại; (B) mở thêm route web cho toàn bộ `docs/`; (C) chỉ thêm trang mục lục docs.
**Đề xuất:** **A** cho `0.11.0`; mở rộng sau `1.0.0` nếu người dùng cần.

### Q4 — Dọn sổ lịch sử lớn

**Chuyện gì:** `agent/QUEUE.md` (~1 MB), `agent/DECISIONS.md` (~1.8 MB), `agent/SO-NO.md` (~217 KB) còn lớn vì máy kiểm và báo cáo lịch sử tham chiếu.
**Lựa chọn:** (A) giữ nguyên các sổ này, chỉ cấm agent nạp toàn bộ và tinh gọn tài liệu hướng dẫn; (B) tách phần lịch sử sang kho riêng/cập nhật tooling.
**Đề xuất:** **A** trong ngắn hạn; cân nhắc **B** sau `1.0.0`.

## 6. Đề xuất thứ tự thực hiện (nếu Agent 0 đồng ý)

1. Chạy `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff`; sửa mọi lỗi.
2. Chốt Q1; nếu dời tag local thì làm sau gate xanh, trước khi push.
3. Cập nhật báo cáo/`ACTIVE`/`STATE`/`DECISIONS-INDEX`, tách commit `[ST-00]` và `[ST-###]`.
4. Xoá nhánh tạm, kiểm tra sạch worktree; chỉ push khi đủ điều kiện phát hành và được phép.

## 7. Phiếu trả lời Agent 0

- **Q1:** [ ] A dời tag local · [ ] B bump bản kế · [ ] C giữ nguyên
- **Q2:** [ ] A bỏ vai Agent 0 · [ ] B tham vấn phụ có ghi model · [ ] C tìm thay thế khác
- **Q3:** [ ] A giữ 3 guide · [ ] B mở toàn bộ docs · [ ] C thêm mục lục
- **Q4:** [ ] A giữ sổ lớn + cấm nạp toàn bộ · [ ] B tách lịch sử sang kho riêng

**Ghi chú tự do:**

```
...
```

## 8. Từ điển nhanh

- **Agent 0 / Architect:** người/agent chốt ngữ nghĩa, API, SPEC, phạm vi và phát hành; không cần đọc mã.
- **Agent 2 / Builder:** phiên thực thi đọc repo, sửa mã/test/tài liệu, chạy cổng.
- **`VD-xx`:** quyết định thiết kế (Decision) trong `agent/DECISIONS.md`; **`ST-xx`:** task trong `agent/QUEUE.md`; **`Rxx`:** báo cáo vòng trong `agent/reports/`.
- **`API-STD`:** danh mục hàm chuẩn công khai (`461` hàm / `29` module ở `0.11.0`); **`API-CODES`:** mã chẩn đoán `VSxxxx` ổn định (`59` mã, 5 ngôn ngữ).
- **`VBC1`:** định dạng bytecode phiên bản 2; **`vis.lock` v4:** định dạng lockfile không liệt kê `files[]`.
- **`Value` 32B:** kích thước `size_of::<Value>()` bất biến của runtime.
- **`vis-diff 100k`:** sinh 100.000 chương trình so sánh interpreter và VM, yêu cầu 0 lệch.
- **Cổng Pre-Freeze:** bộ kiểm 3 hệ điều hành + soak/fuzz + WASI/clippy trước phát hành chính thức.
