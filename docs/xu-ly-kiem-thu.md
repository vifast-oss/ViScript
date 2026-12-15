<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kiểm thử thực hành

`vis test` chạy **fixture** (`test/sem/<tên>.vis` + `.out`/`.err`) và **`test fn`** trong cùng
tệp, in TAP 13 mặc định. Trang này chốt cách viết test, đọc kết quả, các cờ lọc/chia và bẫy
thường gặp. Cấu trúc `test/sem` xem thêm [`xu-ly-du-an.md`](xu-ly-du-an.md).

## 1. `test fn` và `assert`

`test fn tên():` là test độc lập trong tệp; `assert điều_kiện` (và `assert đk, "thông điệp"`)
in `VS0501` khi sai. Test **không** cần `fn main` — tệp có cả `main` và `test fn` là `VS0302`.

```python
test fn cong_dung():
    assert 1 + 1 == 2

test fn chuoi_dung():
    let s = "ViScript"
    assert s.len() == 8
    assert s.starts_with("Vi")
```

## 2. Fixture: `.out` và `.err`

- `<tên>.vis` là chương trình; `<tên>.out` là stdout **kỳ vọng, so byte** (thiếu newline cuối là
  lệch).
- `<tên>.err` chờ chương trình **đỏ đúng mã** (ví dụ `VS0501`); stdout không cần khớp.
- Chương trình trong `test/sem` chạy như bình thường (`fn main` hoặc câu lệnh cấp tệp).

```python
print("xin chào")
```

```text
# test/sem/chao.out
xin chào
```

## 3. Chạy và đọc kết quả

```bash
vis test                 # mặc định VM, TAP 13
vis test --interp        # chạy interpreter (đối chiếu)
vis test --list          # liệt kê test/fixture sẽ chạy
vis test --filter cong   # lọc theo chuỗi con
vis test --fail-fast     # dừng ở test đỏ đầu tiên
vis test --timeout 5000  # ms cho mỗi test (chặn test treo)
```

Kết quả TAP: `1..N`, `ok i - tên`, `not ok i - tên` + dòng `# tệp:dòng:cột: mã lỗi`. Exit 0 khi
tất cả xanh, 1 khi có test đỏ, 2 khi dùng sai/không tìm thấy `test/sem`.

## 4. Chia việc và tái lập

```bash
vis test --repeat 3                 # chạy lặp, bắt test không ổn định
vis test --shuffle --seed 20261212  # xáo thứ tự tái lập được
vis test --shard 1/4                # chia 4 phần, chạy phần 1
vis test --jobs 4                   # chạy song song
vis test --slowest 10               # in 10 test chậm nhất
vis test --json                     # một dòng JSON cho CI
```

`--seed` **chỉ** dùng cùng `--shuffle` (đứng một mình là exit 2). Không có cờ `--tap` — TAP là
mặc định.

## 5. Cổng CI tối thiểu

```bash
set -e
vis fmt --check .
vis check src/*.vis
vis test --shard 1/4 --jobs 2   # chạy 4 job song song ở CI
```

Muốn so hai engine (interp vs VM) trên cùng bộ test, chạy `vis test --interp` và `vis test` rồi
so exit/kết quả; đừng trộn cờ trong một lần.

## 6. Bẫy thường gặp

- **Tệp có cả `fn main` và `test fn`** ⇒ `VS0302`; tách test sang tệp riêng.
- **Thiếu `test/sem`** ⇒ exit **2** (“không tìm thấy”), không phải xanh; bộ chọn rỗng (filter
  không khớp) mới là `1..0` exit 0 — luôn nhìn số test.
- **Test phụ thuộc thứ tự/cwd** sẽ đỏ khi `--shuffle`/`--jobs`; test phải tự lập.
- **Fixture `.out` so byte**: thiếu `\n` cuối hoặc CRLF là lệch; `.err` chỉ khớp **mã**.
- **`assert` bị bỏ qua?** Không — `assert` là câu lệnh, sai in `VS0501`; `assert (x)` với `x`
  không `bool` bị chặn tĩnh.
- **`--repeat` không thay `--shuffle`**: test chỉ hỏng theo thứ tự cần cả hai.
- **`--jobs` > 1**: đừng in/ghi tệp dùng chung trong test; stdout của test bị so riêng.
- **Test treo** phải có `--timeout`; mặc định có thể chờ lâu.

## 7. Mẫu hoàn chỉnh

```text
duan/
├── test/sem/
│   ├── chao.vis        # print("xin chào")
│   ├── chao.out        # xin chào\n
│   ├── loi.vis         # assert 1 == 2
│   ├── loi.err         # VS0501
│   └── tinh.vis        # test fn cong_dung / test fn tru_dung
```

`vis test --filter tinh` chỉ chạy các test trong `tinh.vis`; `vis test --list` in cả fixture và
tên test để kiểm phạm vi trước khi chạy CI.

## 8. Khoá parity hai engine trên toàn bộ `test/sem`

`vis run` mặc định là VM; interp là đường tham chiếu. Khi sửa lowerer/codegen/runtime, chạy:

```sh
cargo build -p vis-cli            # tạo target/debug/vis
./bin/vis-parity-sem --jobs 8     # 514 ca test/sem: chạy cả --interp và VM (mặc định)
./bin/vis-parity-sem --with-conformance --jobs 8   # thêm test/conformance (tổng 1074 ca)
```

Script đọc mọi `<ca>.out`/`<ca>.err` dưới `test/sem` (bỏ `sqlite/` khi thiếu feature); thêm
`--with-conformance` để phủ cả `test/conformance` (chỉ ca có `.out`/`.err`, tổng 1074 ca). Chạy
`vis run --no-cache --no-strict-caps --tap` hai lần và so **byte stdout** (ca `.out`) hoặc
**exit + mã `VSxxxx` cuối** (ca `.err`). Lệch ⇒ in `not ok - <tệp>` và exit **1**; không có ca
nào khớp `--filter` ⇒ exit **2** (chống PASS rỗng). Đây là bước rà soát rộng, **không** nằm
trong `gate --fast` vì tốn ~500×2 tiến trình.
