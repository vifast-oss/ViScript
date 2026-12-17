# ADR-034 — Cơ chế giữ kết nối HTTP/1.1, giải mã thân yêu cầu theo chunked và đường ống yêu cầu có giới hạn

## Tóm tắt

Tài liệu này ghi nhận quyết định kiến trúc đối với lớp máy chủ HTTP trong giai đoạn 0.8-B (VD-927, ST-972). Quyết định thiết lập ba hành vi liên quan chặt chẽ: (i) duy trì kết nối theo ngữ nghĩa HTTP/1.1 với chính sách mặc định rõ ràng; (ii) tiếp nhận thân yêu cầu mã hóa `chunked` theo cơ chế giải mã tăng dần và theo nguyên tắc từ chối an toàn (fail-closed); (iii) cho phép pipelining ở mức có kiểm soát thông qua việc bảo toàn phần byte dư và áp dụng các giới hạn thời gian, kích thước, số lượng yêu cầu trên mỗi kết nối. Quyết định này thay thế một phần hành vi được quy định trước đó tại ADR-018 và ADR-020.

## Bối cảnh

Trước quyết định này, hành vi máy chủ HTTP chịu các ràng buộc sau:

- Theo ADR-018 §3, thân yêu cầu dùng `chunked` bị từ chối với mã trạng thái `501`, và máy chủ luôn gửi `Connection: close`.
- Theo ADR-020 §3.3, giới hạn vòng lặp sự kiện được giữ nguyên; bộ xử lý (handler) vẫn vận hành tuần tự trên một luồng.

Các ràng buộc trên làm đơn giản hóa triển khai nhưng ngăn cản việc tái sử dụng kết nối của máy khách/proxy và không hỗ trợ các yêu cầu `chunked` hợp lệ. Do đó, cần một đặc tả hành vi mới vừa mở rộng khả năng tương thích, vừa bảo toàn các biên an toàn về tài nguyên và tính dự đoán của máy chủ.

## Quyết định

Máy chủ áp dụng các quy tắc sau:

| Hạng mục | Hành vi được quy định |
|---|---|
| Duy trì kết nối (keep-alive) | Với HTTP/1.1, kết nối được giữ mặc định trừ khi có `Connection: close`. Với HTTP/1.0, kết nối chỉ được giữ khi có `Connection: keep-alive`. Phản hồi mang trường `Connection` tương ứng (`keep-alive` hoặc `close`). |
| `Transfer-Encoding` | Chỉ chấp nhận đúng một token `chunked` đứng một mình. Trường hợp `Transfer-Encoding` rỗng, gộp nhiều giá trị, không xác định, lặp lại, hoặc có tham số đều bị từ chối với `501` và kết nối bị đóng (fail-closed). |
| HTTP/1.0 kết hợp `chunked` | Thân yêu cầu được giải mã, sau đó kết nối bị đóng (`giu_ket_noi = false`). |
| Thân yêu cầu `chunked` | Giải mã theo cơ chế tăng dần (`DocChunked`). Thân vượt quá 8 MiB bị từ chối với `413` tại dòng kích thước. Trailer vượt quá 64 KiB bị từ chối với `431`. Dòng kích thước dài hơn 8192 B, giá trị hex sai, CRLF sai, hoặc trailer dạng obs-fold đều bị từ chối với `400`. Kết thúc tệp (EOF) xảy ra giữa thân bị từ chối với `400`. |
| Pipelining | Cho phép ở mức có giới hạn: phần byte dư sau thân hoặc sau chunk kết thúc (`0`) được bảo toàn làm `du_lai` cho yêu cầu kế tiếp, và bộ đệm được xét trước khi đọc thêm. Phần header vượt `MAX_HEADER + 4` bị từ chối với `431`. |
| Giới hạn kết nối | Thời gian chờ header: 5 giây; thời gian chờ thân (bao gồm cả `chunked`): 5 giây; thời gian chờ ghi: 30 giây; thời gian chờ rảnh keep-alive: 20 giây (đóng im lặng nếu chưa có byte kế tiếp); tối đa 1000 yêu cầu trên mỗi kết nối. |
| Phản hồi không có thân | Khung phản hồi không thân gồm `204`, `304`, và phản hồi cho phương thức `HEAD` vẫn giữ `keep-alive` khi máy khách cho phép. Mọi phản hồi `1xx` (kể cả `101`, `103`) buộc đóng kết nối. |
| `serve_once` | Ép `Connection: close` và đóng kết nối sau phản hồi đầu tiên, kể cả khi máy khách yêu cầu keep-alive. |
| Phạm vi ngoài quyết định (non-goal) | Không bao gồm: TLS máy chủ native, phản hồi `chunked` (phản hồi luôn dùng `Content-Length`), xử lý song song nhiều luồng cho handler, `Expect: 100-continue`, và nâng cấp giao thức `101`. |

## Lý do và phương án thay thế

### Lý do lựa chọn

1. **Tương thích và hiệu năng kết nối**: Việc giữ kết nối theo ngữ nghĩa HTTP/1.1 giảm chi phí thiết lập lại kết nối khi máy khách hoặc proxy tái sử dụng kết nối, đồng thời vẫn giữ mô hình handler tuần tự một luồng như đã được xác lập ở ADR-020 §3.3.
2. **An toàn theo nguyên tắc từ chối**: Cách tiếp cận fail-closed đối với `Transfer-Encoding` (chỉ chấp nhận đúng token `chunked` đứng một mình) giảm bề mặt nhập nhằng cú pháp, vốn là nguồn gốc phổ biến của các sai lệch diễn giải giữa các thành phần trung gian.
3. **Kiểm soát tài nguyên có định lượng**: Các giới hạn về kích thước (8 MiB cho thân, 64 KiB cho trailer, 8192 B cho dòng kích thước, `MAX_HEADER + 4` cho header), thời gian (5 s/5 s/30 s/20 s) và số lượng (1000 yêu cầu/kết nối) đặt ra biên trên rõ ràng cho mức tiêu thụ bộ nhớ và thời gian chiếm giữ kết nối.
4. **Tính tương thích ngược có kiểm soát**: `serve_once` vẫn giữ ngữ nghĩa đóng sau một phản hồi; các phản hồi không thân (`204/304/HEAD`) được phép keep-alive khi phù hợp, trong khi mọi `1xx` buộc đóng để tránh trạng thái giao thức mơ hồ.

### Phương án thay thế đã xem xét/được thay thế

- **Duy trì hành vi cũ (đóng kết nối sau mọi phản hồi, từ chối `chunked` bằng `501`)**: đây là phương án được ADR-018 §3 quy định trước đó. Phương án này đơn giản nhưng làm mất khả năng tái sử dụng kết nối và loại bỏ hỗ trợ cho thân `chunked` hợp lệ; vì vậy bị thay thế bởi quyết định hiện hành.
- **Pipelining không giới hạn hoặc không bảo toàn byte dư một cách tường minh**: không được chọn, vì làm tăng rủi ro tiêu thụ tài nguyên và làm mơ hồ ranh giới yêu cầu; quyết định hiện hành chọn mô hình có trần với cơ chế `du_lai` xét trước khi đọc.
- **Mở rộng sang các khả năng ngoài phạm vi (TLS native, chunked response, handler song song, `Expect: 100-continue`, nâng cấp `101`)**: được xác định là non-goal trong giai đoạn này để giữ bề mặt thay đổi nhỏ, có thể kiểm chứng và nhất quán với mô hình handler tuần tự.

## Hệ quả

- **Lợi ích**: Máy khách và proxy có thể tái sử dụng kết nối, qua đó giảm chi phí bắt tay lặp lại ở tầng kết nối ứng dụng.
- **Nghĩa vụ vận hành**: Hệ thống vẫn cần được đặt sau reverse proxy để đảm nhận TLS và các biện pháp giới hạn tài nguyên ở mức hạ tầng, bởi máy chủ hiện chưa có TLS native và chưa có cơ chế chống DDoS phân tán.
- **Thay đổi hành vi so với phiên bản 0.7**: (i) yêu cầu `chunked` hợp lệ không còn bị trả về `501`; (ii) phản hồi `204/304` không còn bị buộc `Connection: close`; (iii) `serve_once` vẫn đóng sau một phản hồi. Cần ghi nhận các thay đổi này trong ghi chú phát hành 0.8.0.
- **Tác động giao diện lập trình**: `API-STD` và `API-CODES` không thay đổi, vì các mã `400/408/413/431/501` được sử dụng ở đây là mã trạng thái HTTP.

## Trạng thái

**Chấp nhận** (VD-927, sóng 0.8-B, ST-972).

## Tham chiếu

- ADR-018 — `ADR-018-http-serve.md` §3 (phần bị thay thế: từ chối `chunked` bằng `501`, luôn `Connection: close`).
- ADR-020 — `ADR-020-http-server-production.md` §3.3 (giữ nguyên giới hạn vòng lặp sự kiện; handler vẫn tuần tự một luồng).
- Ghi chú lịch sử trong quyết định này: hành vi thay đổi so với 0.7; cần ghi release-note 0.8.0.
