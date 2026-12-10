<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R107 — Báo cáo ViScript (Sóng 173 · một nguồn khớp pattern)

- **Round:** R107
- **HEAD:** `65c84685`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-487a..b` trên `plan/std-bind-pat` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit P2: `frame/helper::bind_pat_env` (~115 dòng) và `Interp::bind_pat_bool` (`pat.rs`) là hai
bản gần trùng của cùng máy khớp pattern; chỉ khác nguồn `Env` và tên helper. Sửa luật khớp ở một
bên dễ lệch bên kia (frame/async vs interp thường).

Sóng 173 gom về một nguồn:

1. `crate::pat::khop_pat(pat, v, &Env)` + `khop_all(pats, vals, &Env)` — **một** hiện thực.
2. `Interp::bind_pat_bool` → `khop_pat(.., &self.env)`; `frame::helper::bind_pat_env` → delegate.
3. Xoá `bind_all_env` (frame) và `Interp::bind_all` — chết sau khi gom.

Ngữ nghĩa giữ nguyên: `Or` snapshot/hoàn nguyên nhánh sai; `Ctor` so đúng tên biến thể enum;
`Tuple`/`List`+rest; `Record`; `Range` inclusive; `Value::Bool` pattern.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `Or`: nhánh 1 gán `a` rồi sai | `a` được hoàn nguyên, nhánh 2 gán `b` |
| `List` + `..rest` trên `[1,2,3]` | `h=1`, `rest=[2,3]` |
| `Record` `R { x }` | bind `x=4` |
| `Range 1..=5` | `5` khớp, `6` không |
| `Ctor true` | `Bool(true)` khớp, `Bool(false)` không |
| `pat::s173_tests` | 2 PASS |
| `vis-interp` lib | 540 PASS |
| `vis-cli --test lang_it` | 55 PASS |
| `cargo check --workspace` | 0 warning |

## 3. Thay đổi

- `crates/vis-interp/src/pat.rs` — `khop_pat`/`khop_all` + `s173_tests`; `bind_pat_bool` delegate.
- `crates/vis-interp/src/frame/helper.rs` — `bind_pat_env` delegate; xoá `bind_all_env` (~115 dòng).
- `agent/DECISIONS.md` — `VD-571`; `QUEUE` **917**; index **560**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (`DIFF_EXIT=0`).
- `./bin/vis-targets --wasm`: **PASS** (`TARGETS_EXIT=0`).
- `./bin/vis-bench-compare --self-test`: **PASS** (`BENCH_EXIT=0`).
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4353/4353; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman** `ses_da286937b...`: bản đồ trùng `MapIndex`/`SetIndex` (S172) và xác nhận hướng
  wrapper mỏng — cùng nguyên tắc áp cho `bind_pat`.
- **Subq** `ses_da286937d...`: xác nhận `worker_tick` hot path cần `#[inline]` (S171).

## 6. Việc tiếp theo

- **Sóng 174**: vá tài liệu đóng băng — header `API-STD.txt` trỏ đúng
  `vis-hir/src/stdlib/registry.rs`, `CHEAT-SHEET` `const N = 10` ⇒ `VS0204`, bỏ dòng trống
  cắt bảng `docs/SPEC.md` §std.
- Fuzz mutate 120 phút ETA ~09:30 ICT; đọc + ghi `FUZZM_EXIT`/`sha256` khi xong.
