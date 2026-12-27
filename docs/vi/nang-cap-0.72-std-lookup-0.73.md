<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.72.0` lên `v0.73.0` (bản chuẩn bị phát hành 2026-12-26) — tra `sig_of(std/*)` O(1) qua `StdId::from_name`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.73.0`** (2026-12-26, `VD-1170`, `ST-1652`..`ST-1654`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (`API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.73.0`, không tag `1.0.0` (`VD-1054`), không retag `v0.1.0..v0.72.0`. Bản trước là `v0.72.0` (2026-12-26, `VD-1056`/`VD-1168`/`VD-1169`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Tra `sig_of(std/*)` O(1) qua `StdId::from_name`** (`crates/vis-hir/src/stdlib/api.rs`): thay `FUNCS.iter().find(|f| f.name == name)` quét tuyến tính 665 hàm `std.*` bằng `StdId::from_name(name).map(|id| &FUNCS[id.index()])` — `from_name` sinh `match` compile-time từ cùng bảng registry (`FUNCS` ↔ `StdId` đã khoá bởi test registry); cùng kết quả `Some(&'static StdFn)`/`None`, không đổi public API/chữ ký, VM không đổi, 0 `unsafe`, 0 dependency mới. Mọi lời gọi `std/*` (interpreter, tyck/lowering, REPL) không còn quét 665 phần tử mỗi lần tra.
- Test mới `st1652_sig_of_tra_nhanh` kiểm tên hợp lệ + tên lạ `None`.

## 2. Đo A/B thật (binary release, ngoài repo)

- `taskset -c 3`, `vis run --interp --time --no-cache --unlimited-budget`, 21 cặp xen kẽ A=baseline `v0.72.0` vs B=`v0.73.0`; log `/home/ps/vislogs/release-v0.73.0/ab-sigof.log`.
- `mapinsbench` (200.000 lần `m = map.insert(m, i, i * 2)`, stdout `200000`): **`132 → 65 ms` (−50,76%)**; `maprmbench` (200.000 cặp `map.insert`+`map.remove`, stdout `0`): **`162 → 79 ms` (−51,23%)**; `setaddbench` (`200000`): `42 → 38 ms` (−9,52%, 4 ms); `setrmbench` (`0`): `50 → 43 ms` (−14,00%, 7 ms); `listbench47` (`731224000`): `108 → 107 ms` (−0,93%, 1 ms); `showbench46` (`29888890`): `365 → 359 ms` (−1,64%, 6 ms); `pushbench` (`500000`): `76 → 76 ms` (0,00%); `opt-bench` (`38995450`): `23 → 23 ms` (0,00%); `mapbench` (`15737616`): `19 → 19 ms` (0,00%). stdout khớp mọi lượt.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) không đổi; `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics; chưa tối ưu `sig_builtin`/bảng method khác (nếu còn quét tuyến tính) hay các đường không gọi `std/*`; các non-goal `v0.72.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS.

## 5. Kiểm chứng lát mã (`ST-1652`)

- `cargo fmt --check` PASS; `cargo test -p vis-hir --lib` 16/16 PASS; clippy `-D warnings` PASS; đo A/B như trên; cổng phát hành đầy đủ chạy trên đúng commit phát hành trước khi tag `v0.73.0`.
