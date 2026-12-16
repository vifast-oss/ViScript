<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Gỡ lỗi chương trình ViScript — playbook

Trang này là **quy trình**, không phải từ điển lỗi (từ điển ở
[`xu-ly-loi-thuong-gap.md`](xu-ly-loi-thuong-gap.md)): đi từ triệu chứng → thu nhỏ → lấy chẩn đoán
có cấu trúc → sửa → xác nhận, kèm các cờ hữu ích của `vis`. Mọi lệnh dưới chạy trên Linux; output
là bản thật của `0.4.0`.

## 1. Phân loại trong 30 giây

| Triệu chứng | Nhóm | Bắt đầu bằng |
|---|---|---|
| `vis check` đỏ, có `VSxxxx` + dòng/cột | cú pháp/kiểu/tên | `vis check --json` → `vis explain` |
| `check` xanh nhưng chạy in trap `VS05xx`/`VS06xx` | runtime/quyền | đọc trap + `--audit-caps` |
| chạy được nhưng kết quả sai | logic | thu nhỏ input, in trung gian, so `--interp` với VM (mặc định) |
| chậm | hiệu năng | `--time`, `vis test --slowest`, `--dump-bytecode` |

`check` xanh **không** bảo đảm không trap: nhiều lỗi runtime (chia 0, chỉ số, quyền) chỉ lộ khi
chạy. Đừng bỏ qua bước chạy.

## 2. Thu nhỏ trước khi sửa

Chép chương trình lỗi vào một tệp tối thiểu, bỏ dần phần không liên quan tới **một** chẩn đoán.
Một tệp 10 dòng dễ thử `--interp` với VM (mặc định) và dễ đưa vào `test/sem` hơn một dự án 500 dòng.

## 3. Chẩn đoán có cấu trúc: `check --json`

```bash
vis check --json loi.vis
# {"schema_version":2,"ok":false,"files":[{"file":"loi.vis","diagnostics":[{"code":"VS0412","line":2,"col":29,
#   "severity":"error","message":"phần tử `list`: cần `int`, được `str`"}]}]}
```

`--json` cho **mã + dòng + cột + message** để script/CI bắt lỗi mà không phải parse text. Với một
mã cụ thể, tra nghĩa ngắn:

```bash
vis explain VS0412            # VS0412 — lỗi: kiểu không khớp
vis explain VS0412 --lang en  # VS0412 — error: type mismatch
```

Nếu chẩn đoán có gợi ý sửa, `--json` kèm `suggestion` (title/replacement/line/col). Áp thử:

```bash
vis check --fix --dry-run loi.vis   # liệt kê sẽ sửa, KHÔNG ghi
vis check --fix loi.vis             # sửa rồi kiểm lại, in TAP còn lại
```

`--fix` chỉ sửa được các gợi ý **máy móc** (đổi `contains`→`has`, chèn `use std/<m>`) và từ chối
tệp CRLF/không NFC; lỗi kiểu như `list[int]` chứa `"a"` vẫn phải sửa tay.

## 4. So hai engine và đo thời gian

```bash
vis run --interp --time --no-cache x.vis
# 499999500000
# time: 207 ms
vis run --time --no-cache x.vis    # VM là mặc định (--vm đã gỡ)
# 499999500000
# time: 204 ms
```

- **Hai engine phải cùng output**; khác nhau là bug (hoặc tính không tất định: `rand` không seed,
  thứ tự map? — map giữ thứ tự chèn).
- `--time` đo **cả chương trình**, không phải từng hàm; số phụ thuộc máy và build (`debug` chậm
  hơn `release`). Dùng để so **tương đối** giữa hai lần chạy, không so với benchmark người khác.
- `--no-cache` loại biến “cache cũ” khỏi phương trình khi nghi ngờ.

## 5. Xem thứ tự nạp module: `--dump-deps`

```bash
vis run --dump-deps --no-strict-caps main.vis
# lib.vis
# main.vis -> lib.vis
# 42
```

Dùng khi `use` lồng nhau, sai tên module, hoặc nghi nạp nhầm tệp. `--no-cache` để chắc chắn đọc
bản mới.

## 6. Quyền và sandbox

Trap `VS0604` là **thiếu quyền**, không phải lỗi logic:

```bash
vis run --audit-caps main.vis
# [audit-caps] thiếu cap[Dir] cho `/etc/hostname`
# 3
```

- `--audit-caps` **ghi nhận mà không chặn** (hàm ý `--no-strict-caps`): thấy vi phạm trong stderr
  nhưng chương trình vẫn chạy. Chỉ dùng để rà soát; **đừng** dùng trong CI/production.
- Chạy thử nhanh bằng `--no-strict-caps`, nhưng cũng đừng dùng nó trong CI/production.
- Khi cần giữ strict-caps, khai đúng `cap[Dir]`/`cap[File]`/`cap[Net]`/`cap[Proc]`; xem
  [`xu-ly-bao-mat.md`](xu-ly-bao-mat.md) §1.
- `--sandbox-check` kiểm môi trường hạn chế trước khi chạy; lỗi ở đây thường là môi trường,
  không phải mã.

## 7. Vòng lặp sửa nhanh: `watch` và `repl`

```bash
vis watch --once check main.vis      # kiểm một lần rồi thoát (CI/debug)
vis watch --poll 300 run main.vis    # lưu tệp là chạy lại
```

`vis watch` chạy lại lệnh khi tệp đổi; hợp để thử nhanh. Cần thử biểu thức rời:

```bash
printf 'print(1 + 1)\n' | vis repl
# 2
```

REPL không thay được `vis test`; chỉ để thăm dò cú pháp/kiểu.

## 8. Môi trường: `vis doctor --json`

```bash
vis doctor --json
# {"version":"0.4.0","os":"linux","arch":"x86_64","sqlite":true,
#  "features":["sqlite","tls","pkg-sig","http2"]}
```

Khi lỗi chỉ xảy ra trên máy khác, so `version`/`features` trước: thiếu `sqlite`/`tls` giải thích
nhiều lỗi “chạy máy tôi được”. Trên Windows/macOS, nhớ khác biệt đường dẫn (`path` xử lý) và
symlink.

## 9. Checklist trước khi hỏi/người khác

1. Tái lập bằng **một tệp tối thiểu**, dán nguyên văn.
2. Dán output `vis check --json` (hoặc ít nhất mã + dòng/cột).
3. Nói rõ `--interp` hay VM (mặc định), `--strict-caps` hay `--no-strict-caps`.
4. Dán `vis doctor --json` nếu lỗi phụ thuộc môi trường.
5. Nêu kỳ vọng vs thực tế, và đã thử gì.
6. Với lỗi hiệu năng: kèm `--time` hai lần chạy và kích thước input.

## 10. Bẫy hay gặp khi gỡ lỗi

- **Sửa tệp nhưng quên `--no-cache`**: cache theo nội dung thường tự đúng, nhưng khi nghi ngờ hãy
  tắt hẳn.
- **Chỉ đọc stdout**: trap và log đi **stderr**; script CI phải bắt cả hai.
- **`main -> int` không phải mã thoát**: dùng `proc.exit(n)`; `return 2` chỉ là giá trị.
- **`check` xanh vẫn trap**: xem §1; chạy thật trước khi kết luận.
- **Sửa bằng `--fix` rồi không kiểm lại**: `--fix` in TAP còn lại; đừng bỏ qua.
- **So sánh output giữa hai engine khi có `rand`/thời gian**: cố định seed/thời điểm trước khi so.
- **Mã lỗi đổi ngôn ngữ**: `vis explain` hỗ trợ `--lang`; chẩn đoán biên dịch hiện chỉ tiếng Việt —
  xem [`chan-doan-da-ngu.md`](chan-doan-da-ngu.md).
