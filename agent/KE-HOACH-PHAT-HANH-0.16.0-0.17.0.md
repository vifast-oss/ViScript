<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# KẾ HOẠCH CHUỖI PHÁT HÀNH `0.x` — `v0.16.0` → `v0.17.0` (và `0.x` tiếp nếu kịp) tới 2026-12-28

> **Trạng thái**: đang triển khai theo yêu cầu trực tiếp của chủ dự án (2026-12-25, `VD-1056`); **không dùng `1.0.0`** (`VD-1054`). Mọi phát hành trong chuỗi đều là `0.x` tăng dần, chỉ tag annotated đúng phiên bản, không retag `v0.1.0..v0.15.0` hoặc bất kỳ tag đã phát hành.
> **Mốc dừng**: **10:00 JST thứ Hai 2026-12-28** (cùng quy ước các chu kỳ trước). Tới mốc thì dừng, tổng kết trung thực; không phát hành dở dang, không tuyên bố cổng chưa chạy.

## 1. Mục tiêu

- Tiếp tục **lên kế hoạch và triển khai các bản phát hành thật** (tag + GitHub Release + web deploy + E2E) thay vì chỉ gom tính năng chưa phát hành.
- Bản đầu tiên trong chuỗi: **`v0.16.0`** từ `main` hiện tại (`ST-1449`..`ST-1479`: HTTP bytes/multipart, tối ưu json/toml/stream, sửa INI, lint fix L003, khoá hằng đóng băng, fuzz/soak/3-OS — additive, không `vis migrate`).
- Sau `v0.16.0`, nếu còn thời gian: tối thiểu một chu kỳ **`v0.17.0`** có thay đổi thực chất (tính năng/hardening/hiệu năng + bằng chứng mới), rồi `v0.18.0`… nếu còn đủ thời gian và phạm vi an toàn. Mỗi bản đều qua cổng Pre-Freeze riêng và cập nhật sổ/tài liệu/web.
- Không phát hành `1.0.0` dưới bất kỳ hình thức nào; không đổi lịch sử/tag cũ.

## 2. Nguyên tắc phát hành (lặp cho từng bản `0.x`)

1. **Chốt phạm vi + `VD`**: mô tả thay đổi, rủi ro, non-goal trung thực; API/ABI/format đổi (nếu có) kèm ADR + đồng bộ `API-STD`/reference 5 ngữ/SPEC/COMPATIBILITY/upgrade guide.
2. **Bump + tài liệu**: `Cargo.toml`/`Cargo.lock`, `web/server/vis.toml`, `editors/vscode/package.json`, hằng test phiên bản, `vis-host-wasm/Cargo.lock`, nhãn `PHIEN_BAN` + khoá cache ghim mới; README/docs 5 ngữ, `CHANGELOG.md`, `COMPATIBILITY.md`, `SPEC.md`, `VISUP.md`, upgrade guide, static web index/reference 5 ngữ (version + ngày + URL tải + số API), `editors/vscode/README.md`.
3. **Cổng Pre-Freeze trên đúng commit phát hành**:
   - `bin/vis-state-check`, `bin/vis-docs-check`, `test/web-sync-check.py`, `test/report/check_report.py --all`, `test/report/gen_decisions_index.py --check`, `./vis-dev doc-examples`.
   - `./vis-dev gate --fast`, `cargo clippy --workspace --all-targets -- -D warnings`, `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`), `cargo test --workspace --no-fail-fast`, `bin/vis-targets --wasm`.
   - 3-OS native full trên đúng commit: Linux local, macOS `bin/vis-gate-macos --full`, Windows `bin/vis-gate-windows --full` (đồng bộ `mps`/`psvn` bằng fast-forward trước).
   - `bin/vis-web-build --apply` (wasm + search-index + ngân sách), browser QA khi đổi web, soak 10 vòng trên đúng commit, fuzz ngắn parser/lex nếu chưa có trên commit đó.
   - Ghi log ngoài repo `/home/ps/vislogs/`, hash ghim trong journal; nói rõ mục chưa chạy (soak 24h/fuzz dài chỉ tuyên bố khi thực chạy).
4. **Phát hành**: build 4 host + VSIX bằng `bin/vis-release`/`bin/vis-vscode-pack`, lắp + ký Ed25519 14 asset (`bin/vis-release-assets --sign --require-sign`), tag annotated `vX.Y.Z`, push thường `main` + tag, tạo GitHub Release `Latest` 14 asset, tải lại verify 13/13 + E2E cài live, deploy web + live check 5 ngữ/reference/wasm/search-index.
5. **Sau phát hành**: cập nhật `ACTIVE/STATE/ROADMAP/BOI/QUEUE/DECISIONS-INDEX`, viết journal + báo cáo `R###`, xác nhận checkers xanh, merge `--ff-only` nhánh `plan/...` rồi xoá nhánh. Không retag; lỗi sau phát hành xử lý bằng bản `0.x` kế tiếp.

## 3. Chuỗi dự kiến

| Bản | Mốc dự kiến | Phạm vi chính | Trạng thái |
|---|---|---|---|
| `v0.16.0` | 2026-12-25 | `main` hiện tại (`ST-1449`..`ST-1479`): `http.get_bytes*` sync+async reactor, `http.parse_multipart` (filename*/obs-fold/CTL), tối ưu `stream.fold`/`json.get_path*`/`toml.decode`/`toml.encode`, sửa INI, `vis lint --fix` L003, khoá hằng đóng băng, fuzz/soak/3-OS bằng chứng; `API-STD = 597/35` | **ĐÃ PHÁT HÀNH** 2026-12-25 (`e9cd19a34`, tag `751e366f…`, Release Latest 14 asset, web `build-20261225095419`) |
| `v0.17.0` | 2026-12-25..28 | `http.request_bytes`/`http.request_bytes_timeout` (request thân nhị phân, `Result[HttpRespBytes, Error]` `{status, headers, body: bytes}`, mọi mã HTTP, không redirect, H1/H2 sync + async reactor, cap fail-closed); `API-STD = 599/35`; `VD-1058`, `ADR-048`, `ST-1482`..`ST-1484`; đủ cổng Pre-Freeze + phát hành đầy đủ | **ĐANG LÀM** |
| `v0.18.0`+ | chỉ khi còn thời gian trước 10:00 JST 2026-12-28 | Bản `0.x` nhỏ, an toàn; không mở rộng quá khả năng kiểm chứng | TUỲ THỜI GIAN |

## 4. Ứng viên `v0.17.0` (chọn sau khi `v0.16.0` phát hành)

- Hoàn thiện bề mặt `http.parse_multipart` / `http.get_bytes*` còn thiếu (ví dụ trả thêm trạng thái/header, phần nhị phân bằng API mới) nếu thiết kế gọn và có ADR.
- Bổ sung ngôn ngữ/công cụ có giá trị thực tế, rủi ro kiểm soát được (ví dụ `@cfg`/`@json`, labeled break/continue, named/default args cho std, cải thiện LSP/REPL/lint/fmt) — mỗi mục chỉ làm khi đủ test + 5 ngữ tài liệu.
- Tối ưu hiệu năng đo được (A/B xen kẽ, p95/median, không hồi quy >10%), hoặc hardening/fuzz các bề mặt còn thiếu (HTTP/2, TLS, plugin ABI, VBC1).
- Không đưa vào bản phát hành mục chưa chốt/không kịp kiểm chứng; ghi non-goal trung thực.

## 5. Rủi ro & dừng khẩn cấp

- **Thiếu thời gian trước mốc dừng**: không tag bản chưa đủ cổng; dừng ở bản đã phát hành gần nhất, cập nhật sổ + tổng kết.
- **Flake cổng**: ghi log thật, cô lập + sửa gốc nếu kịp; không che giấu, không bỏ qua cổng.
- **Trôi tài liệu/web**: mọi bản phát hành phải đồng bộ 5 ngữ/reference/static web/state; checkers xanh trước tag.
- **Sai phạm vi/breaking ngoài ý muốn**: dừng, thêm ADR + ghi upgrade guide; không `vis migrate`; giữ `Value` 32B, 0 `unsafe`, không dep Cargo mới ngoài ngoại lệ lịch sử.
