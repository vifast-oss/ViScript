<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R46 — Báo cáo chính thức ViScript (Sóng 107 · phát hành v0.1.0)

- **Round:** R46
- **HEAD (nguồn sự thật báo cáo):** `0c1d87821fb34a268dc809b7a03f6713910f7526` (tag annotated `v0.1.0`, `origin/main`)
- **Ngày:** 2026-12-08
- **Phạm vi:** Sóng 107 (`ST-416a..d`) tái đặt bản phát hành công khai đầu tiên về `v0.1.0`, tối ưu cấu trúc kho, xuất bản GitHub Release duy nhất.

## 1. Tóm tắt điều hành

Sóng 107 hợp nhất workspace 24 crate vào `crates/` (giữ `vis-host-wasm` tách biệt), tách `gc_tests`, giảm R8 xuống 37/40, gỡ CLI di trú `v1→v2`/`--v2-compat` thừa, dọn log lưu trữ pre-v0.4.0, tinh gọn `docs/`, thêm CI GitHub Actions, đồng bộ phiên bản về `0.1.0`, rồi xuất bản GitHub Release `v0.1.0` (`Latest`) với E2E ps/psvn PASS. Không có `unsafe`, không thêm dependency Cargo ngoài mới.

## 2. Mốc phát hành

| Mốc | Giá trị |
|---|---|
| Tag/commit | `v0.1.0` @ `0c1d87821fb34a268dc809b7a03f6713910f7526` |
| GitHub Release | https://github.com/vifast-oss/ViScript/releases/tag/v0.1.0 (**Latest**, duy nhất) |
| `gh release list` | chỉ 1 bản: `ViScript v0.1.0` — `Latest` — `v0.1.0` |

## 3. Bảng số liệu tái lập được

| Chỉ số | Giá trị |
|---|---|
| Hàng QUEUE (phủ đủ báo cáo) | 763 |
| SO-NO | `0 mở / 211 đóng / 0 chuyển VS3 / 3 không làm / 1 điều hướng = 215` (`0 VS3`) |
| Kiến trúc | 24 crate / 5 tầng DAG |
| `unsafe` | 0 |
| R8 (tệp test .rs cấp 1 workspace) | 37/40 |
| BLOCK_COUNT (doc-examples khối vis/vish) | 31 |
| API-STD / API-CODES | 176 / 57 |
| VBC1 VERSION / ABI plugin | 2 / V2=2 (tương thích V1) |
| `size_of::<Value>()` | 32 |
| Pre-Freeze v0.1.0 (ST-416c, `34162bf7`) | 8/8 PASS (gate --fast ps+psvn, clippy -D warnings, dag+vscode-check+rules, wasm 390/390+28/28+400x2, vis-diff 100k lech=0, worker_leak 50k 0 rò, staging vis/visup/vscode-pack) |

## 4. Nội dung kỹ thuật chính (ST-416a..d)

- **ST-416a (`dcc9f115`)**: hợp nhất `vis-host-linux` vào `crates/`; tách `crates/vis-core/src/value/gc_tests.rs` (0 tệp `src/` > 1000 dòng); gom plugin-host/net_it giảm R8 40→37; gỡ `vis migrate`/`--v2-compat` CLI và test liên quan.
- **ST-416b (`c0a7512d`)**: dọn `agent/archive/journal-pre-v040/`; làm sạch `test/gate/r7-legacy-logs.txt`; tinh gọn `docs/` (thêm `COMPATIBILITY.md`, gỡ 9 tài liệu chuyển tiếp), cập nhật `docs/SPEC.md`/`docs/README.md`; thêm `.github/workflows/ci.yml`.
- **ST-416c (`34162bf7`)**: đồng bộ phiên bản `0.1.0` (workspace + 2 lockfile + VSCode + test version), gọn `PHIEN_BAN` cache (`+v010-2026-12-08`) và repin hash; cập nhật CHANGELOG/README/CHEAT-SHEET/VISUP/editors README.
- **ST-416d**: đóng gói 9 asset từ tag `v0.1.0` (`0c1d8782`), xuất bản GitHub Release `Latest` duy nhất, E2E ps/psvn PASS, nộp R46.

## 5. E2E phát hành (v0.1.0)

- **ps (Linux x86_64)**: install.sh `--version 0.1.0 --no-modify-path` từ release thật; `visup 0.1.0`; `visup update stable --dist-server .../download/v0.1.0` PASS; `visup default stable`; `vis 0.1.0`; kịch bản (set/stream/dyn Show + spawn/chan(0) rendezvous, `VIS_WORKERS=4`) interp & `--vm` stdout `2/6/ok/7` khớp. PASS. (Ghi chú: `update stable` mặc định không `--dist-server` trả 404 manifest trong thử nghiệm.)
- **psvn (Windows x86_64)**: install.ps1 `-Version 0.1.0 -NoModifyPath`; `visup.exe 0.1.0`; update/default stable; `vis.exe 0.1.0`; script mẫu PASS. Dọn sạch `DIRTY=0`, `C:` 65G trống.
- **mps (macOS)**: chưa đóng gói trong đợt này; macOS bổ sung sau.

Chi tiết asset/SHA và log: `agent/JOURNAL/release-v010-e2e.md`.

## 6. Ghi chú

- Báo cáo này chỉ tổng kết; nguồn sự thật là code/test + SPEC + DECISIONS.
- Không bump version, không rewrite tag, không sửa QUEUE/DECISIONS/ACTIVE/ROADMAP/STATE trong commit R46.
