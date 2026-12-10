<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R106 — Báo cáo ViScript (Sóng 172 · `HashIndex` chung cho Map/Set)

- **Round:** R106
- **HEAD:** `e19d567c`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-486a..b` trên `plan/std-hash-index` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit P2: `MapIndex` (`value/map.rs`) và `SetIndex` (`value/set.rs`) giữ hai bản
`dau`/`sau` + `dung()` + `them_bam()` gần trùng (~120 dòng), dễ lệch invariant bucket.

Sóng 172 gom về một lõi:

1. `value/hash_index.rs` — `HashIndex { dau, sau }`, `dung(len, so_bam, bam)`, `them_bam`;
   `Clone` memcpy giữ nguyên (ST-421e); hằng ngưỡng **một** nguồn.
2. `MapIndex`/`SetIndex` thành wrapper mỏng quanh `HashIndex`; giữ nguyên `tim` (oldest-match,
   chuỗi mới→cũ), `co` early-exit (set), `co_cap` (map), `get_str` (map).
3. `NGUONG_CHI_MUC = hash_index::NGUONG_CHI_MUC` ở cả map/set — giữ đường dẫn `pub` cũ.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `HashIndex::dung` dưới ngưỡng (7) | `None` |
| `HashIndex::dung` 0 khoá băm | `None` |
| `HashIndex::dung` 8/8 | `sau.len() == 8`, bucket có mặt |
| `vis-core` unit | PASS (gồm `s172_tests`: ngưỡng, 0 khoá băm, `sau.len()`) |
| `vis-runtime` unit | PASS (gồm 360 lib + `s171_tests`) |
| `interp_it/st315b_map_cow` | 6 PASS |
| `cargo check --workspace` | 0 warning |
| rustdoc `-D warnings` | PASS |

## 3. Thay đổi

- `crates/vis-core/src/value/hash_index.rs` — lõi chỉ mục băm dùng chung + `s172_tests`.
- `crates/vis-core/src/value/map.rs`, `set.rs`, `mod.rs` — wrapper mỏng + `mod hash_index`.
- `agent/DECISIONS.md` — `VD-570`; `QUEUE` **915**; index **559**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4351/4351; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman** `ses_da286937b...`: so chi tiết `MapIndex`/`SetIndex`, chỉ ra `get_str` cần truy cập
  `dau`/`sau` trực tiếp, đề xuất `HashIndex` + giữ tên `pub` cũ — đã áp dụng đúng.
- **Subq** `ses_da286937d...`: (sóng 171) xác nhận hot path `worker_tick` cần `#[inline]`.

## 6. Việc tiếp theo

- **Sóng 173**: gom `bind_pat_env` (frame) ↔ `bind_pat_bool` (interp) về một hiện thực.
- Đọc kết quả fuzz mutate 120 phút khi tiến trình kết thúc (~09:30 ICT), ghi `FUZZM_EXIT` +
  `sha256` cuối vào R106/ACTIVE.
