<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-945..VD-1004` · **`v0.12.0` Pre-Freeze, chờ tag/push/release** · `v0.11.0` bản công khai hiện hành · API-STD 461/29 module · `1766` QUEUE (cuối `ST-1368` DONE) · kế tiếp `v0.13.0` theo `VD-1001`)

> **Khởi động nhanh (Agent 0 + Agent 2)**: đọc tệp này → [`ROADMAP.md`](ROADMAP.md) → [`BOI-CANH-NHANH.md`](BOI-CANH-NHANH.md) → đuôi [`QUEUE.md`](QUEUE.md) nếu cần. Không đọc toàn bộ `QUEUE.md`/`DECISIONS.md` (> 1 MB); lịch sử tra [`archive/INDEX.md`](archive/INDEX.md). Luật gốc ở [`../AGENTS.md`](../AGENTS.md).

## 1. Tóm tắt hiện hành

- **Bản công khai hiện hành vẫn là `v0.11.0`** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519; web live `build-20261218133646`) cho tới khi `v0.12.0` thực sự được tag/push/release/deploy.
- **`v0.12.0` Pre-Freeze (`VD-1000`)**: đã hoàn tất `0.12-0..0.12-3` + 46 sóng bổ sung `0.12-5..0.12-50` (`VD-950..VD-999`, `ST-1287`, `ST-1290..1360`) và sóng phát hành `0.12-4` (`VD-1000`, `ST-1361..1368`): bump đồng bộ `0.12.0` (workspace/wasm/VS Code/web), nhãn cache `0.12.0+v012-2026-12-19-0.12-pathlike-docs-lsp-repl`, khoá cache `e0303eda…`, tài liệu nâng cấp/CHANGELOG/COMPATIBILITY/SPEC/README/docs/web 5 ngữ. Bản kế hoạch kế tiếp: [`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md) (`VD-1001`, trọng tâm `ref[T]`/`weak[T]` sau ADR-034, chờ Agent 0 Q1–Q5). Kế hoạch 0.12: [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md).
- **Kiến trúc & Chất lượng kho**: **24/24 workspace crate**, **5 tầng DAG**, **0 `unsafe`**, **0 dep Cargo ngoài mới** (ngoại lệ lịch sử duy nhất `regex-lite`), **`size_of::<Value>() == 32`**, **`R8 = 37/40`**, **max `src/` 985 dòng (`crates/vis-lsp/src/features/goi_y.rs`)**, 0 tệp >1.000 dòng, R1 cứng 1500, `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`; không `vis migrate`.
- **Tài liệu & web**: `README.md`/docs Việt là chuẩn, giữ đủ 5 ngữ (`en/ja/zh/ko`); guide web là Markdown `docs/<lang>/guide/*.md`; toàn bộ `docs/` render động qua `/docs[/<rel>]` + `/<lang>/docs[/<rel>]` (fallback `vi`, canonical/hreflang/sitemap động) bằng `web/server/lib/{content,markdown,ssr}.vis`; manifest ngôn ngữ ở `web/server/i18n/languages.json`; nav/language switcher/hreflang/meta/`Content-Language` SSR, GitHub link theo ngôn ngữ, admin timezone trình duyệt (`vis-tz`/`vis-tz-name`, chọn máy chủ/trình duyệt).
- **Cổng Pre-Freeze `0.12.0` đã chạy** (bằng chứng chi tiết [`reports/R202-viscript.md`](reports/R202-viscript.md), log `/home/ps/vislogs/release-v0.12.0/`):
  - Local: `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (85.3s, seed `3523158054`); `cargo clippy --workspace --all-targets -- -D warnings` PASS; `bin/vis-targets` + `--wasm` PASS (WASI sem `390/390`, suite `30/30`, conformance `404×2`); `bin/vis-web-build --apply` PASS (wasm `ec953d0f…`, gzip-9 `2.018.200 B`, search-index 152 tài liệu/5 ngữ); `bin/vis-soak` **10/10 vòng OK** (853s); fuzz parser 300s **37.662.577 ca** + lex 60s **5.987.584 ca**, 0 vi phạm/0 hỏng; browser QA `agent-browser` PASS (redirect/SSR/tour/playground/docs 5 ngữ/search 8 kết quả/admin timezone/0 lỗi console); `vis-vscode-check` OK v0.12.0; `vis-release-assets --self-test` PASS; docs/state/report/decisions-index/web-sync/dag PASS.
  - 3-OS: macOS `mps` full lần 2 **PASS** trên `54fad90ef` (sau khi sửa flake timeout `ST-1367`/`VD-1003`, log `gate-macos-full2.log` sha256 `27cd2aa4…`); Windows `psvn` targeted 3 test **PASS** trên `e450062c9` (sau khi sửa tương thích Windows `ST-1368`/`VD-1004`, log `win-targeted.log` sha256 `8afe9082…`); full gate cuối 3-OS trên commit chốt đang hoàn tất.
  - **Chưa chạy soak 24h / fuzz 8h — không tuyên bố hoàn tất bộ cổng phát hành đầy đủ.**
- **Việc còn lại của `0.12.0`**: full gate cuối 3-OS trên commit chốt; build 4 host + VSIX + ký Ed25519 14 asset (`ST-1365`); tag annotated `v0.12.0`, push thường `main` + tag, GitHub Release `Latest`, tải lại verify + E2E cài live, deploy web `--apply` + live check 5 ngữ/wasm/healthz (`ST-1366`); ghi bằng chứng phát hành vào `R202`/journal/`VD-1005`/`ACTIVE`/`STATE`/`ROADMAP`/`BOI`. Nếu phát hiện lỗi Pre-Freeze không sửa an toàn được: giữ `v0.11.0` là bản công khai, ghi rõ lý do, không tag/push/release `0.12.0`.
- **Quyết định mới**: `VD-1001` kế hoạch `0.13.0` (`agent/KE-HOACH-0.13.0.md`, 4 sóng `0.13-0..0.13-3`, chưa code trước ADR-034); `VD-1002` đổi mặc định `antigravity-planner`/`agy` sang `gemini-helium-xhigh` (vẫn ghi model thực tế, không phải Agent 0, vẫn override `AGY_PLAN_MODEL`); `VD-1003` nới timeout fixture cây cháu cho macOS; `VD-1004` sửa tương thích Windows cho `path.join_all`/`join` và `sua_lien`.
- **Quy trình**: Agent 0 (chat-only handoff một tệp) + Agent 2 (Builder); Agent 1 đã nghỉ; `antigravity-planner`/`agy` không còn vai Agent 0; commit tách `[ST-###]`/`[ST-00]`, tiếng Việt có dấu; không retag `v0.1.0..v0.11.0` (và không retag `v0.12.0` sau khi công bố).

## 2. Bảng trạng thái nhanh

| Hạng mục | Trạng thái | Bằng chứng / tệp |
|---|---|---|
| `v0.11.0` công khai | Đã phát hành, giữ nguyên | tag `aa3862e40`; Release Latest 14 asset; web `build-20261218133646` |
| `v0.12.0` sóng `0.12-0..50` | DONE (`VD-950..999`) | `QUEUE.md` các hàng `ST-1287`, `ST-1290..1360`; `KE-HOACH-0.12.0.md` |
| `v0.12.0` sóng `0.12-4` | Pre-Freeze local PASS; remote/asset/release đang chạy | `VD-1000..1004`; `ST-1361..1368`; `reports/R202-viscript.md`; `/home/ps/vislogs/release-v0.12.0/` |
| `v0.13.0` kế hoạch | Đã lập, chờ Agent 0 Q1–Q5 | [`KE-HOACH-0.13.0.md`](KE-HOACH-0.13.0.md) (`VD-1001`) |
| `ST-1288` tách sổ/tooling | BLOCKED (backlog sau 0.12.0) | xem `QUEUE.md`/`VD-950` |

> **Lịch sử**: xem [`archive/state/ACTIVE-2026-12-18.md`](archive/state/ACTIVE-2026-12-18.md), [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md), [`archive/INDEX.md`](archive/INDEX.md); báo cáo trước [`reports/R201-viscript.md`](reports/R201-viscript.md).
