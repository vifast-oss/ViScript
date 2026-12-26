<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Quy trình gỡ lỗi chương trình ViScript

Tài liệu này trình bày **quy trình gỡ lỗi** có hệ thống, không phải từ điển mã lỗi (tham chiếu [`xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md)). Trình tự đề xuất: quan sát triệu chứng → tối thiểu hoá tái lập → thu thập chẩn đoán có cấu trúc → sửa đổi → xác minh. Các ví dụ lệnh dưới đây minh hoạ cho ViScript `v0.56.0`.

## 1. Phân loại ban đầu

| Triệu chứng | Nhóm | Bắt đầu bằng |
|---|---|---|
| `vis check` báo lỗi, có `VSxxxx` + dòng/cột | cú pháp/kiểu/tên | `vis check --json` → `vis explain` |
| `check` thành công nhưng khi chạy phát sinh trap `VS05xx`/`VS06xx` | runtime/quyền | Đọc thông báo trap + `--audit-caps` |
| Chạy được nhưng kết quả sai | logic | Tối thiểu hoá đầu vào, in trạng thái trung gian, so sánh `--interp` với VM (mặc định) |
| Hiệu năng thấp | hiệu năng | `--time`, `vis test --slowest`, `--dump-bytecode` |

`check` thành công **không** bảo đảm chương trình không trap: nhiều lỗi runtime (chia cho 0, chỉ số ngoài biên, vi phạm quyền) chỉ xuất hiện khi thực thi. Không bỏ qua bước chạy thực tế.

## 2. Tối thiểu hoá ca lỗi

Sao chép chương trình lỗi vào một tệp tối thiểu, loại dần các phần không liên quan đến **một** chẩn đoán duy nhất. Một tệp 10 dòng thuận lợi cho việc so sánh `--interp` với VM (mặc định) và thuận lợi cho việc chuyển thành ca kiểm thử `test/sem`.

## 3. Thu thập chẩn đoán có cấu trúc: `vis check --json`

```bash
vis check --json loi.vis
# {"schema_version":2,"ok":false,"files":[{"file":"loi.vis","diagnostics":[{"code":"VS0412","line":2,"col":29,
#   "severity":"error","message":"phần tử `list`: cần `int`, được `str`"}]}]}
```

`--json` cung cấp **mã + dòng + cột + thông điệp** để script/CI xử lý theo cấu trúc, tránh phân tích cú pháp văn bản tự do. Để tra cứu ý nghĩa mã chẩn đoán:

```bash
vis explain VS0412            # VS0412 — lỗi: kiểu không khớp
vis explain VS0412 --lang en  # VS0412 — error: type mismatch
```

Nếu chẩn đoán có gợi ý sửa, đầu ra `--json` có thể kèm trường `suggestion` (title/replacement/line/col). Cách áp dụng:

```bash
vis check --fix --dry-run loi.vis   # liệt kê sẽ sửa, KHÔNG ghi
vis check --fix loi.vis             # sửa rồi kiểm lại, in TAP còn lại
```

`--fix` chỉ áp dụng các gợi ý có tính **cơ học** (ví dụ đổi `contains`→`has`, chèn `use std/<m>`) và từ chối tệp CRLF/không NFC. Các lỗi ngữ nghĩa như `list[int]` chứa `"a"` vẫn phải sửa thủ công.

## 4. So sánh hai engine và đo thời gian

```bash
vis run --interp --time --no-cache x.vis
# 499999500000
# time: 207 ms
vis run --time --no-cache x.vis    # VM là mặc định (--vm đã gỡ)
# 499999500000
# time: 204 ms
```

- **Hai engine phải cho cùng kết quả**; khác biệt là dấu hiệu lỗi (trừ trường hợp không tất định có chủ đích như `rand` không seed; lưu ý `map` giữ thứ tự chèn).
- `--time` đo **toàn bộ chương trình**, không phải từng hàm; kết quả phụ thuộc máy và cấu hình build (`debug` chậm hơn `release`). Chỉ nên dùng để so sánh **tương đối** giữa các lần chạy trong cùng môi trường.
- `--no-cache` loại biến nhiễu do cache khi cần cô lập nguyên nhân.

## 5. Kiểm tra thứ tự nạp module: `--dump-deps`

```bash
vis run --dump-deps --no-strict-caps main.vis
# lib.vis
# main.vis -> lib.vis
# 42
```

Dùng khi có `use` lồng nhau, sai tên module, hoặc nghi ngờ nạp nhầm tệp. Kết hợp `--no-cache` để đảm bảo đọc bản mới.

## 6. Quyền truy cập và sandbox

Trap `VS0604` biểu thị **thiếu quyền truy cập**, không phải lỗi logic:

```bash
vis run --audit-caps main.vis
# [audit-caps] thiếu cap[Dir] cho `/etc/hostname`
# 3
```

- `--audit-caps` **ghi nhận nhưng không chặn** (và mang hàm ý `--no-strict-caps`): vi phạm được ghi ra stderr nhưng chương trình vẫn chạy. Chỉ dùng để rà soát; không dùng trong CI/production.
- Có thể chạy thử nhanh bằng `--no-strict-caps`, nhưng không dùng trong CI/production.
- Khi cần giữ strict-caps, khai báo đúng `cap[Dir]`/`cap[File]`/`cap[Net]`/`cap[Proc]`; tham chiếu [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) §1.
- `--sandbox-check` kiểm tra khả năng cưỡng chế sandbox của môi trường trước khi chạy; lỗi tại đây thường thuộc về môi trường, không phải mã nguồn.

## 7. Vòng lặp sửa nhanh: `watch` và `repl`

```bash
vis watch --once check main.vis      # kiểm một lần rồi thoát (CI/debug)
vis watch --poll 300 run main.vis    # lưu tệp là chạy lại
```

`vis watch` chạy lại lệnh khi tệp thay đổi, phù hợp cho vòng lặp phản hồi nhanh. Để thử biểu thức rời:

```bash
printf 'print(1 + 1)\n' | vis repl
# 2
```

REPL không thay thế `vis test`; chỉ phù hợp để thăm dò cú pháp/kiểu.

## 8. Chẩn đoán môi trường: `vis doctor --json`

```bash
vis doctor --json
# {"version":"0.56.0","os":"linux","arch":"x86_64","sqlite":true,
#  "features":["sqlite","tls","pkg-sig","http2"]}
```

Khi lỗi chỉ tái hiện trên máy khác, cần so sánh `version`/`features` trước tiên: thiếu `sqlite`/`tls` là nguyên nhân phổ biến của hiện tượng “chạy được trên máy tôi”. Trên Windows/macOS, cần lưu ý khác biệt đường dẫn và symlink.

## 9. Danh mục kiểm tra trước khi báo lỗi

1. Tái lập bằng **một tệp tối thiểu** và cung cấp nguyên văn.
2. Cung cấp đầu ra `vis check --json` (hoặc tối thiểu mã + dòng/cột).
3. Nêu rõ chế độ chạy (`--interp` hay VM mặc định) và chế độ quyền (`--strict-caps` hay `--no-strict-caps`).
4. Cung cấp `vis doctor --json` nếu lỗi phụ thuộc môi trường.
5. Mô tả kỳ vọng, kết quả thực tế và các bước đã thử.
6. Với lỗi hiệu năng: kèm kết quả `--time` của ít nhất hai lần chạy và kích thước đầu vào.

## 10. Sai lầm thường gặp khi gỡ lỗi

- **Đã sửa tệp nhưng quên `--no-cache`**: cache theo nội dung thường tự đồng bộ, nhưng khi còn nghi ngờ cần tắt cache để cô lập nguyên nhân.
- **Chỉ đọc stdout**: trap và log đi **stderr**; script CI cần thu thập cả hai luồng.
- **`main -> int` không phải mã thoát**: dùng `proc.exit(n)`; `return 2` chỉ là giá trị.
- **`check` xanh vẫn trap**: xem §1; chạy thật trước khi kết luận.
- **Sửa bằng `--fix` rồi không kiểm lại**: `--fix` in TAP còn lại; đừng bỏ qua.
- **So sánh output giữa hai engine khi có `rand`/thời gian**: cố định seed/thời điểm trước khi so.
- **Ngôn ngữ chẩn đoán**: `vis explain` hỗ trợ `--lang vi|en|ja|zh|ko`; `check`/`run`/`repl`/`bundle`/`doc`/`fmt` cũng nhận `--lang`/`VIS_LANG`/`[diagnostics] lang` cho các mẫu chẩn đoán đã có `MsgId` (phần chưa có mẫu dùng fallback theo cơ chế hiện hành) — xem [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).
