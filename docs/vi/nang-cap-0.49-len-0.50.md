<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Nâng cấp từ `v0.49.0` lên `v0.50.0` (bản chuẩn bị phát hành 2026-12-26) — kiến trúc & hiệu năng băm FNV bảng ký hiệu nội bộ interpreter

> **Trạng thái**: **bản chuẩn bị phát hành `v0.50.0`** (2026-12-26, `VD-1124`, `ST-1583`..`ST-1585`, theo chuỗi phát hành `0.x` của `VD-1056`). Bản này **không đổi API/ABI/format** (vẫn `API-STD = 665/35`, không `vis migrate`); chỉ tag `v0.50.0`, không tag `1.0.0` (`VD-1054`) và không retag `v0.1.0..v0.49.0`. Bản phát hành công khai trước là `v0.49.0` (2026-12-26, `VD-1056`/`VD-1122`/`VD-1123`).

## 1. Tóm tắt thay đổi (kiến trúc & hiệu năng)

- **Băm FNV cho các bảng ký hiệu nội bộ interpreter** (`crates/vis-interp/src/interp.rs`, `interp/{infer.rs, goi.rs}`, `frame/{state.rs, params.rs, worker.rs, step.rs}`): định nghĩa `FnvMap<K,V>`/`FnvSet<T>` dùng `vis_core::value::Fnv` (FNV-1a có sẵn, 0 dependency mới); đổi `fns`, `lam_params`, `consts`, `const_dang`, `tags`, `sym_ty`, `fn_rets`, `mutable`, `enum_tags`, `rec_ghi` của `Interp` và `mutable` của frame sang FNV.
- Chuyển `lambda_params::gom` (qua `.into_iter().collect()`), `collect_fn_rets`, `collect_sym_tys`, `dat_bang_ghi` sang `FnvMap`; cập nhật chữ ký `infer_ty`/`do_if`/`do_match`/`bind_pat_ty`/`walk_stmts`/`do_bieu_thuc` và frame `mutable` dùng `FnvSet<u32>`.
- Giữ nguyên 100% semantics/API/ABI/format; VM không đổi; 0 `unsafe`, 0 dependency mới.

## 2. Đo A/B thật (binary release, ngoài repo)

- Điều kiện: `taskset -c 2`, `vis run --interp --time --no-cache --unlimited-budget`, 5 cặp xen kẽ A=baseline `v0.49.0` vs B=refactor; log `/home/ps/vislogs/release-v0.50.0/ab-fnv-maps.log`.
- `listbench47` (stdout `731224000`): median **`180 → 168 ms` (−6,67%)**; `opt-bench` (stdout `38995450`): **`32 → 31 ms` (−3,12%)**; `mapbench` (stdout `15737616`): **`28 → 27 ms` (−3,57%)**; `showbench46` (stdout `29888890`): `554 → 552 ms` (−0,36%, trong nhiễu — không tuyên bố).
- stdout khớp A/B mọi lượt. **Trung thực**: micro-benchmark interpreter, không đại diện mọi workload.

## 3. Bất biến & tương thích

- `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`) — **không đổi**; reference 5 ngữ/static web giữ nguyên 665.
- `API-CODES = 59`, `MsgId` 631, `VBC1 VERSION = 2`, plugin ABI v3, `vis.lock` v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; không cần sửa mã ViScript hiện có.

## 4. Non-goal / giới hạn trung thực

- Không thêm API mới, không đổi semantics ngôn ngữ/std; chưa cache literal/đổi JSON parser/map/stream khác trong bản này.
- Các non-goal còn lại của `v0.49.0` giữ nguyên; soak 24h chưa chạy, chưa fuzz HTTP/2/TLS server.

## 5. Kiểm chứng lát mã (`ST-1583`)

- `cargo fmt --check` PASS; `cargo test -p vis-core --lib` 208/208 PASS; `cargo test -p vis-interp --lib` 10/10 PASS; `cargo clippy --workspace --all-targets -- -D warnings` PASS; đo A/B như trên.
- Cổng phát hành đầy đủ (3-OS full, vis-diff 100k, soak 10 vòng, fuzz ngắn, web-build, asset E2E) chạy trên đúng commit phát hành trước khi tag `v0.50.0`; ghi trong báo cáo R240 và journal.
