# 06 — Tách `Unknown` khỏi `Error`, và ngân sách “đỏ bao nhiêu là dừng”

**Mục tiêu của bài này (1 dòng):** Hiểu vì sao Đợt 2 tách `Unknown` (“chưa biết”) khỏi `{error}` (“đã lỗi”), và cách đo ngân sách trên 549 chương trình mẫu.

## Mở đầu bằng ví dụ đời thường

Cô giáo trả bài kiểm tra cho cả lớp 49 bạn (phóng to thành 549 chương trình mẫu ở dự án thật).

Trên bàn cô có hai loại phiếu:

- Phiếu **đỏ**: “bài này sai thật, ghi rõ sai chỗ nào”.
- Phiếu **trắng**: “bài này cô chưa chấm tới, để đó đã”.

Nếu cô dùng chung một loại phiếu cho cả hai việc, cả lớp sẽ không biết bài nào cần sửa, bài nào chỉ cần đợi.

Thầy chấm kiểu của ViScript cũng vậy. Đợt 2 ST-515 tách phiếu trắng ra thành một tên riêng: **`Unknown`** — đọc là “ân-nôn”, nghĩa là “chưa biết”.

## Hai nhãn, hai việc khác nhau

Nhớ lại Bài 01:

- **Nghĩa 1 của `{error}`**: đã báo lỗi thật. Phiếu đỏ đã dán, đừng dán thêm lần nữa.
- **Nghĩa 2 của `{error}`**: chưa suy ra được. Phiếu trắng “chưa chấm”, không phải sai.

Trước Đợt 2, cả hai nghĩa dùng chung chữ `{error}`. Hệ quả là cửa cuối không phân biệt được:

- Tha hết phiếu trắng thì sai lặng lọt qua (Bài 05).
- Phạt hết phiếu trắng thì chương trình đúng bị chối oan (Bài 04).

Giải pháp Đợt 2:

- Giữ `{error}` cho nghĩa 1: “đã lỗi”.
- Tạo `Unknown` cho nghĩa 2: “chưa biết”.

Nói đời thường: phiếu đỏ ghi “sai”, phiếu trắng ghi “chưa biết”. Hai phiếu khác màu, nhìn là biết việc của mình.

## `Unknown` xuất hiện ở những chỗ nào?

`Unknown` là nhãn mới cho các chỗ thầy chưa đủ dữ kiện ở bước trung gian:

```vis
fn main():
    let h = fn(x): Ok(x)        # chưa chú thích: kiểu của x là Unknown lúc tạo hàm
    let v = h("s")              # gọi với chữ s: ruột dần rõ, nhưng vỏ Ok còn Unknown
    print(v)                    # in tự do thì vẫn chạy, không ép biên nào
```

Chú thích:

- Lúc tạo hàm `h`, thầy chưa biết `x` là số hay chữ. Nhãn cũ ghi `{error}`. Nhãn mới ghi `Unknown`: “chưa biết, để sau”.
- Lúc gọi `h("s")`, thầy biết thêm ruột là chữ.
- Lúc in tự do, không có biên nào cần chốt kiểu, nên chương trình vẫn chạy được.

Các nguồn sinh `Unknown` rẻ được kể trong VD-602:

- Giá trị đầu tiên biết được (`first_known`): hai nhánh `if`/`match` hợp lại, lấy nhánh đã biết làm chuẩn.
- Chỗ hạ mã không trả lời được kiểu (fallback): tạm ghi `Unknown` thay vì `{error}`.
- Hàm ẩn danh thiếu chú thích (lambda): tham số chưa ghi kiểu thì là `Unknown`.
- Ô ảo của constructor ở Bài 03: ô chưa tích chờ đích điền tên thì là `Unknown`.

Ngược lại, `{error}` vẫn giữ cho lỗi thật.

## Vì sao phải có hàng rào (fence)?

**Fence** (hàng rào) là ranh giới cấm vượt qua trong một lát sửa. VD-602 đặt fence cứng cho lát `Unknown`:

- **Không đụng** 9 dòng gọi `erase_gen` (xoá kiểu ở Bài 02) — cách đếm theo VD-602.
- **Không đụng** hàm `thay_gen` ở đoạn “chưa suy” trong `mod.rs` (VD-602 ghi tắt là `thay_gen:143`).
- Chỉ thêm `Unknown` và chuyển các nguồn rẻ ở trên, giữ nguyên wildcard (cho qua hết) ở cửa.

Lý do: nếu vừa tách nhãn vừa gỡ wildcard một phát, 549 chương trình mẫu sẽ đỏ hàng loạt mà không biết đỏ vì lý do nào. Hàng rào giúp mỗi lát sửa chỉ đổi đúng một việc.

Ba bước đi được chốt trong VD-602:

1. **S0**: thêm kiểu `Unknown` mới, giữ nguyên wildcard cho cả hai nhãn.
2. **S1**: chuyển các nguồn chưa suy rẻ sang `Unknown`.
3. **S2a / S2b**: cửa chặn riêng cho `Unknown` trần, chỉ sau khi đo ngân sách cho phép.

Bước nào cũng phải qua cổng máy trước khi đi bước sau. Không có bước “nhảy cóc”.

## Đo trên 549 chương trình mẫu như kiểm tra cả lớp

**Corpus** (*kho mẫu*) ở đây là 549 chương trình `test/sem` (499 tệp `.vis` + 50 tệp `.vish`) cùng 577 chương trình conformance (*kiểm định hành vi hai máy chạy*). Mỗi chương trình có một đáp án kỳ vọng: chạy ra đúng chữ này, hoặc bị chối bằng mã lỗi kia.

Trước khi sửa, người ta đo thử một phương án mạnh tay: siết chặt hàm so kiểu `same()` (nghĩa là “hai kiểu có giống hệt nhau không”, không còn cho qua mọi `{error}` nữa).

Kết quả đo được ở VD-602, hai đường đo độc lập khớp tuyệt đối:

- `test/sem`: **549 → 474** (75 chương trình từ xanh sang đỏ, 0 chương trình từ đỏ sang xanh).
- Conformance: **577 → 486** (91 chương trình từ xanh sang đỏ).
- Phân nhóm 75 ca đỏ theo nguyên nhân:

| Nhóm | Số ca | Ý nghĩa đời thường |
|---|---|---|
| G1 ô ảo constructor | 35 | `Ok`/`Err` chờ đích điền tên (Bài 03) |
| G2 generic bị xoá | 16 | chữ `T` bị `erase_gen` xoá (Bài 02) |
| G3 rỗng | 7 | `[]` và `None` chưa biết phần tử |
| G4 lambda | 7 | hàm ẩn danh thiếu chú thích |
| G5 self-trait | 7 | tự tham chiếu trong trait |
| G6 cmd | 3 | lệnh hệ thống bên ngoài |

Cách đọc bảng:

- 75 là tổng số bài làm đúng bị phạt oan nếu siết chặt một phát.
- Không có ca đỏ nào thành xanh, nghĩa là siết chặt không cứu được ca sai lặng nào trên kho mẫu.
- Wildcard hiện tại đang chống lưng cho các điểm chưa suy hợp lệ.

Kết luận rút ra: không được gỡ wildcard một phát. Phải tách `Unknown`, giữ hàng rào, rồi mới siết từng nhóm có ngân sách riêng.

## Ngân sách “đỏ bao nhiêu là dừng” là gì?

**Ngân sách** (*budget*) ở đây không phải tiền. Ngân sách là số ca được phép chuyển từ xanh sang đỏ trong một lát sửa, đã khai trước trong quyết định VD.

Ví dụ ngân sách của lát `Unknown` theo VD-602:

- Nhóm G1 (ô ảo): mục tiêu **0** ca đỏ. Đỏ là lát hỏng.
- Nhóm G2 / G5: **0** ở lát này, giữ nguyên `{error}` sau hàng rào.
- Nhóm G3 (rỗng): mục tiêu **0**.

Nói đời thường: trước khi sửa tủ điện, bạn ghi trước “chỉ được tắt tối đa 0 phòng”. Nếu sửa xong thấy 3 phòng tối bất ngờ, bạn dừng lại tìm nguyên nhân, chứ không tự nới thêm thành 5 phòng.

Quy tắc dừng của Đợt 2 (VD-601):

1. Mỗi lát chỉ được đổi phân loại trong đúng nhóm nguyên nhân đã khai.
2. Đỏ ngoài ngân sách đã khai là **dừng lát đó**, chờ quyết định mới, không tự nới.
3. Mỗi lát chạm trình biên dịch phải qua `./vis-dev gate --fast` và `vis-diff` 100000 ca, lệch (`lech`) phải bằng 0.

Nhờ ngân sách và quy tắc dừng, 549 chương trình mẫu thành một lưới an toàn: sửa sai một chỗ là đỏ hiện ra đúng nhóm, không lan lặng sang nhóm khác.

## Ghép lại cả câu chuyện 6 bài

Hãy đi lại đoạn mã hay gặp nhất trong Đợt 2 bằng nhãn mới:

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

Bốn ý cùng lúc mà không đánh nhau, vì mỗi ý có nhãn riêng. Đó là toàn bộ tinh thần của Đợt 2 ST-515.

## Hay bị hiểu nhầm

1. **“`Unknown` là lỗi nhẹ hơn `{error}`.”** Sai. `Unknown` không phải lỗi. Nó có nghĩa “chưa biết”, giống phiếu trắng chưa chấm.
2. **“Đỏ 75 ca là do sửa hỏng, phải giấu đi.”** Sai. Đỏ 75 ca là kết quả đo thử phương án siết chặt, được công bố để quyết định **không** siết một phát. Đo và công bố là điểm tốt, không phải điểm xấu.
3. **“Ngân sách 0 nghĩa là không ai được sửa gì.”** Sai. Ngân sách 0 cho nhóm G1 nghĩa là: sửa đúng thì 0 ca đỏ thêm. Ca đỏ xuất hiện là dấu hiệu sửa sai, phải dừng.

## Bài tập nhỏ — tự trả lời trước khi xem đáp án

**Câu 1.** `Unknown` khác `{error}` nghĩa 1 ở điểm nào?

**Câu 2.** Đo siết `same()` chặt cho ra 549 → 474. Số 75 là gì, và có ca đỏ nào thành xanh không?

**Câu 3.** Một lát sửa làm 2 ca G1 chuyển xanh → đỏ, trong khi ngân sách G1 là 0. Theo quy tắc Đợt 2, bạn làm gì tiếp theo?

### Đáp án

**Đáp án 1.** `Unknown` nghĩa là “chưa suy ra được, chưa kết luận”. `{error}` nghĩa 1 nghĩa là “đã báo lỗi thật một lần rồi”.

**Đáp án 2.** 75 là số ca từ xanh sang đỏ khi siết chặt một phát, chia thành G1 35, G2 16, G3 7, G4 7, G5 7, G6 3. Không có ca đỏ → xanh nào (0 ca).

**Đáp án 3.** Dừng lát đó ngay. Đỏ ngoài ngân sách đã khai không được tự nới thêm, phải chờ quyết định mới rồi mới sửa tiếp.

## Phần này dùng ở đâu trong dự án ViScript thật

- `agent/DECISIONS.md`, mục **VD-601** và **VD-602** — thứ tự lát, ngân sách từng nhóm G1–G6, và hàng rào S0 / S1 / S2a / S2b của lát `Unknown`.
- `agent/QUEUE.md`, các dòng **ST-515a** đến **ST-515e** — sổ ghi nhận các lát đã đóng (#243, #242, #244, #246) kèm cổng `gate --fast` và `vis-diff` 100000 `lech=0`.
- `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs` — các ca khoá như `ret_undet_elements_rejected` là mẫu cho “đỏ đúng ngân sách”, không phải đỏ oan.
- `crates/vis-types/src/tyck/hop.rs` — hàm so kiểu `same()` và cổng `kiem_kieu_cuoi` là nơi hai nhãn `Unknown` / `{error}` sẽ được đọc riêng.

Vậy là hết lộ trình. Bạn đã đi từ “thầy chấm là ai” (Bài 01) tới “chấm cả lớp 549 bài có an toàn không” (Bài 06). Đợt 2 ST-515 còn lát E (giữ chữ `T`) ở phía trước, nhưng bạn đã có đủ vốn để đọc tiếp mọi quyết định VD sau này.
