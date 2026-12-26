# Học tập — Cẩm nang nhập môn trình kiểm kiểu ViScript

*Tài liệu hướng dẫn dành cho người đọc mới tiếp cận ViScript 0.45.0.*

## Mục tiêu

Bộ tài liệu này nhằm giúp người đọc xây dựng hiểu biết có hệ thống về vai trò và cơ chế hoạt động của trình kiểm kiểu trong ViScript. Sau khi hoàn thành lộ trình, người đọc có thể:

- Giải thích được trình kiểm kiểu là cơ chế kiểm tra trước thời điểm thực thi chương trình.
- Phân biệt được các khái niệm cơ bản: kiểu tĩnh, nhãn `{error}`, biến kiểu tổng quát `T`, `Result`/`Ok`/`Err`, `async`/`await`/`spawn`, mẫu khớp (`pattern`) và trạng thái `Unknown`.
- Lý giải được lý do một số tình huống từng bị trình kiểm kiểu chấp nhận hoặc từ chối chưa chính xác, cũng như cách các tình huống đó được xử lý trong phiên bản hiện hành.
- Đọc và tự đánh giá mức hiểu của mình đối với các ví dụ minh họa trong từng bài.

## Phạm vi

- **Đối tượng:** người học chưa có nền tảng sâu về lý thuyết kiểu hoặc trình biên dịch; tài liệu ưu tiên giải thích bằng ngôn ngữ tự nhiên trước khi đưa ví dụ mã.
- **Nội dung:** 7 bài học (đánh số từ 00 đến 06) xoay quanh trình kiểm kiểu của ViScript ở phiên bản 0.45.0, bao gồm các chủ đề: nhãn lỗi kiểu, hàm tổng quát (generic), kiểu `Result`, bất đồng bộ (`async`/`await`/`spawn`), khớp mẫu, và phân biệt trạng thái chưa suy ra được kiểu với lỗi kiểu thực sự.
- **Giới hạn:** tài liệu này là cẩm nang học tập, không phải đặc tả ngôn ngữ và không thay thế mã nguồn, bộ kiểm thử hay các quyết định thiết kế của dự án. Khi có khác biệt, mã nguồn và kiểm thử trong kho mã là nguồn sự thật kỹ thuật.
- **Thuật ngữ:** “corpus” (đọc là “co-pớt”) trong các bài học chỉ kho chương trình mẫu dùng để đánh giá hành vi của trình kiểm kiểu; kho mẫu được nhắc đến trong bộ bài gồm 566 chương trình.

## Cách sử dụng tài liệu học tập

1. **Đọc theo thứ tự từ bài 00 đến bài 06.** Các bài được thiết kế thành một chuỗi lập luận liên tiếp; bài trước cung cấp khái niệm nền cho bài sau.
2. **Nắm ý niệm trước, rồi mới đọc mã.** Mỗi bài mở đầu bằng tình huống mô phỏng; phần mã minh họa nên được đọc sau khi đã hiểu vấn đề cần giải quyết.
3. **Đối chiếu thuật ngữ tại chỗ.** Khi gặp thuật ngữ tiếng Anh, sử dụng phần giải thích đi kèm trong bài thay vì suy đoán.
4. **Tự kiểm tra sau từng đoạn.** Các câu hỏi tự kiểm tra trong bài có tác dụng xác nhận mức hiểu tức thời; nên trả lời trước khi đọc tiếp.
5. **Hoàn thành bài tập cuối bài.** Chỉ đối chiếu đáp án sau khi đã tự đưa ra câu trả lời, nhằm tránh nhận thức sai nhưng cảm giác đã hiểu.

## Danh mục bài học

| Bài | Chủ đề | Nội dung chính |
|---|---|---|
| [00 — Lộ trình học](00-lo-trinh.md) | Định hướng học tập | Tổng quan 7 bài, thứ tự học đề xuất và các kiến thức nền tối thiểu cần chuẩn bị. |
| [01 — Kiểu tĩnh và nhãn `{error}`](01-kieu-tinh-va-loi-error.md) | Kiểu tĩnh và báo lỗi | Vai trò của kiểm tra kiểu trước khi thực thi; hai nghĩa cần phân biệt của nhãn `{error}`. |
| [02 — Hàm tổng quát và biến kiểu `T`](02-generic-va-bien-T.md) | Tính tổng quát (generic) | Cách hàm tổng quát làm việc với nhiều kiểu dữ liệu; ý nghĩa của biến kiểu `T` và hệ quả của việc xóa thông tin kiểu. |
| [03 — `Result`, `Ok`, `Err` và “ô ảo”](03-ok-err-va-o-ao.md) | Kiểu kết quả | Cấu trúc `Result`/`Ok`/`Err`; lý do một giá trị `Err(...)` vẫn hợp lệ về kiểu khi thành phần `Ok` chưa được xác định. |
| [04 — `async`, `await`, `spawn` và tên bản ghi](04-await-spawn-va-ten-ban-ghi.md) | Bất đồng bộ | Khác biệt giữa chờ trực tiếp và nhận kết quả qua tác vụ; vì sao biểu thức `await` lồng trong bản ghi từng bị từ chối không đúng. |
| [05 — Khớp mẫu và cờ dấu vết](05-pattern-va-co-dau-vet.md) | Khớp mẫu (pattern matching) | Cách tháo giá trị từ `Ok(x)`; vai trò của dấu vết gắn với biến để lưu giữ nguồn gốc thông tin lỗi. |
| [06 — `Unknown` và ngân sách corpus](06-unknown-va-ngan-sach-corpus.md) | Đánh giá trên corpus | Sự cần thiết của việc tách `Unknown` (chưa suy ra được) khỏi lỗi kiểu thực sự; cách dùng kết quả chạy trên kho 549 chương trình mẫu làm ngưỡng đánh giá. |

## Tiêu chí tự đánh giá

Người đọc có thể coi mình đạt mức hiểu cơ bản khi đáp ứng được các tiêu chí sau:

- **Mô tả đúng vai trò:** trình bày được trình kiểm kiểu kiểm tra chương trình vào thời điểm nào và nhằm mục đích gì.
- **Phân biệt khái niệm:** giải thích được sự khác nhau giữa “chưa suy ra được kiểu” và “đã xác định là lỗi kiểu”.
- **Đọc hiểu ví dụ:** với mỗi bài, nêu được ví dụ minh họa đang mô tả tình huống nào và vì sao kết quả kiểm kiểu là chấp nhận hoặc từ chối.
- **Lập luận nhân quả:** giải thích được ít nhất một trường hợp mà cách xử lý kiểu cũ dẫn đến kết quả chưa chính xác, và cách xử lý hiện hành khắc phục điều đó.
- **Đánh giá mức độ tổng quát:** nêu được ý nghĩa của việc kiểm thử trên một kho chương trình mẫu (corpus) thay vì chỉ dựa vào một vài ví dụ đơn lẻ.

## Tham chiếu

- [Đặc tả từ vựng và ngữ pháp ViScript](../../SPEC-lex.md) — tài liệu đặc tả ngôn ngữ trong kho mã.
- Mã nguồn và bộ kiểm thử của ViScript 0.45.0 trong kho mã này — nguồn sự thật kỹ thuật cho hành vi hiện hành.
- Hồ sơ quyết định thiết kế của dự án trong thư mục `agent/` — ngữ cảnh cho các thay đổi về hành vi kiểm kiểu.

*Ghi chú:* Tài liệu này có chức năng dẫn nhập và định hướng học tập; không dùng làm căn cứ thay thế cho đặc tả hoặc kết quả kiểm thử.
