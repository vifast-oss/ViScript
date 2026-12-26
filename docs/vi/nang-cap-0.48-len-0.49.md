<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.48.0` lên `v0.49.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng đường nóng interpreter

> **Trạng thái**: **bản chuẩn bị phát hành `v0.49.0`** (2026-12-26, `VD-1122`, `ST-1580`..`ST-1582`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.49.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.48.0`. Bản phát hành công khai trước là `v0.48.0` (2026-12-26, `VD-1056`/`VD-1120`/`VD-1121`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Kiểm `steps & 1023` trước `worker_tick`** (`crates/vis-interp/src/interp/eval.rs`): `vao_expr` chỉ gọi `self.worker_tick(e.span())` khi `self.steps & 1023 == 0` (đúng điều kiện đầu của `vis_runtime::worker::worker_tick`; giữ nguyên mốc bước, trap huỷ, tín hiệu OS/deadline/cancel).
- **Đường nhanh `HExpr::Index`**: trực tiếp `Value::List(xs)` + `Value::Int(n >= 0)` trong biên, `Value::Bytes(bs)` + `Int(n >= 0)` trong biên, `Value::Map(kv)` có khoá; mọi trường hợp sai kiểu/âm/ngoài biên/thiếu khoá rơi về `index_of` để giữ nguyên mã/thông điệp trap byte-exact.
- 0 đổi semantics/API/ABI/format; 0 `unsafe`, 0 dependency mới; VM không đổi.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.48.0` vs B=refactor; log `/home/ps/vislogs/release-v0.49.0/ab-index-fast.log`.
- `listbench47` (stdout `731224000`): median **`193 → 183 ms` (−5,18%)**; `showbench46` (stdout `29888890`): **`584 → 545 ms` (−6,68%)**; `opt-bench` (stdout `38995450`): **`35 → 32 ms` (−8,57%)**.
- stdout khớp A/B mọi lượt. **Trung thực**: micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/đổi các map nội bộ/JSON parser/map/stream khác trong bản này.
- Các non-goal còn lại của `v0.48.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1580`)

- `cargo fmt --check` PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.49.0`; ghi trong báo cáo R239 và journal.
