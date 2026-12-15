<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-030 — `sqlite.transaction`, `sqlite.as_bool` & `sqlite.row_map`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-900` (Agent 0, 2026-12-15); thi công `ST-876` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-876`); `std.sqlite` hiện hành (`VD-241`, `VD-583`, `VD-594`) |
| **Phạm vi** | **Additive**: `API-STD` **446 → 449** (thêm 3 hàm), module giữ **28**; **0** `API-CODES` mới (`59`); **0** package Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

---

## 1. `sqlite.transaction(str, fn() -> Result[T, Error]) -> Result[T, Error]`

- Chạy `BEGIN` trên handle, gọi callback **0 đối số**, rồi:
  - callback trả `Ok(v)` ⇒ `COMMIT`, trả nguyên `Ok(v)` (giữ giá trị `T`, kể cả `()`);
  - callback trả `Err(e)` ⇒ best-effort `ROLLBACK`, trả nguyên `Err(e)` của callback;
  - callback **trap/abort** (`panic`, `VS05xx`, …) ⇒ best-effort `ROLLBACK` rồi phát lại đúng `Abort`
    cũ; `proc.exit` thoát tiến trình ngay nên không thể rollback (ghi rõ giới hạn).
- **Không lồng**: nếu `db_in_transaction(h)` đang `true` ⇒ `Err(Error)` dữ liệu, **không** chạm
  transaction ngoài. `BEGIN`/`COMMIT`/`ROLLBACK` đều đi qua `DbHost::db_execute` sẵn có (giữ
  authorizer/timeout/cap/`DbGuard`). `COMMIT` lỗi ⇒ rollback best-effort rồi trả `Err(Error)`;
  rollback hỏng **không** che lỗi gốc (trap/`Err` của callback).
- Callback sai dạng (không phải hàm, hoặc không trả `Result[T, Error]`) ⇒ rollback + trap `VS0501`.
- Kiểu `Ty` mới: `FnResult` (`fn() -> Result[T, Error]`, hạ `Type::Error` như các callback khác) và
  `ResultVarErr` (`Result[T, Error]`, `T` buộc từ kiểu `Ok` của callback trong tyck).

## 2. `sqlite.as_bool(SqlValue) -> bool?`

Nghiêm như `as_int`/`as_str`/`as_float`: chỉ `SqlValue.Integer(1)` ⇒ `Some(true)`,
`SqlValue.Integer(0)` ⇒ `Some(false)`; mọi giá trị khác (`Integer` khác 0/1, `Null`, `Real`,
`Text`, `Blob`) ⇒ `None` (không ép truthy).

## 3. `sqlite.row_map(RowSet, int) -> map[str, SqlValue]?`

- Hàng `i` của `RowSet` dạng `map[str, SqlValue]` (cùng luật `row_maps`: hàng ngắn pad
  `SqlValue.Null()`, cột trùng last-wins); `i < 0` hoặc `i >= rows.len()` ⇒ `None` (không trap).
- Dùng chung bộ phân tích `RowSet` với `row_maps` để cùng thông điệp lỗi khi `RowSet` hỏng.

## 4. Kiểm chứng

- `crates/vis-cli/tests/stdlib_it/st876_sqlite.rs`: parity interp ≡ VM cho commit trả giá trị
  (`Ok(id)`), rollback khi callback trả `Err`, chặn lồng transaction (transaction ngoài còn
  sống), `as_bool` 1/0/2/Text/Null, `row_map` 0/vượt biên/âm; ca trap (`panic`) trên **tệp DB**
  cho cả `--interp`/`--vm` rồi mở lại thấy `rows=0`, `tx=false`.
- `host_parity/sqlite.rs` gọi thật 3 hàm mới; `stdid_tests`/`stdlib_ty` khoá 449 hàm/28 module;
  `[ST-00]` regen `agent/API-STD.txt` sau `VD-900`; cổng `gate --fast`, `vis-diff 100k` (`lech=0`),
  clippy workspace, `vis-targets --wasm`.
