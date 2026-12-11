# Học tập — hiểu trình kiểm kiểu ViScript từ đầu

Bộ bài viết bằng tiếng Việt dễ hiểu, viết cho học sinh cấp 3 chưa biết về trình biên dịch.
Đi theo một câu chuyện liền mạch: thầy chấm (trình kiểm kiểu tĩnh) xịn ở chỗ nào, vì sao
có lúc chấm oan, có lúc bỏ lọt, và Đợt 2 ST-515 sửa các chỗ đó ra sao. Mỗi bài tự đứng
được, có ví dụ ViScript lấy từ kho mã thật của repo và bài tập nhỏ cuối bài.

| Bài | Nội dung chính |
|---|---|
| [00 — Lộ trình học](00-lo-trinh.md) | Học gì theo thứ tự nào, ôn vốn tối thiểu |
| [01 — Kiểu tĩnh và nhãn `{error}`](01-kieu-tinh-va-loi-error.md) | Vì sao cần nhãn "chưa biết", hai nghĩa của nó |
| [02 — Generic và biến `T`](02-generic-va-bien-T.md) | Hàm dùng chung nhiều kiểu, chuyện "xoá kiểu" |
| [03 — `Ok`/`Err` và ô ảo](03-ok-err-va-o-ao.md) | Vì sao `Err("e")` để trống ô `Ok` vẫn đúng |
| [04 — `await`/`spawn` và tên bản ghi](04-await-spawn-va-ten-ban-ghi.md) | Vì sao `await` lồng bị chối oan, mất tên |
| [05 — Pattern và cờ dấu vết](05-pattern-va-co-dau-vet.md) | Destructure `Ok(x)`, nhãn dán lên biến |
| [06 — `Unknown` và ngân sách corpus](06-unknown-va-ngan-sach-corpus.md) | Tách "chưa suy" khỏi "đã lỗi", thử trên 549 mẫu |

Nguồn sự thật kỹ thuật vẫn là mã + test trong repo và `agent/DECISIONS.md`;
bộ bài này chỉ là đường dẫn học tập, không thay đặc tả.
