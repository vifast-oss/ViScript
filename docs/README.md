<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tài liệu ViScript

| Tệp | Nội dung | Ai nên đọc |
|---|---|---|
| [`SPEC-lex.md`](SPEC-lex.md) | Đặc tả từ vựng: token, literal, escape, nội suy, mã lỗi `VS01xx` | người viết lexer/parser, người cần biết cú pháp chính xác |
| [`SPEC.md`](SPEC.md) | Đặc tả ngôn ngữ đầy đủ: cú pháp, kiểu, quyền, CLI, ABI plugin, nền tảng (ST-309) | người dùng/người viết công cụ cần hành vi chuẩn tắc |
| [`ViScript-thiet-ke.md`](ViScript-thiet-ke.md) | Thiết kế ngôn ngữ: kiểu, đơn vị đo, hàm, module, lỗi, thư viện chuẩn | người đóng góp, người muốn hiểu “vì sao” |
| [`COMPATIBILITY-v1.md`](COMPATIBILITY-v1.md) | Hợp đồng ổn định & tương thích SemVer `1.x`: cái đóng băng, cái không cam kết, cái hoãn `v1.1+`/VS4, lộ trình `1.0.0-rc1 → 1.0.0 → 1.x` | người dùng, người viết công cụ, người phát hành (ST-386d / VD-435) |
| [`MIGRATION-v06-to-v1.md`](MIGRATION-v06-to-v1.md) | Hướng dẫn nâng cấp `v0.5.5`/`v0.6.0` → `v1.0.0`: cache tự vô hiệu, API đóng băng, tính năng Sóng 69, mục hoãn `v1.1+`, build & cài VS Code | người dùng nâng cấp từ `0.6`, người phát hành (ST-388d / VD-440) |
| [`MIGRATION-v1-to-v13.md`](MIGRATION-v1-to-v13.md) | Hướng dẫn nâng cấp `v1.0.x` → `v1.3.0` (additive-only): tổng hợp `v1.1`/`v1.2`/`v1.3`, `--v2-compat`, `--audit-caps`, và checklist chuẩn bị `v2.0.0` | người dùng nâng cấp dòng `1.x`, người phát hành (ST-402d / ADR-010) |
| [`ROADMAP-LONG-TERM.md`](ROADMAP-LONG-TERM.md) | Lộ trình phát triển dài hạn 4 chân trời (`v1.1.0` → `v1.2.0` → `v1.3.0` → `v2.0.0`/VS4), phân bổ toàn bộ 16 mục VS3, cổng ADR & mô hình vận hành tự trị (`VD-449`) | kiến trúc sư, người đóng góp, người lập kế hoạch phát hành |
| [`adr/`](adr/ADR-002-worker-p2b-4b.md) | Sổ ADR thiết kế hậu `v1.0.0`: [`ADR-002`](adr/ADR-002-worker-p2b-4b.md) (`P2b-4b` `ACCEPTED`), [`ADR-003`](adr/ADR-003-cmd-help-and-v11-scope.md) (`cmd --help`, `#119` `vis.lock` `deps`, `set[T]` `ACCEPTED` `VD-449`), [`ADR-004`](adr/ADR-004-http-landlock-v12.md) (`#83` HTTP `gzip`/async keep-alive, `#127` Landlock `ABI::V5` — `ACCEPTED` cho `v1.2.0`, `VD-452`), [`ADR-005`](adr/ADR-005-strict-caps-audit-v12.md) (`#43`/`#120`/`#33` `--audit-caps` opt-in — `ACCEPTED` cho `v1.2.0`, `VD-452`), [`ADR-006`](adr/ADR-006-cache-pkg-integrity-v12.md) (`#114` cache `source_hash`, `#118` pha 1 `yanked`/`vis pkg tree`/`verify` — `ACCEPTED` cho `v1.2.0`, `VD-458`), [`ADR-007`](adr/ADR-007-lsp-v2-vsix-v13.md) (LSP v2 cross-file `references`/`rename`, `quickfix`, `vis-vscode-check` — `ACCEPTED` cho `v1.3.0`, `VD-461`), [`ADR-008`](adr/ADR-008-stdlib-v13-time-crypto.md) (mở rộng `API-STD` thuần cộng `167 → 176`: `std.time` UTC + `std.crypto` — `ACCEPTED` cho `v1.3.0`, `VD-462`), [`ADR-009`](adr/ADR-009-fmt-doc-v13.md) (`vis fmt --normalize-space` opt-in & `vis doc` thư mục/`--public-only`/`cmd` — `ACCEPTED` cho `v1.3.0`, `VD-463`), [`ADR-010`](adr/ADR-010-v2-compat-vsix-v13.md) (`vis check --v2-compat`, `bin/vis-vscode-pack` `.vsix` tái lập & dogfooding `v1.3.0` — `ACCEPTED`, `VD-464`) | người đóng góp runtime/CLI/pkg/net/LSP/stdlib/fmt/doc, Agent 0 & Builder |
| [`doc-examples-allow.txt`](doc-examples-allow.txt) | Danh sách khối ví dụ trong thiết kế **chưa chạy được** (có lý do từng dòng) | người bảo trì `doc-examples` |

Quy ước: mọi khối ```vis trong `ViScript-thiet-ke.md` phải **chạy được** (kiểm bằng `./vis-dev doc-examples`), trừ khối có tên trong `doc-examples-allow.txt`.

Tài liệu điều khiển dự án (QUEUE, quyết định, báo cáo từng đợt) nằm ở [`../agent/`](../agent/).
