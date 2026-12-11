# 01 — Kiểm kiểu tĩnh là gì, và vì sao cần nhãn `{error}`

**Mục tiêu của bài này (1 dòng):** Phân biệt được hai nghĩa của `{error}` — “đã báo lỗi thật” và “chưa suy ra được kiểu”.

## Mở đầu bằng ví dụ đời thường

Cô giáo chấm bài Toán. Có ba loại dấu cô hay ghi:

1. Dấu **sai** đỏ chót: “`2 + 'a' = 5` — sai, không cộng chữ với số được.”
2. Dấu **chưa chấm tới**: bài còn để trắng, cô chưa kịp nhìn, chứ không phải bài sai.
3. Dấu **không đọc được chữ**: tay học sinh viết quá xấu, cô không đoán nổi đáp án là số hay là chữ.

Nếu cô chỉ có đúng một dấu “sai” cho cả ba trường hợp trên, cả lớp sẽ hoảng loạn. Học sinh chưa được chấm cũng bị trừ điểm oan.

Trình kiểm kiểu tĩnh của ViScript cũng gặp đúng cảnh đó. Bài này dạy cách hiểu nhãn `{error}` trong ViScript.

## Kiểm kiểu tĩnh là gì?

**Kiểu** (*type*) là loại của một giá trị: số nguyên `int`, chữ `str`, đúng/sai `bool`. **Kiểm kiểu tĩnh** (*static type checking*) nghĩa là: trình biên dịch (chương trình dịch mã sang mã máy chạy được) kiểm kiểu **trước khi chạy**, chứ không đợi tới lúc chạy sai.

Nói ngắn gọn: thầy chấm đứng trước cổng trường. Bài nào ghi “số” mà nộp chữ là bị chặn ngay ở cổng, không phải đợi thi xong mới phát hiện.

Ví dụ đúng và ví dụ sai:

```vis
let n: int = 7        # hộp n ghi kiểu int, chứa số 7 -> đúng, qua cổng
let m: int = "s"      # hộp m ghi kiểu int, nhưng chứa chữ "s" -> bị chặn ở cổng
print(n)              # dòng này không chạy tới: cả chương trình đã bị dừng ở cổng kiểm tra
```

Dòng thứ hai bị chặn ngay lúc kiểm tra. Máy chưa chạy chương trình đã bị dừng. Mã lỗi thường gặp cho trường hợp này là `VS0412` (đọc là “lỗi không khớp kiểu khi ép biên”).

## Vậy `{error}` là nhãn gì?

Dấu ngoặc nhọn `{error}` không phải mã bạn tự viết. Nó là nhãn nội bộ do thầy chấm tự dán lên khi thầy **không suy ra được kiểu** của một chỗ nào đó.

“Suy ra” nghĩa là đoán có căn cứ. Ví dụ `1 + 2` thì thầy suy ra kiểu là `int`. Còn `fn(x): Ok(x)` thì `x` là số hay chữ? Thầy không có căn cứ, nên dán nhãn `{error}`.

Nhãn `{error}` có **hai nghĩa** hoàn toàn khác nhau. Nhầm hai nghĩa này là nguồn gốc của phần lớn rắc rối trong Đợt 2.

### Nghĩa 1: “Đã báo lỗi thật, đừng báo nữa”

Thầy đã thấy sai và đã ghi phiếu đỏ rồi. Nhãn `{error}` lúc này nghĩa là: “Chỗ này tôi đã xử lý rồi, đừng la nữa, kẻo la hai lần.”

Ví dụ:

```vis
fn main():
    let w: int = "s"   # sai thật: chữ mà ghi kiểu int, thầy báo VS0412 một lần
    print(w)           # đừng báo thêm lần nữa vì cùng một hộp w đã sai
```

Nếu thầy cứ báo đi báo lại, học sinh đọc hai ba dòng đỏ mà vẫn không biết sửa chỗ nào. Nhãn nghĩa 1 giống việc cô giáo gạch bài sai một lần rồi bỏ qua, không gạch thêm mười lần nữa.

### Nghĩa 2: “Chưa suy ra được, tạm để đó”

Thầy chưa đủ dữ kiện nên **chưa kết luận**. Nhãn `{error}` lúc này nghĩa là: “Tôi không biết kiểu của chỗ này, để sau xem có thêm dữ kiện không.”

Ví dụ kinh điển của Đợt 2:

```vis
fn main():
    let h = fn(x): Ok(x)              # h là hàm chưa chú thích: x là int hay str?
    let v: list[Result[int, str]] = [h("s")]  # gọi h("s") -> ruột là chữ, cần int
    print(v)                          # nếu thầy bỏ qua nhãn, máy sẽ in lặng sai kiểu
```

Chú thích từng dòng:

- `let h = fn(x): Ok(x)` — tạo một hàm ẩn danh (lambda). *Lambda* chỉ là tên gọi của “hàm viết tắt không đặt tên”. Hàm này lấy `x` rồi gói vào `Ok`. Nhưng `x` lúc tạo hàm chưa biết là số hay chữ.
- `h("s")` — gọi hàm với chữ `s`. Thầy suy ra được mỗi chuyện: ruột là chữ. Nhưng ô còn lại của `Result[int, str]` thì sao? Ở Bài 03 sẽ rõ.
- Nếu thầy bỏ qua, chương trình in lặng ra chữ `s` trong chỗ đáng lẽ chỉ chứa số. Đó gọi là **sai lặng** (*silent wrong*): không báo lỗi, không dừng, mà kết quả vẫn sai.

Nghĩa 2 giống dấu “chưa chấm tới” trên bài làm. Không phải sai. Chỉ là chưa có căn cứ để chấm.

## Vì sao dùng chung một nhãn lại gây rắc rối?

Hãy tưởng tượng cô giáo dùng cùng một bút đỏ cho cả “bài sai” lẫn “bài chưa chấm”.

- Nếu cô **tha** mọi dấu đỏ, bài sai thật cũng được qua. Đó là sai lặng.
- Nếu cô **trừ điểm** mọi dấu đỏ, bài chưa chấm cũng bị phạt oan. Đó là chối oan.

ViScript trước Đợt 2 dùng chung `{error}` cho cả hai nghĩa. Hệ quả:

- Có chỗ bị tha oan (sai lặng qua cổng).
- Có chỗ bị phạt oan (chương trình đúng bị chối).

Đợt 2 ST-515 tách hai nghĩa này ra. Nhãn mới cho nghĩa 2 sẽ là `Unknown` (“chưa biết”). Đó là việc của Bài 06. Bài 01 chỉ cần nhớ: một nhãn, hai nghĩa, rất dễ nhầm.

## Một ví dụ “chưa suy ra” nhưng vẫn đúng

Không phải cứ chưa suy ra là sai. Thầy có thể đợi thêm dữ kiện ở chỗ dùng.

```vis
let v = Err("e")                       # v gói lỗi "e": thầy chỉ biết ô Err là str
let xs: list[Result[int, str]] = [v]   # chỗ dùng nói rõ: cả Result[int, str]
print(xs)                              # in: [Err(e)] -> đúng, không phải lỗi
```

Ở đây `Err("e")` một mình chưa nói được ô `Ok` là gì. Nhưng khi đặt vào `list[Result[int, str]]`, chỗ chứa đã nói sẵn ô còn lại là `int`. Thầy học được thêm dữ kiện và cho qua.

Ví dụ này sẽ được mổ xẻ kỹ ở Bài 03. Nhớ ý chính: “chưa biết” có thể được lấp đầy khi thầy thấy chỗ dùng rõ ràng hơn.

## Hay bị hiểu nhầm

1. **“Thấy `{error}` là chương trình chắc chắn sai.”** Sai. `{error}` có nghĩa 2 là “chưa suy ra được”. Nhiều chương trình đúng vẫn chứa nhãn này ở bước trung gian.
2. **“Nhãn `{error}` là do người viết ghi vào.”** Sai. Bạn không tự viết `{error}` trong mã. Thầy chấm tự dán nhãn khi kiểm tra.
3. **“Cứ bỏ qua mọi `{error}` là an toàn.”** Sai. Bỏ qua cả nghĩa 1 sẽ bỏ lọt sai lặng, như chuyện `let w: int = x` ở Bài 05 sẽ cho thấy.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Thầy chấm ghi “chỗ này là `int` mà chứa chữ `s`”. Đây là nghĩa 1 hay nghĩa 2 của `{error}`? Vì sao?

**Câu 2.** Hàm `fn(x): Ok(x)` khi mới tạo chưa biết `x` là `int` hay `str`. Đây là nghĩa mấy? Thầy nên làm gì tiếp theo?

**Câu 3.** Vì sao dùng chung một nhãn cho hai nghĩa lại vừa gây sai lặng vừa gây chối oan?

### Đáp án

**Đáp án 1.** Nghĩa 1. Thầy đã có căn cứ chắc chắn (kiểu ghi là `int`, giá trị là chữ) và đã báo lỗi thật một lần.

**Đáp án 2.** Nghĩa 2. Thầy chưa có căn cứ về `x`. Thầy nên tạm giữ nhãn và đợi chỗ dùng, như chỗ dùng ghi rõ `Result[int, str]`.

**Đáp án 3.** Vì một nhãn bị ép phục vụ hai việc ngược nhau. Tha hết thì sai thật lọt qua (sai lặng). Phạt hết thì chỗ chưa rõ bị chối oan. Tách hai nghĩa ra mới xử lý đúng từng việc.

## Phần này dùng ở đâu trong dự án ViScript thật

- `crates/vis-types/src/tyck/hop.rs` — hàm `kiem_kieu_cuoi` là “cổng kiểu-cuối” đọc nhãn `{error}`. Chú thích trong mã ghi rõ hai vế tha / không tha.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`, hàm kiểm thử `ret_undet_elements_rejected` — chứa ca `let h = fn(x): Ok(x)` rồi `h("s")` ở Bài 01. Kỳ vọng là bị chối bằng mã `VS0412`, không phải in lặng.
- `crates/vis-types/src/tyck/mod.rs` — hàm `erase_gen` tạo ra nhiều nhãn `{error}`. Bài 02 sẽ giải thích vì sao hàm đó tồn tại.

Nhãn `{error}` nghe thì đáng sợ. Nhưng nếu hiểu hai nghĩa của nó, bạn đã cầm chìa khoá mở gần hết Đợt 2. Bài tiếp theo gặp một nguồn gốc khác của nhãn này: hàm generic và việc xoá kiểu.
