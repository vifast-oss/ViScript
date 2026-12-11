# 06 — Tách `Unknown` khỏi `Error`, và ngân sách “đỏ bao nhiêu là dừng”

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao Đợt 2 (đợt sửa lớn thứ hai của dự án) tách `Unknown` (“chưa biết”) khỏi `{error}` (“đã lỗi”), và cách đo ngân sách trên 549 chương trình mẫu.

## Câu hỏi mở đầu

Cô giáo trả bài kiểm tra cho cả lớp. Lớp thật thì 49 bạn, nhưng ở dự án này phóng to thành 549 chương trình mẫu.
Trên bàn cô có hai loại phiếu:

- Phiếu **đỏ**: “bài này sai thật, ghi rõ sai chỗ nào”.
- Phiếu **trắng**: “bài này cô chưa chấm tới, để đó đã”.

Nếu cô dùng chung một loại phiếu cho cả hai việc, cả lớp sẽ không biết bài nào cần sửa, bài nào chỉ cần đợi.
Bài này kể chuyện tách hai loại phiếu đó, và cách đo xem việc sửa có làm hỏng cả lớp không.
Vậy làm sao biết một thay đổi nhỏ không kéo theo hàng loạt bài đúng bị gạch oan?

## 1. Hai nhãn, hai việc khác nhau

### Ẩn dụ đời thường

Bạn nhận lại bài thi. Có câu cô gạch đỏ: sai thật. Có câu cô để trống: chưa chấm tới.
Nếu cả hai đều bị đánh dấu giống nhau, bạn sẽ sửa lại câu chưa chấm, và bỏ qua câu sai thật.
Hai việc khác nhau phải có hai dấu khác nhau.

### Sơ đồ

```
   {error}  ──>  phiếu đỏ   ──>  “đã báo lỗi thật, đừng báo nữa”
   Unknown  ──>  phiếu trắng ──>  “chưa biết, để sau”
```

### Bảng đối chiếu

| Nhãn | Đọc là | Nghĩa | Ví dụ |
|---|---|---|---|
| `{error}` | “e-rờ” | Đã lỗi thật | `let w: int = "s"` |
| `Unknown` | “ân-nôn” | Chưa biết, chưa kết luận | `fn(x): Ok(x)` khi chưa gọi |

Trong thông báo lỗi hiện tại, `Unknown` được hiển thị là `{chua-suy}`.

### Mã ViScript

```vis
fn main():
    let h = fn(x): Ok(x)     # lúc tạo hàm: x là Unknown, chưa biết kiểu
    let v = h("s")           # gọi với chữ s: ruột dần rõ, vỏ Ok còn Unknown
    print(v)                 # in tự do: vẫn chạy, không ép biên nào
```

Lúc tạo hàm `h`, thầy chưa biết `x` là số hay chữ.
Nhãn cũ ghi `{error}`. Nhãn mới ghi `Unknown`: “chưa biết, để sau”.
Lúc gọi `h("s")`, thầy biết thêm ruột là chữ.
Lúc in tự do, không có biên nào cần chốt kiểu, nên chương trình vẫn chạy được.

**Tự kiểm tra:** `Unknown` có phải là “lỗi nhẹ hơn” `{error}` không?

## 2. `Unknown` xuất hiện ở những chỗ nào?

### Ẩn dụ đời thường

Một tờ khai có nhiều ô. Có ô bạn chưa biết điền gì, nên bạn ghi “chưa rõ” bằng bút chì.
Sau đó, khi có thêm giấy tờ, bạn quay lại điền. “Chưa rõ” là chỗ để điền sau, không phải chỗ bị gạch đỏ.

### Sơ đồ

```
   nguồn sinh Unknown
        ├─ first_known (giá trị đầu tiên biết được): hai nhánh hợp lại, lấy nhánh đã biết làm chuẩn
        ├─ fallback (đường dự phòng, đọc là “phôn-bắc”): hạ mã không trả lời được kiểu
        ├─ lambda: hàm ẩn danh thiếu chú thích
        └─ ô ảo constructor: ô chưa tích, chờ đích điền tên
```

### Bảng đối chiếu

| Nguồn | Đời thường | Trong code |
|---|---|---|
| `first_known` | Hai bạn làm bài, lấy bài đã làm rõ làm mẫu | Hai nhánh `if`/`match` hợp lại |
| `fallback` (đọc là “phôn-bắc”, đường dự phòng) | Chỗ giấy trắng chưa kịp điền | Hạ mã không trả lời được kiểu |
| Lambda | Người mới chưa khai lý lịch | Hàm ẩn danh thiếu chú thích |
| Ô ảo constructor | Ô trên đơn chờ người phát đơn điền | `Ok`/`Err` chờ đích điền tên |

### Mã ViScript

```vis
fn chon(b: bool) -> list[Result[int, str]]:
    if b:
        [Err("x")]     # ô Ok ảo -> Unknown
    else:
        [Ok(1)]        # ô Err ảo -> Unknown
```

`first_known` nghĩa là “giá trị đầu tiên biết được”.
Khi hai nhánh hợp lại, nhánh đã biết được dùng làm chuẩn, nhánh còn `Unknown` học theo.
Nhờ vậy `[Err("x")]` và `[Ok(1)]` vẫn hợp thành một kiểu chung, thay vì bị chối oan.

**Tự kiểm tra:** Ô ảo của `Err("x")` sinh ra `Unknown` hay `{error}`?

## 3. Hàng rào (fence)

### Ẩn dụ đời thường

Bạn sửa hệ thống điện trong nhà. Bạn ghi trước: “lần này chỉ mở cầu dao phòng khách”.
Nếu mở luôn cầu dao phòng bếp, phòng ngủ, phòng tắm, mà điện vẫn hỏng, bạn không biết hỏng ở đâu.
Mỗi lần chỉ mở một cầu dao, thử xong mới mở cầu dao tiếp theo.

### Sơ đồ

```
   S0: thêm kiểu Unknown, vẫn giữ wildcard (đọc là “oai-cắc”, nghĩa là cho qua hết) cho cả hai nhãn
        │
   S1: chuyển các nguồn chưa suy rẻ sang Unknown
        │
   S2a: cổng chặn riêng Unknown trần
        │
   S2b: gỡ wildcard riêng cho Unknown (chỉ sau khi đo)
```

### Bảng đối chiếu

| Hàng rào | Nghĩa |
|---|---|
| Không đụng 9 dòng gọi `erase_gen` | Giữ nguyên cách xoá `T` cũ trong lát này |
| Không đụng `thay_gen` ở `mod.rs` (VD-602 ghi `thay_gen:143`; `thay_gen` đọc là “thay-gien”, nghĩa là thay tham số kiểu bằng kiểu đã suy) | Giữ nguyên đường thay kiểu cũ |
| Chỉ thêm `Unknown`, chưa gỡ wildcard | Mỗi lát chỉ đổi đúng một việc |

**Fence** đọc là “phen-xơ”, nghĩa là hàng rào: ranh giới cấm vượt qua trong một lát sửa.
VD-602 đặt fence cứng cho lát `Unknown`.

### Mã ViScript

```vis
# Hàng rào không phải cú pháp ViScript, mà là quy ước trong quyết định VD-602:
# - không sửa 9 dòng gọi erase_gen
# - không sửa thay_gen:143 trong mod.rs
# - chỉ thêm Unknown và chuyển các nguồn chưa suy rẻ
```

Vì sao phải có hàng rào?
Nếu vừa tách nhãn vừa gỡ wildcard một phát, 549 chương trình mẫu sẽ đỏ hàng loạt mà không biết đỏ vì lý do nào.
Hàng rào giúp mỗi lát sửa chỉ đổi đúng một việc.

**Tự kiểm tra:** Vì sao không tách `Unknown` và gỡ wildcard trong cùng một lần sửa?

## 4. Corpus: 549 chương trình mẫu

### Ẩn dụ đời thường

Trước khi cho một giáo viên mới chấm bài thật, trường đưa cho cô một tập 549 bài mẫu đã có đáp án.
Cô chấm thử cả tập. Bài nào ra đúng đáp án thì gọi là “xanh”. Bài nào ra sai hoặc bị chối oan thì gọi là “đỏ”.
Chỉ khi kết quả ổn mới cho cô chấm lớp thật.

### Sơ đồ

```
   test/sem
   ├─ 499 tệp .vis     ┐
   └─ 50 tệp .vish     ┘──> 549 chương trình mẫu
   conformance (kiểm định hành vi hai máy) ──> 577 chương trình
```

### Bảng đối chiếu

| Tên | Số lượng | Là gì |
|---|---|---|
| `test/sem` | 549 | 499 tệp `.vis` + 50 tệp `.vish` |
| Conformance | 577 | Chương trình kiểm hai máy chạy giống nhau |
| Xanh | — | Chạy ra đúng kết quả kỳ vọng |
| Đỏ | — | Ra sai, hoặc bị chối bằng mã lỗi |

**Corpus** đọc là “co-pớt”, nghĩa là kho mẫu.
**Conformance** đọc là “côn-pho-mần”, nghĩa là kiểm định hành vi hai máy chạy giống nhau.
Mỗi chương trình có một đáp án kỳ vọng: chạy ra đúng chữ này, hoặc bị chối bằng mã lỗi kia.

```vis
# Mỗi chương trình mẫu trong test/sem thường có hai tệp:
#   ten.vis  — mã nguồn cần chấm
#   ten.out  — kết quả mong đợi
```

**Tự kiểm tra:** 549 gồm những loại tệp nào, mỗi loại bao nhiêu?

## 5. Đo thử phương án mạnh tay `same()`

`same()` đọc là “xêm”, nghĩa là hàm so hai kiểu xem có giống hệt nhau không.

### Ẩn dụ đời thường

Cô giáo mới rất nghiêm: hai bài chỉ được coi là giống nhau nếu giống tuyệt đối từng chữ.
Cô thử chấm cả lớp theo kiểu nghiêm đó. Kết quả: 75 bài đang đúng bị cô gạch sai.
Không có bài nào đang sai lại được cô chấm đúng.
Vậy kiểu nghiêm này không cứu được bài sai, chỉ làm oan bài đúng.

### Sơ đồ

```
   trước khi siết:   549 xanh
                       │
   siết same() chặt   │ 75 bài chuyển xanh -> đỏ
                       v
   sau khi siết:     474 xanh   +   75 đỏ

   chiều ngược lại:    0 bài đỏ -> xanh
```

### Bảng đối chiếu

| Phép đo | Trước | Sau | Chuyển xanh → đỏ | Chuyển đỏ → xanh |
|---|---|---|---|---|
| `test/sem` | 549 | 474 | 75 | 0 |
| Conformance | 577 | 486 | 91 | 0 |

### Mã ViScript

```vis
# same() là hàm so kiểu: "hai kiểu có giống hệt nhau không?"
# Bản chặt: không cho {error} đi qua như wildcard nữa.
# Đo bằng cách chấm lại toàn bộ corpus, không sửa từng bài.
```

Bản mạnh tay không còn cho `{error}` đi qua.
Kết quả đo ở VD-602, hai đường đo độc lập khớp tuyệt đối: sem **549 → 474**, conformance **577 → 486**.

**Tự kiểm tra:** Có bao nhiêu bài từ đỏ chuyển sang xanh khi siết `same()`?

## 6. Bảng 75 ca đỏ theo nguyên nhân

### Ẩn dụ đời thường

Cô giáo gom 75 bài bị gạch oan thành sáu chồng, mỗi chồng một lý do.
Chồng nào đông nhất là lý do phổ biến nhất. Sửa chồng đông trước thì cứu được nhiều bài hơn.

### Sơ đồ

```
   75 ca đỏ
   ├─ G1 ô ảo constructor      35  ███████████████████
   ├─ G2 generic bị xoá        16  ████████
   ├─ G3 rỗng                   7  ███
   ├─ G4 lambda                 7  ███
   ├─ G5 self-trait             7  ███
   └─ G6 cmd                    3  █
```

### Bảng đối chiếu

| Nhóm | Số ca | Ý nghĩa đời thường |
|---|---|---|
| G1 ô ảo constructor | 35 | `Ok`/`Err` chờ đích điền tên (Bài 03); constructor là cách tạo giá trị |
| G2 generic bị xoá | 16 | Chữ `T` của hàm generic (dùng chung nhiều kiểu) bị `erase_gen` (hàm xoá kiểu) xoá (Bài 02) |
| G3 rỗng | 7 | `[]` và `None` (đọc là “nần”, nghĩa là không có giá trị) chưa biết phần tử |
| G4 lambda | 7 | Hàm ẩn danh thiếu chú thích |
| G5 self-trait | 7 | Tự tham chiếu trong trait (khuôn hành vi; `self-trait` đọc là “xen-phờ trây”) |
| G6 cmd | 3 | Lệnh hệ thống bên ngoài (`cmd` đọc là “xi-em-đi”, viết tắt của command) |

Tổng: 35 + 16 + 7 + 7 + 7 + 3 = 75.

### Mã ViScript

```vis
# Ví dụ một ca G1: Ok/Err chờ đích điền tên
fn f() -> Result[int, str]:
    Err("e")          # ô Ok ảo -> nếu cổng không hiểu, ca này đỏ oan
```

Cách đọc bảng:

- 75 là tổng số bài đúng bị phạt oan nếu siết chặt một phát.
- Không có ca đỏ nào thành xanh, nghĩa là siết chặt không cứu được ca sai lặng nào trên kho mẫu.
- Wildcard hiện tại đang chống lưng cho các điểm chưa suy hợp lệ.

**Tự kiểm tra:** Nhóm nào đông nhất, bao nhiêu ca? Tổng cộng có đúng 75 ca không?

## 7. Ngân sách “đỏ bao nhiêu là dừng”

### Ẩn dụ đời thường

Trước khi sửa tủ điện, bạn ghi vào biên bản: “chỉ được tắt tối đa 0 phòng”.
Nếu sửa xong thấy 3 phòng tối bất ngờ, bạn dừng lại tìm nguyên nhân, chứ không tự nới thêm thành 5 phòng.
Ngân sách là con số bạn cam kết trước, không phải con số bạn tự sửa sau.

### Sơ đồ

```
   ngân sách G1 = 0
        │
        ├─ sửa xong: 0 ca G1 đỏ  ──> đạt, đi tiếp
        └─ sửa xong: 2 ca G1 đỏ  ──> dừng lát, chờ quyết định mới
```

### Bảng đối chiếu

| Nhóm | Ngân sách trong lát `Unknown` | Nghĩa |
|---|---|---|
| G1 ô ảo | 0 | Đỏ là lát hỏng |
| G2 generic | 0 | Giữ nguyên `{error}` sau hàng rào |
| G5 self-trait | 0 | Giữ nguyên `{error}` sau hàng rào |
| G3 rỗng | 0 | Không được phạt oan danh sách rỗng |

**Ngân sách** đọc là “bớt-gịt”, ở đây không phải tiền.
Ngân sách là số ca được phép chuyển từ xanh sang đỏ trong một lát sửa, đã khai trước trong quyết định VD.
Quy tắc dừng của Đợt 2 (VD-601):

1. Mỗi lát chỉ được đổi phân loại trong đúng nhóm nguyên nhân đã khai.
2. Đỏ ngoài ngân sách đã khai là **dừng lát đó**, chờ quyết định mới, không tự nới.
3. Mỗi lát chạm trình biên dịch phải qua `./vis-dev gate --fast` (cổng kiểm nhanh của dự án) và `vis-diff` 100000 ca (công cụ so sánh hai bản chạy trên 100000 ca), lệch (`lech`, nghĩa là chênh lệch) phải bằng 0.

### Mã ViScript

```vis
# Quy tắc dừng không phải cú pháp, mà là cam kết trong VD-601:
# - đỏ ngoài ngân sách -> dừng lát
# - gate --fast phải PASS (đạt)
# - vis-diff 100000 ca phải có lech = 0
```

Nhờ ngân sách và quy tắc dừng, 549 chương trình mẫu thành một lưới an toàn.
Sửa sai một chỗ là đỏ hiện ra đúng nhóm, không lan lặng sang nhóm khác.

**Tự kiểm tra:** Một lát làm 2 ca G1 chuyển xanh sang đỏ, trong khi ngân sách G1 là 0. Bạn làm gì tiếp theo?

## 8. Ghép lại cả câu chuyện 6 bài

### Ẩn dụ đời thường

Bạn ráp một mô hình từ sáu mảnh ghép. Mỗi mảnh có nhãn riêng, nên không mảnh nào lấn sang việc của mảnh khác.
Mảnh “ô ảo” lo ô trống. Mảnh “generic” lo chữ `T`. Mảnh “dấu vết” lo nguồn gốc biến. Mảnh “ngân sách” lo chuyện đỏ bao nhiêu thì dừng.
Sáu mảnh cùng lúc mà không đánh nhau, vì mỗi mảnh có nhãn riêng.

### Sơ đồ

```
   Bài 01: một nhãn, hai nghĩa
        │
   Bài 02: T bị xoá  ──┐
   Bài 03: ô ảo       ──┤
   Bài 04: await lồng ──┼──> cùng đổ về cổng kiểu-cuối
   Bài 05: nhãn biến  ──┘
        │
   Bài 06: tách Unknown + đo 549 bài
```

### Mã ViScript

```vis
fn main():
    let h = fn(x): Ok(x)                   # x là Unknown lúc tạo hàm
    let Ok(x) = h("s") else e:             # tháo mẫu: x mang dấu vết Unknown
        print(e)
        return
    let xs: list[Result[int, str]] = [Ok(1), h("s")]  # phần tử bẩn thật
    print(xs)                              # cửa chặn VS0412 đúng nhóm G4/G1
```

- `Unknown` nói: “ruột của `h` chưa rõ lúc tạo”.
- Dấu vết ở Bài 05 nói: “`x` sinh ra từ chỗ chưa rõ”.
- Ô ảo ở Bài 03 nói: “ô còn lại chờ đích điền tên”.
- Ngân sách ở bài này nói: “ca này đỏ là đúng ngân sách G4, không phải đỏ oan”.

Bốn ý cùng lúc mà không đánh nhau, vì mỗi ý có nhãn riêng.
Đó là toàn bộ tinh thần của Đợt 2 ST-515.

**Tự kiểm tra:** Bốn ý `Unknown`, dấu vết, ô ảo, ngân sách khác nhau ở chỗ nào?

## Hay bị hiểu nhầm

1. **“`Unknown` là lỗi nhẹ hơn `{error}`.”** Sai. `Unknown` không phải lỗi. Nó có nghĩa “chưa biết”, giống phiếu trắng chưa chấm.
2. **“Đỏ 75 ca là do sửa hỏng, phải giấu đi.”** Sai. Đỏ 75 ca là kết quả đo thử phương án siết chặt, được công bố để quyết định **không** siết một phát. Đo và công bố là điểm tốt, không phải điểm xấu.
3. **“Ngân sách 0 nghĩa là không ai được sửa gì.”** Sai. Ngân sách 0 cho nhóm G1 nghĩa là: sửa đúng thì 0 ca đỏ thêm. Ca đỏ xuất hiện là dấu hiệu sửa sai, phải dừng.

## Nhớ nhanh 3 ý

```
┌─ NHỚ NHANH 3 Ý ──────────────────────────────────────────
│ 1. {error} = đã lỗi thật; Unknown = chưa biết, để sau.
│ 2. Corpus 549 (499 .vis + 50 .vish) + 577 conformance là lưới an toàn.
│ 3. Siết same() một phát làm 75 ca đỏ oan; ngân sách 0 nghĩa là
│    đỏ ngoài nhóm đã khai thì dừng lát.
└──────────────────────────────────────────────────────────
```

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** `Unknown` khác `{error}` nghĩa 1 ở điểm nào?

**Câu 2.** Đo siết `same()` chặt cho ra 549 → 474. Số 75 là gì, và có ca đỏ nào thành xanh không?

**Câu 3.** Một lát sửa làm 2 ca G1 chuyển xanh → đỏ, trong khi ngân sách G1 là 0. Theo quy tắc Đợt 2, bạn làm gì tiếp theo?

### Đáp án

**Đáp án 1.** `Unknown` nghĩa là “chưa suy ra được, chưa kết luận”. `{error}` nghĩa 1 nghĩa là “đã báo lỗi thật một lần rồi”.

**Đáp án 2.** 75 là số ca từ xanh sang đỏ khi siết chặt một phát, chia thành G1 35, G2 16, G3 7, G4 7, G5 7, G6 3. Không có ca đỏ → xanh nào (0 ca).

**Đáp án 3.** Dừng lát đó ngay. Đỏ ngoài ngân sách đã khai không được tự nới thêm, phải chờ quyết định mới rồi mới sửa tiếp.

## Phần này dùng ở đâu trong dự án ViScript thật

- `agent/DECISIONS.md:8902` — mục **VD-602**: thứ tự lát, ngân sách từng nhóm G1–G6, và hàng rào S0 / S1 / S2a / S2b của lát `Unknown`.
- `agent/QUEUE.md:2863` — các dòng **ST-515a** đến **ST-515i**: sổ ghi nhận các lát đã đóng (#243, #242, #244, #246, #224) kèm cổng `gate --fast` và `vis-diff` 100000 `lech=0`.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs:346` — `ret_undet_elements_rejected`, mẫu cho “đỏ đúng ngân sách”, không phải đỏ oan.
- `crates/vis-types/src/tyck/hop.rs:610` — hàm so kiểu `same()` và cổng `kiem_kieu_cuoi`, nơi hai nhãn `Unknown` / `{error}` được đọc riêng.

Vậy là hết lộ trình. Bạn đã đi từ “thầy chấm là ai” (Bài 01) tới “chấm cả lớp 549 bài có an toàn không” (Bài 06).
Lát E (giữ chữ `T`) là lát cuối của Đợt 2; trong repo hiện tại lát này đã đóng ở các lát ST-515f/h/i (đóng #224), nhưng bạn vẫn có đủ vốn để đọc tiếp mọi quyết định VD sau này.
