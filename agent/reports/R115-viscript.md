<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R115 — Báo cáo ViScript (Sóng 182 · xoá khỏi chỉ mục tăng dần + gom `index_of`)

- **Round:** R115
- **HEAD:** `e0d3fdf1`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-495a..b` trên `plan/std-remove-index` — MASTER-PLAN Pha 1 (hiệu năng + gom mirror).
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

1. **`HashIndex::xoa(i, h)`** (`value/hash_index.rs`): tháo entry khỏi chuỗi bucket rồi giảm
   mọi chỉ số > `i` trong `dau`/`sau` — O(n) số nguyên thuần, không băm lại, không cấp phát.
   `VisMap::remove`/`VisSet::remove` dùng nó thay cho việc dựng lại toàn bộ chỉ mục mỗi lần xoá.
2. **`frame::index_of`** ủy quyền thẳng `crate::gan::doc_chi_so` (một nguồn với interp/VM),
   xoá bản chép tay 44 dòng như `field_of` đã gom ở S164.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| A/B xoá vòng 20.000 khoá `int` (debug, cùng máy) | trước **55,2s/53,8s** → sau **16,8s/16,7s** (~3,3× cả chương trình) |
| Unit `xoa_giu_chuoi_va_dich_chi_so` | PASS (tháo giữa chuỗi + đầu chuỗi, dịch chỉ số đúng) |
| `vis-core` / `vis-interp` / `map_insert` | PASS |
| `cargo check --workspace` | 0 warning |

## 3. Thay đổi

- `crates/vis-core/src/value/hash_index.rs` — `xoa` + unit test.
- `crates/vis-core/src/value/map.rs`, `set.rs` — `remove` dùng `xoa` tăng dần.
- `crates/vis-interp/src/frame/helper.rs` — `index_of` delegate `doc_chi_so` (~−42 dòng).
- `agent/DECISIONS.md` — `VD-579`; `QUEUE` **933**; index **568**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (gồm smoke trong cổng).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- psvn `./vis-dev gate --fast`: **PASS** 4361/4361.

## 5. Kiểm chứng subagent

Review hiệu năng (`ses_da23eb0d3...`) P1 + correctness P2 (mirror `index_of`); ước tính của
subagent được thay bằng đo A/B thật ở phiên chính trước khi chốt (55s→17s).

## 6. Việc tiếp theo

- **S183:** P1 temp-dir driver của plugin host (thư mục tạm đoán được trong `/tmp` dùng chung).
- **Sóng toolchain:** nâng ghim dự án 1.100.0 → **1.100.1** (mặc định `ps`+`psvn` đã là 1.100.1).
