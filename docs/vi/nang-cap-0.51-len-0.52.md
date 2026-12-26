<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.51.0` lên `v0.52.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng đường nhanh `int op int`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.52.0`** (2026-12-26, `VD-1128`, `ST-1589`..`ST-1591`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.52.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.51.0`. Bản phát hành công khai trước là `v0.51.0` (2026-12-26, `VD-1056`/`VD-1126`/`VD-1127`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Đường nhanh `int op int` cho `+`/`-`/`*` trong evaluator interpreter** (`crates/vis-interp/src/interp/eval.rs`): nhánh `_` của `HExpr::Bin` sau khi eval hai toán hạng, nếu cả hai là `Value::Int(a)`/`Value::Int(b)` và `op` là `Add`/`Sub`/`Mul` thì trả `Value::Int` qua `checked_add`/`checked_sub`/`checked_mul`; tràn số hoặc mọi kiểu/op khác rơi nguyên về `crate::builtin::bin(*op, l, r, *span)` để giữ nguyên mã/thông điệp trap.
- Bỏ chi phí gọi `arith` và kiểm nhánh percent/size cho số học int cơ bản; ngữ nghĩa/VM/trap giữ nguyên 100%; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.51.0` vs B=refactor; log `/home/ps/vislogs/release-v0.52.0/ab-intbin.log`.
- `listbench47` (stdout `731224000`): median **`150 → 139 ms` (−7,33%)**; `opt-bench` (stdout `38995450`): **`31 → 30 ms` (−3,23%)**; `showbench46` `543 → 538 ms` (−0,92%, không tuyên bố); `mapbench` `27 → 27 ms` (0,00%).
- stdout khớp A/B mọi lượt. **Trung thực**: cải thiện tập trung ở vòng số học int; micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/mở rộng đường nhanh cho `Div`/`Rem`/`FloorDiv`/float/percent hay JSON parser/map/stream khác.
- Các non-goal còn lại của `v0.51.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1589`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.52.0`; ghi trong báo cáo R242 và journal.
