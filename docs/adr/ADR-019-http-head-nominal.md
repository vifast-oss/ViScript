<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-019 — Danh nghĩa hoá kiểu trả về của `http.head` và `http.head_timeout`

## Tóm tắt

Tài liệu này ghi nhận quyết định xử lý hiện tượng rò rỉ ký hiệu nội bộ `{error}` trong kiểu hiển thị của `http.head` và `http.head_timeout`. Phương án được chấp nhận là bổ sung biến thể kiểu danh nghĩa `HttpHeadResp`, qua đó làm cho `ResultHead` được biểu diễn là `Result[HttpHeadResp, Error]` mà không làm thay đổi hành vi runtime, biểu diễn bytecode, `Value`, định dạng `VBC1` hay số lượng hàm trong `API-STD`.

## Bối cảnh

Trong hiện trạng, `Ty::ResultHead` (`crates/vis-hir/src/stdlib/ty.rs`) được hạ kiểu thành:

```text
Result[map[str, {error}], Error]
```

Đồng thời, các hàm hiển thị tên kiểu (`Ty::ten`, `Ty::ten_ty`) sao chép nguyên chuỗi biểu diễn này. Hệ quả là người dùng quan sát được thông báo lỗi có chứa ký hiệu nội bộ, chẳng hạn:

- `let x: int = http.head("…")` phát sinh chẩn đoán `VS0412 … được Result[map[str, {error}], Error]`. Trong đó, `{error}` là ký hiệu nội bộ mang nghĩa “phần tử động, không bị ép kiểu”, chứ không phải kiểu mà người dùng có thể viết trong chú thích kiểu.

Ngoài ra, không tồn tại tên danh nghĩa có thể dùng để chú thích cho kết quả này. Tình trạng này tương tự `HttpResp`: tên này hiện cũng chỉ là tên hiển thị, chưa được phép dùng làm chú thích kiểu (đây là một vết nứt sẵn có, được nêu ở mục “Lý do và phương án thay thế” và “Hệ quả”).

Về mặt hành vi thực thi, runtime không làm rò rỉ biểu diễn nội bộ: giá trị trả về là `Value::Map{status, headers}` được bọc trong `Ok`/`Err(Error)` (đã được đo trên hai engine trong phạm vi `ST-812`).

## Quyết định

Quyết định được chấp nhận là **H1**:

- Bổ sung biến thể `Ty::HttpHeadResp` (hạ kiểu về `Type::Map(Str, Error)`, tương tự `HttpResp`).
- Đổi `Ty::ResultHead` thành `Result[HttpHeadResp, Error]`, để tên hiển thị trở nên gọn và không còn rò rỉ `{error}`.
- Cập nhật kiểu khai báo của `http.head` và `http.head_timeout` trong `registry.rs` và `agent/API-STD.txt`.
- Giữ nguyên tổng số hàm trong `API-STD` ở mức **419** (chỉ thay đổi nội dung chữ ký), không thay đổi `API-CODES`.
- Ghi nhận tài liệu quyết định này ở trạng thái `ACCEPTED`.

Phạm vi của quyết định chỉ giới hạn ở **kiểu hiển thị và đặc tả**. Quyết định này không làm thay đổi runtime, `Value`, bytecode hay định dạng `VBC1`.

## Lý do và phương án thay thế

### H1 — Thêm kiểu danh nghĩa `HttpHeadResp` (phương án được chọn)

Phương án này bổ sung biến thể `Ty::HttpHeadResp` và dùng nó làm thành phần thành công của `ResultHead`. Cách tiếp cận này loại bỏ ký hiệu nội bộ khỏi bề mặt ngôn ngữ hiển thị, đồng thời giữ tương thích hành vi với hiện trạng runtime. Do chỉ thay đổi chữ ký/biểu diễn kiểu, phương án không làm tăng số lượng API và không tạo khác biệt về định dạng nhị phân.

### H2 — Chỉ đổi chuỗi hiển thị, không thêm biến thể

Phương án này giữ nguyên `ResultHead` nhưng chỉ thay chuỗi hiển thị thành `Result[HttpHeadResp, Error]`. Chi phí triển khai thấp hơn, song không tạo ra biến thể kiểu danh nghĩa thực sự; do đó, các tên như `HttpResp`/`HttpHeadResp` vẫn chưa thể dùng làm chú thích kiểu. Phương án này không giải quyết triệt để vấn đề danh nghĩa hoá.

### H3 — Đồng nhất `http.head` với `HttpResp` bằng cách thêm `body: ""`

Phương án này thay đổi `http.head` để trả về `Result[HttpResp, Error]` (bổ sung trường `body` rỗng). Cách làm này phá vỡ kỳ vọng hiện có được ghi nhận trong `VD-222`, bởi người dùng hiện đang đọc các trường `status` và `headers` từ kết quả của `head`. Vì gây thay đổi ngữ nghĩa bề mặt dữ liệu trả về, phương án này không được chọn.

## Hệ quả

### Hệ quả tích cực

- Thông điệp kiểu hiển thị đối với `http.head` và `http.head_timeout` trở nên dễ hiểu hơn và không còn lộ ký hiệu nội bộ `{error}`.
- Đặc tả kiểu có tên danh nghĩa rõ ràng hơn cho phản hồi của thao tác HEAD, phù hợp với hướng biểu diễn đã có của `HttpResp`.

### Hệ quả về tính tương thích và phạm vi kỹ thuật

- Không có thay đổi hành vi runtime, không thay đổi biểu diễn `Value`, không thay đổi bytecode và không thay đổi `VBC1`.
- Số lượng hàm trong `API-STD` giữ nguyên (419 hàm); chỉ có thay đổi chữ ký hiển thị/khai báo. `API-CODES` không thay đổi.

### Hệ quả triển khai

Quyết định H1 kéo theo các hạng mục triển khai sau (đã được xem là các bước cần thiết khi chấp nhận phương án):

1. `crates/vis-hir/src/stdlib/ty.rs`: bổ sung `HttpHeadResp` và ba nhánh tương ứng (`sang_type`, `ten`, `ten_ty`).
2. `crates/vis-hir/src/stdlib/registry.rs:212-213`: cập nhật `ResultHead` thành `Result[HttpHeadResp, Error]`.
3. `agent/API-STD.txt:101-102` và `docs/thu-vien-chuan.md` (nếu có bảng chữ ký liên quan).
4. Cập nhật kiểm thử `api_dong_bang` (vis-conformance) và `vis-state-check` (chỉ kiểm đếm dòng; không đổi số lượng).

### Phạm vi ngoài quyết định

`HttpResp` và `HttpReq` hiện vẫn **chưa thể dùng làm chú thích kiểu** (ví dụ `let r: HttpResp = …` dẫn đến `VS0303`). Việc cho phép chú thích theo tên danh nghĩa của các cấu trúc map dựng sẵn là một lát cắt riêng (Pha 4, `ST-833` chuẩn hoá API di sản) và không được gộp vào phạm vi của `ST-812`.

## Trạng thái

**ACCEPTED (ST-840, v0.5.1)** — đã chọn H1: bổ sung `HttpHeadResp`, làm cho `ResultHead` hiển thị thành `Result[HttpHeadResp, Error]`; không thay đổi runtime, `VBC1`, hay số lượng hàm trong `API-STD`.

## Tham chiếu

- `agent/KE-HOACH-PHAT-HANH-VA-TOI-UU.md` §2.1 `ST-812(d)`.
- `agent/API-STD.txt:101-102`.
- `VD-222` (quy ước lỗi `http.*` trả về bản ghi `Error`).
- `ST-840`, `ST-812`, `ST-833` (các định danh lịch sử có trong tài liệu gốc).
- Mã nguồn liên quan: `crates/vis-hir/src/stdlib/ty.rs`, `crates/vis-hir/src/stdlib/registry.rs`.
- Tài liệu liên quan: `docs/thu-vien-chuan.md` (nếu có bảng chữ ký).