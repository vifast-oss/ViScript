# Học tập — hiểu trình kiểm kiểu ViScript từ đầu

**Mục tiêu của bộ bài này (1 dòng):** Đi từ “thầy chấm là ai” tới “chấm an toàn cho cả lớp 549 mẫu” bằng ví dụ đời thường, không cần biết lập trình giỏi.

## Câu hỏi mở đầu

Bạn nộp bài Toán. Thầy chỉ ghi “sai”, không ghi sai vì đâu.

Bạn có biết phải sửa chỗ nào không? Khó lắm đúng không?

Bộ bài này kể về một thầy như vậy trong máy tính. Tên thầy là trình kiểm kiểu.

Thầy đứng ở cổng trước khi máy chạy chương trình.

Tự kiểm tra: Thầy kiểm kiểu đứng trước khi chạy, hay sau khi chạy?

## Bộ bài này kể chuyện gì?

Đi theo một câu chuyện liền mạch:

- Thầy kiểm kiểu xịn ở chỗ nào?
- Vì sao có lúc thầy chấm oan?
- Vì sao Đợt 2 ST-515 phải sửa thầy?

Mỗi bài tự đứng được. Nhưng đọc theo thứ tự 00 tới 06 sẽ dễ hiểu nhất.

| Bài | Nội dung chính |
|---|---|
| [00 — Lộ trình học](00-lo-trinh.md) | Học gì theo thứ tự nào, ôn vốn tối thiểu |
| [01 — Kiểu tĩnh và nhãn `{error}`](01-kieu-tinh-va-loi-error.md) | Vì sao cần nhãn “chưa biết”, hai nghĩa của nó |
| [02 — Generic và biến `T`](02-generic-va-bien-T.md) | Hàm dùng chung nhiều kiểu, chuyện “xoá kiểu” |
| [03 — `Ok`/`Err` và ô ảo](03-ok-err-va-o-ao.md) | Vì sao `Err("e")` để trống ô `Ok` vẫn đúng |
| [04 — `await`/`spawn` và tên bản ghi](04-await-spawn-va-ten-ban-ghi.md) | Vì sao `await` lồng bị chối oan, mất tên |
| [05 — Pattern và cờ dấu vết](05-pattern-va-co-dau-vet.md) | Tháo `Ok(x)`, nhãn dán lên biến |
| [06 — `Unknown` và ngân sách corpus](06-unknown-va-ngan-sach-corpus.md) | Tách “chưa suy” khỏi “đã lỗi”, thử trên 549 mẫu |

*Corpus*, đọc là “co-pớt”, tức là “kho chương trình mẫu để chấm thử”.

Kho mẫu ở đây là 549 chương trình mẫu. Thầy chấm mới phải qua được cả lớp đó.

Tự kiểm tra: *Corpus* 549 mẫu là một bài, hay cả một lớp bài?

## Cách học bộ bài này

1. Đọc đời thường trước. Đừng vội nhìn mã.
2. Gặp chữ tiếng Anh mới, đọc giải thích ngay tại chỗ.
3. Đọc code từng dòng. Mỗi dòng có chú thích.
4. Trả lời câu “Tự kiểm tra” sau mỗi đoạn ngắn.
5. Làm 3 câu bài tập cuối bài rồi mới mở đáp án.

Nguồn sự thật kỹ thuật vẫn là mã + test trong repo và `agent/DECISIONS.md`.

Bộ bài này chỉ là đường dẫn học tập, không thay đặc tả.

Tự kiểm tra: Bộ bài này thay đặc tả, hay chỉ là đường dẫn để học?
