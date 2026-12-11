# 01 — Kiểm kiểu tĩnh là gì, và vì sao cần nhãn `{error}`

**Mục tiêu của bài này (1 dòng):** Phân biệt được hai nghĩa của `{error}` — “đã báo lỗi thật” và “chưa suy ra được kiểu”.

## Câu hỏi mở đầu

Cô giáo chấm bài Toán trên bàn có ba loại dấu.

- Dấu **sai** đỏ chót: “`2 + 'a' = 5` — sai, không cộng chữ với số được”.
- Dấu **chưa chấm tới**: bài còn để trắng. Cô chưa kịp nhìn, chứ không phải bài sai.
- Dấu **không đọc được chữ**: tay học sinh viết quá xấu. Cô không đoán nổi đáp án là số hay chữ.

Nếu cô chỉ có đúng một dấu “sai” cho cả ba trường hợp, cả lớp sẽ hoảng loạn.

Học sinh chưa được chấm cũng bị trừ điểm oan. Học sinh thật sự sai thì cũng bị la như vậy.

Trình kiểm kiểu của ViScript cũng gặp đúng cảnh đó.

Tự kiểm tra: Nếu cô giáo chỉ có một dấu “sai”, học sinh chưa được chấm sẽ bị sao?

## Kiểm kiểu tĩnh là gì?

**Kiểu**, tiếng Anh là *type*, đọc là “tai-p”. *Type* tức là “loại của một giá trị”.

Ví dụ các kiểu hay gặp:

- `int`, tức là số nguyên, như `7`.
- `str`, tức là chuỗi chữ, như `"An"`.
- `bool`, tức là đúng / sai, như `true` hay `false`.

**Kiểm kiểu tĩnh**, tiếng Anh là *static type checking*. Đọc là “sờ-tá-tíc tai chéc-kinh”.

Nghĩa của nó là: thầy kiểm kiểu **trước khi chạy**. Không đợi tới lúc chạy sai mới phát hiện.

Nói ngắn gọn: thầy đứng trước cổng trường. Bài ghi “số” mà nộp chữ là bị chặn ngay ở cổng.

```text
Đời thường                Trong lập trình
-----------------------   -----------------------------
Bài ghi đáp án là số      Hộp ghi kiểu int
Bài nộp chữ "s"           Hộp chứa chữ "s"
Cô chặn ở cổng            Thầy chặn bằng lỗi VS0412
Chưa được vào thi          Chương trình chưa được chạy
```

Ví dụ đúng và ví dụ sai:

```vis
let n: int = 7        # hộp n ghi kiểu int, chứa số 7 -> đúng, qua cổng
let m: int = "s"      # hộp m ghi kiểu int, nhưng chứa chữ "s" -> bị chặn ở cổng
print(n)              # dòng này không chạy tới: cả chương trình đã dừng ở cổng
```

Dòng thứ hai bị chặn ngay lúc kiểm tra. Máy chưa chạy chương trình đã bị dừng.

Mã lỗi thường gặp cho trường hợp này là `VS0412`. Đọc là “lỗi không khớp kiểu khi ép vào biên”.

Tự kiểm tra: Hộp ghi `int` mà chứa chữ `"s"` thì đúng hay sai? Thầy chặn lúc nào?

## Vậy `{error}` là nhãn gì?

> **Cập nhật cách hiển thị:** từ lát Unknown (ST-515e), nhãn mới `{chua-suy}` xuất hiện song song — ruột thật có thể là chữ, nhưng kiểu vẫn là `{chua-suy}` (chưa suy ra được) chứ không phải `{error}` (đã báo lỗi). Bài này kể theo thời điểm trước khi tách hai nhãn; chỗ nào viết `{error}` mà ý là "chưa suy được" thì nay đọc là `{chua-suy}`.


Dấu ngoặc nhọn `{error}` không phải mã bạn tự viết.

Nó là nhãn nội bộ do thầy chấm tự dán lên. Thầy dán khi thầy **không suy ra được kiểu** của một chỗ nào đó.

“Suy ra” tức là “đoán có căn cứ”. Ví dụ `1 + 2` thì thầy suy ra kiểu là `int`. Vì cộng hai số nguyên thì ra số nguyên.

Còn `fn(x): Ok(x)` thì sao? `x` là số hay chữ? Thầy không có căn cứ. Nên thầy dán nhãn `{error}`.

Nhãn `{error}` có **hai nghĩa** hoàn toàn khác nhau.

Nhầm hai nghĩa này là nguồn gốc của phần lớn rắc rối trong Đợt 2 ST-515.

Tự kiểm tra: Nhãn `{error}` là do bạn tự viết vào mã, hay do thầy tự dán lên?

## Nghĩa 1: “Đã báo lỗi thật, đừng báo nữa”

Đời thường: thầy đã thấy sai và đã ghi phiếu đỏ rồi.

Nhãn `{error}` lúc này nghĩa là: “Chỗ này tôi đã xử lý rồi. Đừng la nữa, kẻo la hai lần.”

```vis
fn main():
    let w: int = "s"   # sai thật: chữ mà ghi kiểu int, thầy báo VS0412 một lần
    print(w)           # đừng báo thêm lần nữa: cùng một hộp w đã sai rồi
```

Nếu thầy cứ báo đi báo lại, học sinh đọc hai ba dòng đỏ mà vẫn không biết sửa chỗ nào.

Nhãn nghĩa 1 giống việc cô giáo gạch bài sai một lần rồi bỏ qua. Không gạch thêm mười lần nữa.

```text
Nghĩa 1: ĐÃ BIẾT LÀ SAI
+-----------------------------+
| Phiếu đỏ đã dán             |
| "Sai rồi. Đừng dán thêm."   |
+-----------------------------+
```

Tự kiểm tra: Hộp `w` ghi `int` mà chứa chữ. Đây là nghĩa 1 hay nghĩa 2?

## Nghĩa 2: “Chưa suy ra được, tạm để đó”

Đời thường: thầy chưa đủ dữ kiện nên **chưa kết luận**.

Nhãn `{error}` lúc này nghĩa là: “Tôi không biết kiểu của chỗ này. Để sau xem có thêm dữ kiện không.”

Ví dụ kinh điển của Đợt 2:

```vis
fn main():
    let h = fn(x): Ok(x)              # h là hàm chưa ghi kiểu: x là int hay str?
    let v: list[Result[int, str]] = [h("s")]  # gọi h("s"): ruột là chữ, đích cần int
    print(v)                          # nếu thầy bỏ qua nhãn, máy sẽ in lặng sai kiểu
```

Chú thích từng dòng:

- `let h = fn(x): Ok(x)` — tạo một hàm ẩn danh. *Lambda*, đọc là “lam-đa”, tức là “hàm viết tắt không đặt tên”. Hàm này lấy `x` rồi gói vào `Ok`. Nhưng `x` lúc tạo hàm chưa biết là số hay chữ.
- `h("s")` — gọi hàm với chữ `s`. Thầy suy ra được mỗi chuyện: ruột là chữ. Nhưng ô còn lại của `Result[int, str]` thì sao? Ở Bài 03 sẽ rõ.
- Nếu thầy bỏ qua, chương trình in lặng ra chữ `s` trong chỗ đáng lẽ chỉ chứa số.

Chuyện đó gọi là **sai lặng**. Tiếng Anh là *silent wrong*, đọc là “sai-lần rông”.

*Silent wrong* tức là: không báo lỗi, không dừng, mà kết quả vẫn sai. Đây là lỗi nguy hiểm nhất, vì không ai biết là sai.

```text
Nghĩa 2: CHƯA BIẾT, CHƯA KẾT LUẬN
+-----------------------------+
| Phiếu trắng                 |
| "Chưa chấm tới. Để đó đã."  |
+-----------------------------+
```

Tự kiểm tra: Hàm `fn(x): Ok(x)` khi mới tạo, thầy đã biết `x` là `int` hay `str` chưa?

## Vì sao dùng chung một nhãn lại gây rắc rối?

Hãy tưởng tượng cô giáo dùng cùng một bút đỏ cho cả “bài sai” lẫn “bài chưa chấm”.

- Nếu cô **tha** mọi dấu đỏ, bài sai thật cũng được qua. Đó là sai lặng.
- Nếu cô **trừ điểm** mọi dấu đỏ, bài chưa chấm cũng bị phạt oan. Đó là chối oan.

ViScript trước Đợt 2 dùng chung `{error}` cho cả hai nghĩa. Hệ quả là:

- Có chỗ bị tha oan. Sai lặng lọt qua cổng.
- Có chỗ bị phạt oan. Chương trình đúng bị chối.

| Cách cô giáo xử lý | Hệ quả trong lớp | Hệ quả trong ViScript |
|---|---|---|
| Tha hết mọi dấu đỏ | Bài sai cũng qua | Sai lặng lọt qua |
| Phạt hết mọi dấu đỏ | Bài chưa chấm cũng bị phạt | Chương trình đúng bị chối oan |

Đợt 2 ST-515 tách hai nghĩa này ra. Nhãn mới cho nghĩa 2 sẽ là `Unknown`, tức là “chưa biết”. Đó là việc của Bài 06.

Bài này chỉ cần nhớ một câu: một nhãn, hai nghĩa, rất dễ nhầm.

Tự kiểm tra: Tha hết thì bị lỗi gì? Phạt hết thì bị lỗi gì?

## Một ví dụ “chưa suy ra” nhưng vẫn đúng

Không phải cứ chưa suy ra là sai.

Thầy có thể đợi thêm dữ kiện ở chỗ dùng. Giống cô giáo đợi đọc kỹ hơn mới chấm vậy.

```vis
let v = Err("e")                       # v gói lỗi "e": thầy chỉ biết ô Err là str
let xs: list[Result[int, str]] = [v]   # chỗ dùng nói rõ: cả một Result[int, str]
print(xs)                              # in ra: [Err(e)] -> đúng, không phải lỗi
```

Ở đây `Err("e")` một mình chưa nói được ô `Ok` là gì.

Nhưng khi đặt vào `list[Result[int, str]]`, chỗ chứa đã nói sẵn ô còn lại là `int`.

Thầy học được thêm dữ kiện và cho qua.

Ví dụ này sẽ được mổ kỹ ở Bài 03. Nhớ ý chính: “chưa biết” có thể được lấp đầy khi thầy thấy chỗ dùng rõ ràng hơn.

```text
Một mình Err("e")              Đặt vào đích rõ nghĩa
+----------------+             +------------------------------+
| Ô Err: str     |             | Ô Err: str (đã biết)         |
| Ô Ok:  ???     |  -------->  | Ô Ok:  int (đích điền giúp)  |
+----------------+             +------------------------------+
   Chưa suy ra được              Đủ dữ kiện, cho qua
```

Tự kiểm tra: Ai điền tên `int` cho ô `Ok` đang trống của `Err("e")`?

## Hay bị hiểu nhầm

1. **“Thấy `{error}` là chương trình chắc chắn sai.”** Sai. `{error}` nghĩa 2 là “chưa suy ra được”. Nhiều chương trình đúng vẫn chứa nhãn này ở bước trung gian.
2. **“Nhãn `{error}` là do người viết ghi vào.”** Sai. Bạn không tự viết `{error}` trong mã. Thầy chấm tự dán nhãn khi kiểm tra.
3. **“Cứ bỏ qua mọi `{error}` là an toàn.”** Sai. Bỏ qua cả nghĩa 1 sẽ bỏ lọt sai lặng, như chuyện `let w: int = x` ở Bài 05 sẽ cho thấy.

## Nhớ nhanh 3 ý

> 1. `{error}` nghĩa 1: đã báo lỗi thật, đừng báo nữa.
> 2. `{error}` nghĩa 2: chưa suy ra được, tạm để đó.
> 3. Dùng chung một nhãn làm thầy vừa tha oan, vừa phạt oan.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** Thầy chấm ghi “chỗ này là `int` mà chứa chữ `s`”. Đây là nghĩa 1 hay nghĩa 2 của `{error}`? Vì sao?

**Câu 2.** Hàm `fn(x): Ok(x)` khi mới tạo chưa biết `x` là `int` hay `str`. Đây là nghĩa mấy? Thầy nên làm gì tiếp theo?

**Câu 3.** Vì sao dùng chung một nhãn cho hai nghĩa lại vừa gây sai lặng vừa gây chối oan?

### Đáp án

**Đáp án 1.** Nghĩa 1. Thầy đã có căn cứ chắc chắn — kiểu ghi là `int`, giá trị là chữ — và đã báo lỗi thật một lần.

**Đáp án 2.** Nghĩa 2. Thầy chưa có căn cứ về `x`. Thầy nên tạm giữ nhãn và đợi chỗ dùng, như chỗ dùng ghi rõ `Result[int, str]`.

**Đáp án 3.** Vì một nhãn bị ép làm hai việc ngược nhau. Tha hết thì sai thật lọt qua, đó là sai lặng. Phạt hết thì chỗ chưa rõ bị chối oan. Tách hai nghĩa ra mới xử lý đúng từng việc.

## Phần này dùng ở đâu trong dự án ViScript thật

- `crates/vis-types/src/tyck/hop.rs` — hàm `kiem_kieu_cuoi` là “cổng kiểu-cuối” đọc nhãn `{error}`. Chú thích trong mã ghi rõ hai vế tha / không tha.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`, hàm `ret_undet_elements_rejected` — chứa ca `let h = fn(x): Ok(x)` rồi `h("s")` ở bài này. Kỳ vọng là bị chối bằng mã `VS0412`, không phải in lặng.
- `crates/vis-types/src/tyck/mod.rs` — hàm `erase_gen` tạo ra nhiều nhãn `{error}`. Bài 02 sẽ giải thích vì sao hàm đó tồn tại.

Nhãn `{error}` nghe thì đáng sợ. Nhưng hiểu hai nghĩa của nó là bạn đã cầm chìa khoá mở gần hết Đợt 2.

Bài tiếp theo gặp một nguồn gốc khác của nhãn này: hàm generic và việc xoá kiểu.
