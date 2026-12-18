<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ROADMAP — dòng ViScript (bàn giao Agent 0/2)

> **Trạng thái hiện hành (`VD-945..963`, 2026-12-18)**: **`v0.11.0` ĐÃ PHÁT HÀNH** (tag annotated `v0.11.0` tại `aa3862e40`, đã push; GitHub Release `Latest` 14 asset ký Ed25519; web live `build-20261218133646`): tài liệu tiếng Việt là chuẩn, giữ đủ 5 ngữ; guide web là Markdown duy nhất trong `docs/<lang>/guide/`, render động; quy trình còn Agent 0 + Agent 2; language switcher/nav/hreflang/meta **SSR hoàn toàn** (bỏ `lang-detect.js`); GitHub link theo ngôn ngữ; admin dashboard theo múi giờ trình duyệt có tên IANA + chọn máy chủ/trình duyệt. **Đã có 3-OS native full + browser QA + soak 10 vòng + fuzz ngắn; chưa chạy soak 24h/fuzz 8h.** **Đích kế tiếp: `0.12.0` (tiếp tục `0.x`, chưa vội `1.0.0` — `VD-950`)**.

## 1. Hạng mục và mức thật

| Hạng mục | Trạng thái | Ghi chú |
|---|---|---|
| Ngôn ngữ & trình biên dịch | ỔN ĐỊNH | parser/CST, HIR, hệ kiểu, bytecode VBC1 v2, VM/interp |
| Thư viện chuẩn | ĐÓNG BĂNG 0.11 | `API-STD = 461/29`, `API-CODES = 59`; không thêm API nếu chưa có VD |
| CLI / DX / công cụ | ỔN ĐỊNH | `vis run/check/fmt/test/bench/doc/repl/bundle`, LSP, REPL |
| Gói & phát hành | ỔN ĐỊNH | `vis.toml`, `vis.lock` v4, `$VIS_HOME` store, `visup` v2, chữ ký Ed25519 |
| Web & playground | ĐÃ TINH GỌN 0.11 | guide render động từ `docs/`; trang chủ/playground/mini-game/reference tĩnh; 5 ngữ; manifest `i18n/languages.json`; ngôn ngữ SSR + GitHub link theo ngữ; admin theo múi giờ trình duyệt (`vis-tz`/`vis-tz-name`, chọn máy chủ/trình duyệt) |
| Tài liệu | ĐÃ TINH GỌN 0.11 | Việt canonical; `docs/en|ja|zh|ko` giữ lõi; `docs/archive` lịch sử; liên kết và cổng tự động |
| Kế hoạch `0.12.0` | ĐÃ CHỐT (`VD-950`) | `0.12-0` P0 TOCTOU fsio + flake/NIT LSP (`ST-1290`/`ST-1291`); `0.12-1` `path`/`path(x)` (`ST-1292`); `0.12-2` hiệu năng có đo (`ST-1293`); `0.12-3` web render toàn bộ docs (`ST-1287`) + DX `fmt`/LSP (`ST-1294`); chi tiết [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md) |
| Sóng bổ sung `0.12-5` (`VD-952`) | ĐÃ XONG 6/6 TASK + HARNESS + MỞ RỘNG | `ST-1297` PathLike (`219e71bab`), `ST-1298` tìm kiếm tài liệu web (`e9270fd63`), `ST-1299` hiệu năng + BENCHMARKS (`5cb26b675`/`1159e44c2`), `ST-1300` method sugar path (`097e6f490`), `ST-1301` LSP path (`273949819`), `ST-1302` PathLike stream (`7c9e378f7`), `ST-1303` harness cổng test (`fa8586fd8`), `ST-1304` PathLike join_all (`9ad5e074c`), `ST-1305` cache isolation net_server (`a5cd5b634`); gate/diff/web-build/docs/state/web-sync PASS trên `a5cd5b634`; giới hạn 10:00 JST 2026-12-19 |
| Sóng bổ sung `0.12-6` (`VD-953`..`VD-955`) | ĐÃ XONG 6/6 TASK | `ST-1306` `PathLike` SQLite (`282e9c2aa`), `ST-1307` LSP `documentLink` (`3efd57084`), `ST-1308` `vis doc --std --search` (`7f9f24ae2`), `ST-1309` `PathLike` cwd `proc.*` (`8b5f043de`), `ST-1310` LSP `semanticTokens/range` (`01a0e3f0f`), `ST-1311` LSP `source.organizeImports` (`584da5131`); API-STD 461/29, reference/docs 5 ngữ đồng bộ; cổng cuối trên `bd088ddc4`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, soak 10/10, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-7` (`VD-956`) | ĐÃ XONG 3/3 TASK | `ST-1312` REPL `:doc` khai báo phiên (`fd7ba338d`), `ST-1313` LSP `signatureHelp` phương thức (`935b0ad24`), `ST-1314` LSP `documentLink` URL (`e1ec81ddd`); `lsp_it` 240/240, `repl::pty_tests` 9/9; cổng cuối trên `1f628b2b7`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-8` (`VD-957`) | ĐÃ XONG 1/1 TASK | `ST-1315` REPL Tab hoàn thành đối số `:doc` (`f02d0aea1`); `repl::completion_tests` 2/2; docs CLI 5 ngữ/SPEC; cổng cuối trên `0ecf972f8`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-9` (`VD-958`) | ĐÃ XONG 2/2 TASK | `ST-1316` `explain --search` AND (`d84b7f562`), `ST-1317` `doc --std --search` AND (`cae7400d5`); `cli_it` 2/2; docs 5 ngữ/SPEC/COMPATIBILITY; cổng cuối trên `482d7fba0`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-10` (`VD-959`) | ĐÃ XONG 1/1 TASK | `ST-1318` `vis explain --search` tìm thêm `cause`/`fix` `--long` (`70eca5ecb`); `cli_it` PASS; docs 5 ngữ/SPEC/COMPATIBILITY; cổng cuối trên `929a098ba`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, soak 10/10 PASS, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-11` (`VD-960`) | ĐÃ XONG 2/2 TASK | `ST-1319` `PathLike` cmd `proc.*` (`585d1923d`), `ST-1320` LSP completion module path `use`/`from` (`8052522db`); `lang_it` 8/8, test LSP PASS; API/reference/docs 5 ngữ đồng bộ; cổng cuối trên `02f08c496`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, soak 10/10 PASS, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-12` (`VD-961`) | ĐÃ XONG 1/1 TASK | `ST-1321` `vis doc --std --methods` 85 phương thức lõi (`9b9381caa`); test `cli_it` PASS; docs 5 ngữ/SPEC/COMPATIBILITY; cổng cuối trên `56d970129`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-13` (`VD-962`) | ĐÃ XONG 2/2 TASK | `ST-1322` `doc --std --methods --module <receiver>` (`c648c6b71`), `ST-1323` LSP `workspace/symbol` query CI/AND (`b4c1e4b38`); test `cli_it` 2/2, `workspace_symbol` 7/7; docs 5 ngữ/SPEC/COMPATIBILITY; cổng cuối trên `b371d26d1`: gate --fast, vis-diff 100k lech=0, clippy workspace, web-build, soak 10/10, docs/state/report/web-sync PASS |
| Sóng bổ sung `0.12-14` (`VD-963`) | ĐÃ XONG 1/1 TASK | `ST-1324` LSP `foldingRange` gộp cụm chú thích `kind:"comment"` (`181efaf22`); test `lsp_folding_range_khoi_chu_thich` PASS; docs LSP/SPEC/COMPATIBILITY; cổng cuối sau `[ST-00]` |
| Tiến độ 0.12.0 | ĐANG TRIỂN KHAI | DONE trên main: `ST-1290` (TOCTOU fsio), `ST-1291` (flake chunked; NIT LSP → `ST-1295`), `ST-1292` (`path`/`path(x)`), `ST-1294` (`fmt` MsgId + LSP docs), `ST-1287` (web render 151 tài liệu docs + canonical/hreflang/sitemap), `ST-1293` (fast-path concat interp; `str_concat` −81%). `ST-1296` (fuel/runtime server web) DONE (`a97cc5c28`/`VD-951`); `ST-1295` (NIT LSP cấp tệp) DONE (`427941b2f`, 232/232 LSP); các task mã 0.12.0 đã DONE; chưa bump/phát hành `0.12.0`. |
| Backlog sau 0.12.0 | ĐÃ GHI NHẬN | `ST-1288` tách lịch sử QUEUE/DECISIONS/SO-NO + tooling; `ref/weak` đề xuất chuyên đề `0.13.0` sau ADR |
| Kiểm thử & cổng | XANH (local + 3-OS) | gate --fast, vis-diff 100k, clippy, vis-targets/WASI, 3-OS full (`mps`/`psvn`/`ps`), browser QA `agent-browser`, soak 10 vòng, fuzz parser 300s/lex 60s, release staging, web-sync/docs/state/report-check |
| Quy trình agent | ĐÃ TINH GỌN 0.11 | còn Agent 0 + Agent 2; Agent 1 nghỉ; bàn giao chat-only một tệp |

## 2. Việc tiếp theo — `v0.12.0` (tiếp tục `0.x`, chưa vội `1.0.0` — `VD-950`)

1. **0.12-0 An toàn & ổn định (P0) — DONE:** `ST-1290` vá TOCTOU symlink đọc `fsio` (`f82bca1c3`); `ST-1291` triệt flake `st972_chunked...` (`055e9f2e9`); NIT top-level HIR/LSP xử lý ở `ST-1295` (`427941b2f`).
2. **0.12-1 Ngôn ngữ/kiểu (P1) — DONE:** `ST-1292` hoàn thiện `path(str) -> path` + thống nhất kiểu `path` (`207677cd9`).
3. **0.12-2 Hiệu năng có đo (P1) — DONE:** `ST-1293` fast-path nối chuỗi tại chỗ ở interp (`713feb37f`, `str_concat` 72,559→13,770 ms, 12 bài stdout parity, không hồi quy >2%); `set_ops`/`json_roundtrip`/`map_build` và `docs/BENCHMARKS.md` để lát đo yên tĩnh sau.
4. **0.12-3 Web/DX (P2) — DONE:** `ST-1287` render website toàn bộ `docs/` (`29c1ae68d`, 151 tài liệu) + `ST-1294` DX `vis fmt` có `MsgId` 5 ngữ + `docs/vi/lsp-jsonrpc.md` (`307634aa6`).
5. **0.12-4 Phát hành:** `ST-1296` fuel/runtime server web dài hạn đã xử lý (`a97cc5c28`/`VD-951`); mở task riêng khi tới pha Pre-Freeze/release `0.12.0`; chạy đủ cổng bắt buộc, bump `0.11.0 → 0.12.0`, release asset 4 host + ký Ed25519 + deploy web; không retag `v0.1.0..v0.11.0`.
6. **Không làm trong 0.12.0:** `ref[T]/weak[T]` (chuyên đề `0.13.0` sau ADR), `datetime/instant` (không triển khai trong `0.x`; giữ `std/time` epoch int UTC), `Future/Iterator` tổng quát/`select {}`/thêm module std diện rộng, `ST-1288` (backlog sau 0.12), soak 24h/fuzz 8h dài (để dành cho mốc `1.0.0`). Chi tiết đầy đủ ở [`KE-HOACH-0.12.0.md`](KE-HOACH-0.12.0.md).
7. **Điều kiện mở `1.0.0` (sau này):** hoàn tất 0.12.0 + chu kỳ dùng thử 0.x; chốt các quyết định mở; chạy đủ soak 24h/fuzz 8h + 3-OS native + WASI/clippy/`vis-diff` trên đúng commit phát hành. Giữ bất biến công khai (`API-STD`, `API-CODES`, `VBC1`, lock v4, `Value` 32B, 0 `unsafe`, 0 dep mới) và quy trình Agent 0/2; mọi thay đổi ngữ nghĩa/API/SPEC qua Agent 0; không hồi sinh quy trình đã bỏ.

## 3. Bất biến

- **Bất biến**: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dep Cargo ngoài mới (trừ `regex-lite` lịch sử), `R8 ≤ 40` (hiện 37/40), R1 cứng 1500 dòng, 0 tệp >1.000 dòng trong `crates/*/src`; không `vis migrate`, không retag `v0.1.0..v0.10.0`.
- **Bất biến tài liệu**: `docs/` là nguồn duy nhất cho GitHub và website; không thêm lại bản dịch HTML nội dung guide tĩnh; commit viết tiếng Việt có dấu, tách `[ST-00]` khỏi `[ST-###]`.

Lịch sử lộ trình dài (0.1–0.10, từng sóng) nằm ở [`archive/state/ROADMAP-2026-12-18.md`](archive/state/ROADMAP-2026-12-18.md).
