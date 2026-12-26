<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.52.0` lên `v0.53.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng đường nhanh gán biến `var` đơn + inline value-ops

> **Trạng thái**: **bản chuẩn bị phát hành `v0.53.0`** (2026-12-26, `VD-1130`, `ST-1592`..`ST-1594`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.53.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.52.0`. Bản phát hành công khai trước là `v0.52.0` (2026-12-26, `VD-1056`/`VD-1128`/`VD-1129`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh gán biến `var` đơn trong `HStmt::Assign`** (`crates/vis-interp/src/interp/stmt.rs`): với `target = Var(id)`, `op = Set`, `sym_ty[id]` không phải `Opt`, RHS không phải `Call`, đi thẳng kiểm tồn tại ô env → eval RHS → charge `Assign` → `kiem_ghi_duoc` → chèn ô env → `ghi_ngoai`; giữ nguyên thứ tự trap/charge và fallback mọi trường hợp khác (kể cả `with` tại chỗ, RHS call, Optional).
- **`#[inline]` cho value-ops** (`crates/vis-interp/src/gan.rs`, `crates/vis-runtime/src/value_ops.rs`): `gan_chi_so`/`doc_chi_so` và `dat`/`chi_so` — không đổi logic, giảm chi phí gọi cross-crate trên đường nóng.
- Ngữ nghĩa/VM/trap giữ nguyên 100%; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 9 cặp xen kẽ A=baseline `v0.52.0` vs B=refactor; log `/home/ps/vislogs/release-v0.53.0/ab-assignvar-inline.log`.
- `listbench47` (stdout `731224000`): median **`141 → 133 ms` (−5,67%)**; `opt-bench` (stdout `38995450`): **`31 → 30 ms` (−3,23%)**; `showbench46` `543 → 525 ms` (−3,31%, biến động lớn — không tuyên bố); `mapbench` `28 → 28 ms` (0,00%).
- stdout khớp A/B mọi lượt. **Trung thực**: cải thiện tập trung ở vòng gán biến đơn/value-ops; micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh cho `Div`/`Rem`/float/percent/field/map/stream khác.
- Các non-goal còn lại của `v0.52.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1592`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.53.0`; ghi trong báo cáo R243 và journal.
