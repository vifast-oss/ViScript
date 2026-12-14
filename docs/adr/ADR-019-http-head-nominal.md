<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-019 — `http.head`/`http.head_timeout`: danh nghĩa hoá kiểu trả về (hết rò `{error}`)

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED` (ST-840, v0.5.1)** — đã chọn H1: thêm `HttpHeadResp`, `ResultHead` hiển thị `Result[HttpHeadResp, Error]`, không đổi runtime/`VBC1`/`API-STD` số hàm |
| **Căn cứ** | `agent/KE-HOACH-PHAT-HANH-VA-TOI-UU.md` §2.1 `ST-812(d)`; `agent/API-STD.txt:101-102`; `VD-222` (lỗi `http.*` → bản ghi `Error`) |
| **Phạm vi** | **Chỉ kiểu hiển thị/đặc tả**: runtime đã trả `map{status:int, headers:map[str,str]}` bọc `Result`; **0** đổi bytecode/`Value`/`VBC1` |

---

## 1. Vấn đề

`Ty::ResultHead` (`crates/vis-hir/src/stdlib/ty.rs`) hạ thành

```text
Result[map[str, {error}], Error]
```

và tên hiển thị (`Ty::ten`, `Ty::ten_ty`) chép nguyên chuỗi đó. Hệ quả người dùng thấy:

- `let x: int = http.head("…")` báo `VS0412 … được Result[map[str, {error}], Error]` — `{error}` là
  **ký hiệu nội bộ** "phần tử động, không ép kiểu", không phải kiểu người dùng viết được;
- không có tên danh nghĩa để chú thích (khác `HttpResp` cũng chỉ là tên hiển thị, chưa dùng làm annot được —
  vết nứt sẵn có, xem §4).

Runtime **không** rò: `Value::Map{status, headers}` bọc `Ok`/`Err(Error)` (đo 2 engine ở `ST-812`).

## 2. Phương án

- **H1 (khuyến nghị)** — thêm biến thể `Ty::HttpHeadResp` (hạ về `Type::Map(Str, Error)` như `HttpResp`)
  và đổi `Ty::ResultHead` thành `Result[HttpHeadResp, Error]`; tên hiển thị gọn, không rò `{error}`.
  `http.head`/`http.head_timeout` đổi **kiểu khai báo** trong `registry.rs` + `agent/API-STD.txt`;
  `API-STD` giữ **419 hàm** (chỉ đổi chữ ký), `API-CODES` không đổi; thêm ADR này thành `ACCEPTED`.
- **H2** — giữ `ResultHead` nhưng chỉ đổi **chuỗi hiển thị** thành `Result[HttpHeadResp, Error]` mà
  không thêm biến thể: rẻ hơn nhưng hai tên (`HttpResp`/`HttpHeadResp`) vẫn chưa dùng làm annot được.
- **H3** — đổi hẳn `http.head` trả `Result[HttpResp, Error]` (thêm `body: ""`): phá vỡ `VD-222`
  (người dùng đang đọc `status`/`headers`), **không chọn**.

## 3. Việc phải làm khi duyệt H1

1. `crates/vis-hir/src/stdlib/ty.rs`: thêm `HttpHeadResp` + 3 arm (`sang_type`, `ten`, `ten_ty`).
2. `crates/vis-hir/src/stdlib/registry.rs:212-213`: `ResultHead` → `Result[HttpHeadResp, Error]`.
3. `agent/API-STD.txt:101-102` + `docs/thu-vien-chuan.md` (nếu có bảng chữ ký).
4. Test `api_dong_bang` (vis-conformance) + `vis-state-check` (chỉ đếm dòng — không đổi số).

## 4. Ngoài phạm vi

Tên `HttpResp`/`HttpReq` cũng **chưa dùng làm chú thích** (`let r: HttpResp = …` ⇒ `VS0303`). Việc cho
phép annot theo tên danh nghĩa của map dựng sẵn là lát riêng (Pha 4, `ST-833` chuẩn hoá API di sản),
không gộp vào `ST-812`.
