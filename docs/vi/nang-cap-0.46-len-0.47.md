<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.46.0` lên `v0.47.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng băm FNV cho `EnvMap`

> **Trạng thái**: **bản chuẩn bị phát hành `v0.47.0`** (2026-12-26, `VD-1118`, `ST-1574`..`ST-1576`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.47.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.46.0`. Bản phát hành công khai trước là `v0.46.0` (2026-12-26, `VD-1056`/`VD-1116`/`VD-1117`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Băm FNV cho môi trường ký hiệu interpreter** (`crates/vis-core/src/value/mod.rs`, `ten.rs`, `gc.rs`): thêm `EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>` và đổi `Env = Rc<RefCell<EnvMap>>` (công khai `Fnv` `#[doc(hidden)]` để alias dùng được). `Fnv` là FNV-1a có sẵn (đã dùng cho bảng tên enum/biến thể), 0 dependency mới; khoá `Env` là `u32` `sym` nội bộ do frontend sinh nên không cần kháng HashDoS.
- Cập nhật các điểm dựng `Env`/`EnvMap` và tracking GC (`crates/vis-interp/src/{interp.rs, frame.rs, frame/worker.rs, frame/work.rs, pat.rs, phien.rs}`, `gc.rs`, tests) dùng `Default::default()`/`EnvMap`; giữ nguyên ngữ nghĩa `sym → Value`, snapshot `Work::MatchGuard`, REPL `nap_env_theo_ten`/`gom_env_theo_ten` và GC. VM **không** dùng `EnvMap` nên không đổi.
- 0 `unsafe`, 0 dependency mới; không đổi API/ABI/format.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.46.0` vs B=refactor; log `/home/ps/vislogs/release-v0.47.0/ab-fnv-env.log` (`4b87c3fa…`).
- `listbench47` (listbench mở rộng 2.000 vòng, stdout `731224000`): median **`251 → 220 ms` (−12,35%)**; `listbench_orig` (200 vòng, stdout `16242400`): **`24 → 21 ms` (−12,50%)**.
- `showbench46` (stdout `29888890`): **`730 → 667 ms` (−8,63%)**; `jsonfloatbench46` (stdout `11800000`): **`231 → 225 ms` (−2,60%)**; `opt-bench` (stdout `38995450`): **`42 → 40 ms` (−4,76%)**.
- stdout khớp A/B mọi lượt. VM không đi qua `EnvMap`; đo VM 3 cặp dao động `20–23 ms` (nhiễu số nguyên ms), không tuyên bố thay đổi VM. **Trung thực**: micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa đổi các map nội bộ khác (fns/tags/sym_ty/JSON parser/map/stream) trong bản này.
- Các non-goal còn lại của `v0.46.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1574`)

- `cargo fmt --check` PASS; `cargo test -p vis-core --lib` 208/208 PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.47.0`; ghi trong báo cáo R237 và journal.
