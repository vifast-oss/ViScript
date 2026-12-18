<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-945..VD-949` · **`v0.11.0` ĐÃ PHÁT HÀNH** · GitHub Release Latest 14 asset · web live `build-20261218133646` · API-STD 461/29 module · `1687` QUEUE (cuối `ST-1289` DONE) · ĐÍCH: `1.0.0`)

> **Khởi động nhanh (Agent 0 + Agent 2)**: đọc tệp này → [`ROADMAP.md`](ROADMAP.md) → [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) → đuôi [`QUEUE.md`](QUEUE.md) nếu cần. Không đọc toàn bộ `QUEUE.md`/`DECISIONS.md` (> 1 MB); lịch sử tra [`archive/INDEX.md`](archive/INDEX.md). Luật gốc ở [`../AGENTS.md`](../AGENTS.md).

## 1. Tóm tắt hiện hành

- **Bản phát hành**: **`v0.11.0` ĐÃ PHÁT HÀNH** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519: https://github.com/vifast-oss/ViScript/releases/tag/v0.11.0; website https://viscript.vifast.org/ đã deploy `build-20261218133646`). Đây là bản dọn tài liệu Việt-first giữ 5 ngữ, đưa nội dung web về một nguồn Markdown `docs/<lang>/guide/`, tinh gọn quy trình còn **Agent 0 + Agent 2** (Agent 1 đã nghỉ; `antigravity-planner` không còn là Agent 0 — xem `AGENTS.md`), admin dashboard theo múi giờ trình duyệt (`vis-tz`/`vis-tz-name`, chọn máy chủ/trình duyệt) và website ngôn ngữ SSR + nút GitHub theo ngôn ngữ (`ST-1289`/`VD-947`).
- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ lịch sử duy nhất `regex-lite`), **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 883 dòng (`crates/vis-up/src/self_cmd.rs`)**, 0 tệp >1.000 dòng, R1 cứng 1500, `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`.
- **Tài liệu & web**: `README.md`/docs Việt là chuẩn; `README.en|ja|zh|ko.md` và `docs/en|ja|zh|ko/` giữ đủ 5 ngữ; guide web (`tour`, `getting-started`, `common-errors`) là Markdown duy nhất ở `docs/<lang>/guide/*.md`, render động bằng `web/server/lib/{content,markdown,ssr}.vis` vào shell `web/server/static/templates/guide.html`; 15 tệp HTML nội dung tĩnh đã xoá; manifest ngôn ngữ ở `web/server/i18n/languages.json`.
- **Cổng gần nhất**: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`; browser QA local `agent-browser` PASS; **3-OS native full PASS** (`mps` macOS + `psvn` Windows + `ps` Linux, commit `bff11fa59`); clippy/targets/WASI `390/390` + suite `30/30` + conformance `404×2`; release staging `vis 0.11.0`; soak 10/10 vòng; fuzz parser 300s + lex 60s 0 vi phạm; `vis-web-build --apply`, `web-sync-check`, `docs-check`, `state-check`, `report-check --all` PASS; GitHub Release `Latest` 14 asset tải lại verify `SHA256SUMS` 13/13 + install E2E live PASS; web deploy `build-20261218133646` live 5 ngữ/SSR/wasm khớp local PASS. Bằng chứng chi tiết trong [`reports/R201-viscript.md`](reports/R201-viscript.md), [`reports/R200-viscript.md`](reports/R200-viscript.md) và nhật ký [`JOURNAL/2026-12-18-v0.11.0-release.md`](JOURNAL/2026-12-18-v0.11.0-release.md). **Chưa chạy soak 24h / fuzz 8h — không tuyên bố hoàn tất bộ cổng phát hành đầy đủ.**
- **Việc kế**: giữ bất biến công khai tiến tới `1.0.0`; mọi thay đổi ngữ nghĩa/API cần Agent 0 chốt theo handoff chat-only. A0 đã chốt Q1–Q4 tại `VD-945`: dời tag local `v0.11.0` (đã xác nhận chưa chia sẻ + remote không có tag), bỏ vai Agent 0 của `antigravity-planner`, giữ phạm vi 3 guide web, giữ sổ lớn + mở backlog `ST-1287` (mở rộng docs sau 1.0.0) và `ST-1288` (tách lịch sử/tooling sau 1.0.0). Đã push `main` + tag `v0.11.0` (`VD-948`) và phát hành GitHub Release `Latest` 14 asset + deploy web `build-20261218133646` (`VD-949`); không retag tag `v0.11.0` đã công bố, không đụng `v0.1.0..v0.10.0`. `ST-1289`/`VD-947` bổ sung SSR ngôn ngữ (bỏ `lang-detect.js`), GitHub link theo ngữ và admin timezone nâng cấp; gate + `vis-diff 100k` chạy lại trên commit cuối trước khi dời tag local.

## 2. Quy trình đang áp dụng

| Vai | Quyền | Ghi chú |
|---|---|---|
| **Agent 0** (Architect) | chốt SPEC/ngữ nghĩa/API, duyệt phát hành, nhận gói bàn giao tự chứa | có thể là chat-only, không cần đọc code; dùng [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) hoặc [`MAU-BAN-GIAO-A0.md`](MAU-BAN-GIAO-A0.md) |
| **Agent 2** (Builder) | viết mã/test/docs, chạy cổng, tách commit, báo cáo | một phiên có thể kiêm nhiệm nhưng phải tách `[ST-00]` khỏi `[ST-###]` |
| **Cổng máy** | nghiệm thu thay Agent 1 (đã nghỉ) | `./vis-dev gate --fast` + `web-sync`/`docs-check`/`state-check`; `vis-diff 100k` nếu chạm compiler/runtime/VM |

## 3. Lịch sử

Bảng điều khiển dài cũ (fleet subagent, danh sách nhánh đã xoá, chi tiết từng sóng 0.1–0.10) nằm ở [`archive/state/ACTIVE-2026-12-18.md`](archive/state/ACTIVE-2026-12-18.md); không sửa archive (`VD-142`).
