<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R92 — Báo cáo ViScript (Sóng 158 · `map.insert`)

- **Round:** R92
- **HEAD:** `4344d41d`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-472a..b` trên `plan/std-map-insert` — API-STD 316→**317**/26,
  không đổi VBC1, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 158 thêm `map.insert(m, k, v) -> map[K, V]` — upsert đối xứng `map.remove`:
khoá cũ giữ **vị trí chèn đầu** + cập nhật giá trị; khoá mới nối **cuối**; map gốc không đổi
(value semantics), sửa tại chỗ qua `Rc::make_mut` khi không chia sẻ.

## 2. Kết quả A/B

Không đổi đường nóng. `map.insert` dùng route sở hữu như `map.remove`/`merge`; `VisMap::insert`
đã có chỉ mục băm lười. vis-diff 100k lech=0.

## 3. Thay đổi

- **`registry.rs`**: `MapInsert` + chữ ký `[map[K,V], K, V] -> map[K,V]`.
- **`stdlib.rs`**: route **cần sở hữu** (`call_by_id` + `std_can_slice` + `goi_so_huu`).
- **`helper::map_insert`**: `ban_do_so_huu` + `Rc::make_mut` + `VisMap::insert`.
- **Test**: `stdlib_it/map_insert.rs` (2 test: upsert/COW; `VS0401`/`VS0412`); cập nhật
  `w24_map_insert_parity` cũ (đang khoá "chưa hỗ trợ") sang hành vi đã hỗ trợ.
- **API-STD** regen **317/26**; `stdid_tests`/`stdlib_ty` 317.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS 4341/4341**; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman** `ses_da3351472ffe33wHsaJRiSDIoZ`: probe interp ≡ VM (CoW, vị trí khoá, ≥8 entry,
  int key, lỗi arity/kiểu) — thiết kế **OK**; lưu ý `remove` rồi `insert` đưa khoá về **cuối**
  (đúng Q3, đã ghi docs); P2 phân tầng `VS0401/VS0412` (checker) vs `VS0501` (runtime).
- **Subq audit thiết kế** `ses_da3351474ffetymzVuGR5L4OGX`: **không trả kịp** (session treo) — ghi
  nợ; Iceman + probe phiên chính đã đối chiếu đủ (CoW, vị trí, ≥8 entry, lỗi arity/kiểu).
- **Fleet nền**: API consistency phát hiện **P1 `fs.walk` strict-cap lộ `.`/`..` + đệ quy vô
  hạn**; Iceman `ses_da32b7379...` **tái lập**: `fs.list` lộ `.`/`..`; `fs.walk`/`fs.glob`
  `EXIT=124` (timeout 10s) trên cây chỉ có file+subdir; patch gốc `mo.rs:636/665` lọc dot.
  Error-codes phát hiện thêm mã ngoài sổ (`VS0508` chưa gắn, `VS0000`, FUEL/TIME) — S159.
  List-perf `ses_da32b7373...` **DONE**: P1 `list.unique` O(n·k) → `VisSet`; P2 frequency,
  P3 group_by, P4 partition; A/B plan ở `/tmp/opencode/audit-fleet/list-perf.md`.
- **P0 triage** `ses_da32b737b...`: async_net `expect` **reachable từ môi trường** (`ulimit -n 4/5`
  ⇒ panic lúc khởi động), worker pool + VM exec `expect` **NOT REACHABLE** (soak 80k task, 831
  tệp conformance, 900 đột biến bytecode) ⇒ hạ P2.

## 6. Việc tiếp theo

- **Sóng 159 (`plan/std-security-walk`)**: (a) vá P1 `fs.walk/glob/list` strict-cap lọc
  `.`/`..` tại `mo.rs:636` (`ds_muc`) + `:665` (`duyet_de_quy`), test `fs.list` không dot,
  `fs.walk` hữu hạn, symlink không đi theo; (b) async_net `Poll/Waker::new` trả `Result` +
  test `ulimit -n 4` không panic; (c) `#![forbid(unsafe_code)]` 12 crate; (d) docs `VS0204` + mã ngoài sổ;
  (e) perf `list.unique`/`frequency`/`group_by`; (f) test coverage `VS0415`/`VS0205`.
