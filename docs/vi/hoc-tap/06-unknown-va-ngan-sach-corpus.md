# 06 — Phân biệt `Unknown` và `{error}`, và nguyên tắc ngân sách sai lệch trên kho chương trình mẫu

## Mục tiêu học tập

Sau khi hoàn thành bài học này, người học có thể:

- Phân biệt được hai nhãn `Unknown` và `{error}` trong hệ thống kiểu của ViScript v0.44.0.
- Giải thích vì sao `Unknown` biểu thị trạng thái "chưa suy ra được", không phải một dạng lỗi nhẹ.
- Nhận diện các tình huống điển hình sinh ra `Unknown` trong quá trình suy kiểu.
- Hiểu nguyên tắc "hàng rào" khi thay đổi cơ chế kiểu: mỗi bước chỉ đổi một nhóm hành vi có kiểm soát.
- Diễn giải ý nghĩa của kho chương trình mẫu (`test/sem`) và phép đo hồi quy khi siết chặt quy tắc so khớp kiểu.
- Vận dụng quy tắc ngân sách sai lệch: khi số ca lệch vượt ngưỡng đã cam kết, phải dừng lại và đánh giá nguyên nhân.

## Điều kiện tiên quyết

Người học nên có các chuẩn bị sau:

- Đã đọc các bài 01–05 trong cùng bộ tài liệu học tập, đặc biệt là các khái niệm về cổng kiểm kiểu cuối, ô ảo trong `Ok`/`Err`, kiểu tổng quát bị xóa dấu vết, và dấu vết nguồn gốc biến.
- Nắm cú pháp ViScript cơ bản ở mức đọc hiểu: khai báo hàm, `let`, `if`/`else`, `match`/tháo mẫu, `Result`, danh sách.
- Có thể chạy các lệnh kiểm tra cơ bản của dự án trong môi trường mã nguồn ViScript.

## Nội dung cốt lõi

### 1. Hai nhãn cho hai trạng thái khác nhau

Trong quá trình suy kiểu, hệ thống cần phân biệt hai tình huống:

| Nhãn | Ý nghĩa | Bản chất | Ví dụ minh họa |
|---|---|---|---|
| `{error}` | Đã phát hiện lỗi kiểu thực sự | Kết luận sai | `let w: int = "s"` |
| `Unknown` | Chưa đủ thông tin để kết luận | Trạng thái tạm thời | `fn(x): Ok(x)` tại thời điểm định nghĩa hàm |

Trong thông báo lỗi hiện tại, `Unknown` được hiển thị dưới dạng `{chua-suy}`.

Điểm cốt lõi là `Unknown` không phải "lỗi nhẹ hơn" `{error}`. `{error}` là kết luận đã sai; `Unknown` là dấu hiệu cho biết hệ thống còn thiếu thông tin và cần hoãn kết luận. Nếu gộp hai trạng thái này vào cùng một nhãn, người đọc sẽ không phân biệt được đâu là ca cần sửa ngay, đâu là ca cần thêm thông tin hoặc xử lý theo giai đoạn.

### 2. Các nguồn sinh `Unknown`

`Unknown` có thể xuất hiện từ nhiều điểm trong quá trình suy kiểu. Có thể hình dung mỗi điểm là một "ô chưa điền" trong hồ sơ: ô chưa điền không đồng nghĩa với hồ sơ sai.

| Nguồn | Mô tả kỹ thuật | Diễn giải trực quan |
|---|---|---|
| `first_known` (giá trị đầu tiên biết được) | Khi hai nhánh hợp lưu (`if`/`match`), nhánh đã suy ra kiểu được dùng làm chuẩn; nhánh còn chưa rõ nhận `Unknown`. | Hai nguồn dữ liệu hợp lại, lấy nguồn đã rõ làm mốc. |
| `fallback` (đường dự phòng) | Đường hạ mã hoặc suy luận không trả lời được kiểu ở thời điểm hiện tại. | Ô thông tin chưa có căn cứ để điền. |
| Lambda thiếu chú thích | Hàm ẩn danh chưa có đủ chú thích kiểu cho tham số hoặc kết quả. | Đầu vào chưa được khai báo hồ sơ. |
| Ô ảo của constructor | Ô kiểu chưa được đích sử dụng điền tên, thường gặp với `Ok`/`Err`. | Ô chờ ngữ cảnh điền nốt thông tin. |

Ví dụ, khi hợp hai nhánh trả về `[Err("x")]` và `[Ok(1)]`, các ô ảo của `Ok`/`Err` có thể tạm là `Unknown`. Nhờ cơ chế chọn "giá trị đầu tiên biết được", hệ thống có thể hợp nhất hai nhánh thành một kiểu chung hợp lệ, thay vì kết luận sai oan.

### 3. Hàng rào thay đổi (fence)

Khi sửa hệ thống kiểu, một thay đổi có vẻ nhỏ có thể làm lệch hàng loạt chương trình vốn đang đúng. Vì vậy, cần đặt "hàng rào" cho mỗi bước sửa: chỉ thay đổi một nhóm hành vi đã khai báo trước.

Nguyên tắc hàng rào trong bối cảnh tách `Unknown` khỏi `{error}` gồm:

1. **Thêm nhãn mới nhưng chưa đổi hành vi tương thích rộng**: đưa `Unknown` vào hệ thống, nhưng chưa đồng thời gỡ cơ chế cho qua (wildcard) ở mọi nơi.
2. **Chỉ chuyển các nguồn chưa suy rẻ sang `Unknown`**: ưu tiên các điểm sinh `Unknown` có phạm vi rõ, dễ quan sát.
3. **Chặn riêng theo giai đoạn**: chỉ sau khi có số đo, mới siết chặt từng cổng liên quan đến `Unknown`.
4. **Không đụng đồng thời các đường xử lý kiểu cũ nhạy cảm**: các đường xóa/thay kiểu tổng quát đã có cần được giữ nguyên trong bước tách nhãn, để cô lập nguyên nhân nếu phát sinh sai lệch.

Lý do của hàng rào là khả năng quy kết nguyên nhân. Nếu vừa tách nhãn, vừa gỡ wildcard, vừa đổi đường thay kiểu tổng quát trong cùng một lần, thì khi kho mẫu chuyển đỏ hàng loạt, người sửa không biết lỗi đến từ bước nào.

### 4. Kho chương trình mẫu và phép đo hồi quy

Để đánh giá một thay đổi về suy kiểu, cần một tập mẫu có kết quả kỳ vọng rõ ràng.

| Tập mẫu | Quy mô | Vai trò |
|---|---|---|
| `test/sem` | 566 chương trình (516 tệp `.vis` + 50 tệp `.vish`) | Kiểm tra ngữ nghĩa và hành vi kỳ vọng của trình biên dịch/thông dịch |
| Bộ conformance | 577 chương trình | Kiểm định hai đường thực thi cho cùng kết quả (tính tương thích hành vi) |

Mỗi chương trình mẫu có kết quả mong đợi: hoặc chạy ra đúng đầu ra, hoặc bị từ chối bằng mã lỗi xác định. Một ca "xanh" là ca cho kết quả đúng như kỳ vọng; một ca "đỏ" là ca cho kết quả sai hoặc bị từ chối không đúng.

Kho mẫu đóng vai trò lưới an toàn: thay đổi nào làm tăng số ca đỏ ngoài phạm vi đã dự tính là thay đổi chưa an toàn để tiếp tục mở rộng.

### 5. Thí nghiệm siết chặt hàm `same()`

`same()` là hàm so sánh hai kiểu có giống hệt nhau hay không. Một phương án mạnh tay là siết `same()` để không còn coi `{error}` như một giá trị cho qua ở mọi ngữ cảnh.

Kết quả đo trên hai tập mẫu độc lập cho thấy:

| Phép đo | Trước | Sau khi siết chặt | Xanh → đỏ | Đỏ → xanh |
|---|---:|---:|---:|---:|
| `test/sem` | 549 | 474 | 75 | 0 |
| Conformance | 577 | 486 | 91 | 0 |

Nhận xét quan trọng:

- Có 75 ca ở `test/sem` chuyển từ xanh sang đỏ.
- Không có ca nào chuyển từ đỏ sang xanh.
- Hai phép đo độc lập cho cùng hướng lệch.

Kết luận: siết chặt một phát không giúp cứu các ca sai lặng trên kho mẫu hiện có, nhưng lại tạo ra nhiều ca bị từ chối oan. Đây là bằng chứng cho thấy cần tách `Unknown` và xử lý theo từng nhóm nguyên nhân, thay vì siết đồng loạt.

### 6. Phân nhóm nguyên nhân của 75 ca đỏ

75 ca đỏ ở `test/sem` có thể gom theo nguyên nhân kỹ thuật. Việc phân nhóm giúp xác định thứ tự xử lý và đặt ngân sách cho từng bước.

| Nhóm | Số ca | Nguyên nhân kỹ thuật |
|---|---:|---|
| G1 — ô ảo của constructor | 35 | `Ok`/`Err` còn ô kiểu chờ đích điền tên; siết chặt làm ô này bị coi là không khớp. |
| G2 — kiểu tổng quát bị xóa | 16 | Tham số kiểu tổng quát bị xóa dấu vết trong đường xử lý cũ. |
| G3 — giá trị rỗng chưa có kiểu phần tử | 7 | `[]` hoặc `None` chưa đủ thông tin kiểu phần tử. |
| G4 — lambda thiếu chú thích | 7 | Hàm ẩn danh chưa có chú thích kiểu đủ để suy luận chặt. |
| G5 — tự tham chiếu trong trait | 7 | Trường hợp `Self`/trait tự tham chiếu trong ràng buộc hành vi. |
| G6 — lệnh hệ thống | 3 | Trường hợp liên quan đến lệnh hệ thống (`cmd`). |

Tổng cộng: 35 + 16 + 7 + 7 + 7 + 3 = 75.

Nhóm G1 chiếm tỷ trọng lớn nhất, vì vậy cần được xử lý bằng cơ chế điền ô ảo theo đích, không thể chỉ siết so khớp kiểu.

### 7. Ngân sách sai lệch và quy tắc dừng

"Ngân sách sai lệch" ở đây không phải ngân sách tiền. Đó là số ca được phép chuyển từ xanh sang đỏ trong một bước sửa, được cam kết trước khi thực hiện.

Ví dụ ngân sách cho bước tách `Unknown`:

| Nhóm | Ngân sách cho phép | Ý nghĩa vận hành |
|---|---:|---|
| G1 — ô ảo constructor | 0 | Không được làm hỏng thêm ca thuộc nhóm này. |
| G2 — kiểu tổng quát bị xóa | 0 | Giữ nguyên hành vi cũ trong bước này. |
| G3 — giá trị rỗng | 0 | Không được từ chối oan danh sách rỗng/`None`. |
| G5 — tự tham chiếu trait | 0 | Giữ nguyên hành vi cũ trong bước này. |

Quy tắc dừng:

1. Mỗi bước chỉ được thay đổi phân loại trong đúng nhóm nguyên nhân đã khai báo.
2. Nếu xuất hiện ca đỏ ngoài ngân sách đã khai báo, phải dừng bước đó và chờ quyết định kỹ thuật mới; không tự nới ngân sách.
3. Mọi bước chạm vào trình biên dịch phải qua cổng kiểm nhanh và phép so sánh hồi quy quy mô lớn.

Các lệnh kiểm chứng điển hình:

```bash
./vis-dev gate --fast
VIS_DIFF_N=100000 ./bin/vis-diff
```

Với phép so sánh hồi quy, dấu hiệu đạt là không có lệch (`lech=0`).

### 8. Tổng hợp mối liên hệ giữa các khái niệm

Bốn ý tưởng sau bổ trợ cho nhau nhưng không thay thế nhau:

- **`Unknown`**: biểu thị trạng thái chưa suy ra được.
- **Dấu vết nguồn gốc**: cho biết một giá trị sinh ra từ vị trí chưa rõ.
- **Ô ảo constructor**: cho biết một ô kiểu đang chờ ngữ cảnh đích điền nốt.
- **Ngân sách sai lệch**: cho biết mức lệch tối đa được phép khi sửa một nhóm nguyên nhân.

Khi một ca bị từ chối, việc phân loại đúng nguyên nhân giúp tránh hai sai lầm: bỏ sót lỗi thật, hoặc sửa quá tay làm hỏng ca đang đúng.

## Ví dụ minh hoạ

### Ví dụ 1: `Unknown` tại thời điểm tạo hàm

```vis
fn main():
    let h = fn(x): Ok(x)     # lúc tạo hàm: x là Unknown, chưa biết kiểu
    let v = h("s")           # gọi với chuỗi: ruột dần rõ, vỏ Ok còn có thể chưa đủ thông tin
    print(v)                 # in tự do: không ép biên kiểu mới
```

Diễn giải: tại thời điểm tạo `h`, hệ thống chưa biết `x` là số hay chuỗi. Gắn `Unknown` phản ánh đúng trạng thái thiếu thông tin. Khi gọi `h("s")`, thông tin kiểu tăng lên; việc có chấp nhận hay từ chối tiếp theo phụ thuộc vào biên kiểu mà ngữ cảnh yêu cầu.

### Ví dụ 2: Hợp nhánh với ô ảo của `Result`

```vis
fn chon(b: bool) -> list[Result[int, str]]:
    if b:
        [Err("x")]     # ô Ok ảo -> Unknown
    else:
        [Ok(1)]        # ô Err ảo -> Unknown
```

Diễn giải: mỗi nhánh chỉ xác định được một phía của `Result`. Ô còn lại là ô ảo chưa điền. Khi hợp nhánh, cơ chế chọn giá trị đầu tiên biết được cho phép ghép thành `list[Result[int, str]]` nếu các phần đã biết tương thích.

### Ví dụ 3: Trường hợp bị từ chối đúng ngân sách

```vis
# Ví dụ minh họa: một ca thuộc nhóm từ chối có kiểm soát.
fn f() -> Result[int, str]:
    Err("e")          # ô Ok ảo phải được xử lý theo quy tắc đã định
```

Diễn giải: đây là kiểu tình huống cần được phân loại đúng nhóm nguyên nhân. Nếu quy tắc xử lý ô ảo chưa đúng, chương trình có thể bị từ chối oan; nếu quy tắc chặn được đặt đúng, ca này giúp xác nhận cổng kiểm soát hoạt động như dự kiến.

### Ví dụ 4: Trình tự kiểm chứng một bước sửa

```bash
./vis-dev gate --fast
VIS_DIFF_N=100000 ./bin/vis-diff
```

Diễn giải: cổng kiểm nhanh xác nhận các kiểm tra cơ bản của dự án vẫn đạt. Phép so sánh hồi quy quy mô lớn kiểm tra xem thay đổi có làm lệch hành vi ngoài ngân sách hay không; kết quả cần đạt không lệch (`lech=0`).

## Bài tập/kiểm chứng

### Câu hỏi tự kiểm tra

1. `Unknown` khác `{error}` ở điểm bản chất nào?
2. Vì sao không nên vừa tách `Unknown` vừa gỡ cơ chế wildcard trong cùng một bước?
3. Kho `test/sem` gồm những thành phần nào và có tổng bao nhiêu chương trình?
4. Phép đo siết chặt `same()` trên `test/sem` cho kết quả nào? Có ca nào từ đỏ chuyển sang xanh không?
5. Nhóm nguyên nhân nào lớn nhất trong 75 ca đỏ, và con số là bao nhiêu?
6. Nếu một bước sửa có ngân sách 0 cho nhóm G1 nhưng làm 2 ca G1 chuyển từ xanh sang đỏ, cần xử lý thế nào?

### Gợi ý đáp án

1. `Unknown` biểu thị trạng thái chưa đủ thông tin để kết luận kiểu; `{error}` biểu thị lỗi kiểu đã được xác định.
2. Vì khi có sai lệch hàng loạt, sẽ không cô lập được nguyên nhân. Mỗi bước cần thay đổi một nhóm hành vi để quan sát tác động.
3. `test/sem` gồm 516 tệp `.vis` và 50 tệp `.vish`, tổng 566 chương trình.
4. Kết quả là 549 → 474, tức 75 ca chuyển từ xanh sang đỏ; không có ca nào chuyển từ đỏ sang xanh (0 ca).
5. Nhóm G1 (ô ảo của constructor) lớn nhất, với 35 ca.
6. Phải dừng bước sửa đó, không tự nới ngân sách, rồi phân tích nguyên nhân và chờ quyết định kỹ thuật phù hợp.

### Bài tập kiểm chứng thực hành

- Chọn một chương trình mẫu trong `test/sem/` có dùng `Result` hoặc danh sách rỗng, đọc cặp mã nguồn/kết quả kỳ vọng và giải thích vì sao ca đó nhạy với việc suy kiểu.
- Chạy cổng kiểm nhanh:

```bash
./vis-dev gate --fast
```

- Khi cần đánh giá hồi quy hành vi ở quy mô lớn, chạy:

```bash
VIS_DIFF_N=100000 ./bin/vis-diff
```

Quan sát dấu hiệu `lech=0` trong báo cáo kết quả.

## Tham chiếu

- Tài liệu học tập liên quan trong cùng bộ: `docs/hoc-tap/01-kieu-tinh-va-loi-error.md` đến `docs/hoc-tap/05-pattern-va-co-dau-vet.md`.
- Đặc tả từ vựng và cú pháp: `docs/SPEC-lex.md`.
- Tài liệu thiết kế ngôn ngữ: `docs/ViScript-thiet-ke.md`.
- Kho chương trình mẫu ngữ nghĩa: `test/sem/`.
- Các lệnh kiểm chứng dự án: `vis-dev`, `bin/vis-diff` (xem hướng dẫn sử dụng trong `AGENTS.md` và mã nguồn kịch bản tương ứng).
- Mã nguồn kiểm tra và suy kiểu liên quan đến `Unknown`/so khớp kiểu nằm trong `crates/vis-cli/tests/` và `crates/vis-types/src/`.
