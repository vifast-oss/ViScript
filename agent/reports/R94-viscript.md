<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R94 — Báo cáo ViScript (Sóng 160 · `map.insert` polish)

- **Round:** R94
- **HEAD:** `a35e6d24`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-474a..b` trên `plan/std-map-insert-polish` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 160 chuẩn hoá `map.insert` (thêm ở S158) sau audit độc lập:

1. **Chữ ký hiển thị**: `MapInsert` đổi `Var(0)/Var(1)` → `Var(1)/Var(2)`, API in
   `map.insert (map[K, V], K, V) -> map[K, V]` (trước: `map[T, K]`).
2. **Shape table** `stdlib_ty`: thêm `("map.insert", &[map_kv, k, v], map_kv)`; bộ chữ ký
   generic 16 → 17.
3. **Test biên**: remove→insert đưa khoá về **cuối**; NaN key (≠ chính nó ⇒ 2 entry);
   khoá list/map so **cấu trúc** (cập nhật tại chỗ); alias CoW (`a`/`b` giữ `{}`).
4. **Docs**: ghi rõ `m = m.insert(k, v)` chia sẻ ⇒ `Rc::make_mut` chép map **O(n)**; vòng nóng
   dùng `m[k] = v` (O(1)).

Không đổi runtime/route/sở hữu — chỉ hiển thị + test + docs.

## 2. Kết quả test đích

| Ca | Kết quả |
|---|---|
| `map.insert (map[K,V],K,V)` hiển thị | API-STD dòng 150 đã regen, `api_std_khop_code` PASS |
| shape table 17 chữ ký | `stdlib_ty` 62 PASS |
| remove→insert | `{"a":1,"b":2}` → remove `a` → insert `a` ⇒ `{"b": 2, "a": 9}` |
| NaN key | `2` entry, in `{NaN: 1, NaN: 2}` |
| list key `[1,2]` | upsert `"a"`→`"b"` ⇒ `{[1, 2]: b}` |
| map key `{"x":1}` | upsert 10→20 ⇒ `1`, `{{"x": 1}: 20}` |
| alias CoW | `a=b={}`; `c=insert(b,"k",1)` ⇒ `a`,`b` vẫn `{}` |
| interp ≡ VM | mọi ca stdout khớp |

## 3. Thay đổi

- `crates/vis-hir/src/stdlib/registry.rs` — `MapInsert` dùng `Var(1)/Var(2)`.
- `crates/vis-types/tests/types_it/stdlib_ty.rs` — +`map.insert`, 17 chữ ký.
- `crates/vis-cli/tests/stdlib_it/map_insert.rs` — ca biên remove→insert/NaN/list-key/map-key/alias.
- `agent/API-STD.txt` — regen `map.insert (map[K, V], K, V)`.
- `docs/SPEC.md`, `CHEAT-SHEET-ViScript.md` — giới hạn chia sẻ + khuyến nghị `m[k]=v`.
- `agent/DECISIONS.md` — `VD-558`; `QUEUE` **889**; index **547**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4343/4343; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman polish review** `ses_da30d4355...`: xác nhận `Var(1)/Var(2)` không đổi typecheck, chỉ
  hiển thị; shape table đúng; đề xuất 5 ca biên (đã thêm 3 ca gộp).
- **Subq fastpath design** `ses_da313a7ce...`: thiết kế fast path `m = m.insert(...)` — kết quả
  ghi backlog S161 (chưa áp dụng sóng này).
- **Iceman security recheck** `ses_da313a7cb...`: xác nhận S159 sạch — `fs.list/walk/glob`
  strict-cap không dot/không theo symlink/không treo; `ulimit 4/5` exit 1 sạch; 26/26 target
  `forbid(unsafe_code)`.

## 6. Việc tiếp theo

- **Sóng 161 (`plan/std-map-insert-fastpath`)**: fast path cho `m = m.insert(k, v)` (A/B
  2k/4k/8k; mục tiêu ≥10× ở 8k) hoặc ghi nhận quyết định hoãn nếu không sạch trong 1 sóng.
- **Sóng 162**: test `VS0415`/`VS0205`, docs `VS0204`/mã ngoài sổ; perf `list.unique/frequency/group_by`.
- **P2 còn treo**: `AsyncNet::try_new` giữ tương thích API `pub`; `FsGuard::list_entries` chưa
  đồng nhất đường openat Unix.
