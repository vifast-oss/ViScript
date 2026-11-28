<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-354a — Repro-first `#66`: completion sau `.` parse/lower lại mỗi lần — **gap thật, GIỮ NỢ, chờ A0**

- **Nhánh** `plan/st354a`, worktree `/home/ps/viswt/st354a`, HEAD
  `c06b51d8008752c22fb1388556bcd20e7eac110b` (`[ST-00] VD-368: chot Song 42 … + VD-369 mo Song 43`).
  Brief ghi nền `main eb6fe82a`; thực tế khi chạy `main` đã tiến tới `52b05e2fadc89fbba72d7818038dbff9e55c691c`
  (`ahead 0 / behind 5`, `merge-base = HEAD`) — HEAD là tổ tiên của `main`, đúng mô hình các lát trước.
  `git diff --stat main...HEAD` rỗng ⇒ **0 dòng mã sản phẩm** trên nhánh.
  **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane** (R7 — driver/ca/log nằm **ngoài repo**): driver A
  `/home/ps/vislogs/st354a-repro-66.py` (sha256
  `6bf335a436c6c41365dcd7781981c4084d5e2dd73b23757056093698fb02f13d`), log A
  `/home/ps/vislogs/st354a-repro-66.log` (sha256
  `137aa08f2e41fa76cc4c17fe9f4e9842ac620ba782bdcd729c8139e0d99d1ce8`); driver B (control scaling)
  `/home/ps/vislogs/st354a-repro-66b.py` (sha256
  `7de10d04b95b518318399e086dfb6805b7527a6f5a8996fa4746b5c23b8deb0e`), log B
  `/home/ps/vislogs/st354a-repro-66b.log`; input sinh ra `/home/ps/vislogs/st354a-repro-66-input.vis`
  + 4 tệp `st354a-repro-66b-{0,50,200,400}.vis`. Build `/home/ps/vislogs/st354a-build.log`; gate
  `/home/ps/vislogs/st354a-gate-fast.log` (sha256
  `f85803b20fa89ca78be7fc3b1777c958723d8b9a67f09cf5c04cb418188364e7`, kèm `.sha256`).
  `TMPDIR` `/home/ps/vistmp/st354a-tmp`, `CARGO_TARGET_DIR` `/home/ps/vistmp/st354a-target`
  (đều **đĩa**, ngoài repo); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` (`#66` giữ nguyên `mở` cho A0 — VD-279/VD-289), **không** cập nhật
  `DECISIONS`/`QUEUE`/SPEC, **không** chạy `vis-diff` (không đổi mã).
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ `$HOME/.cargo/bin`
  (`RUSTUP_TOOLCHAIN=1.100.0`; `/usr/bin/cargo` 1.93.1 **không** dùng). Đĩa **16 G → 9,3 G** sau
  build + repro + gate (**> ngưỡng dừng 5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40** (38 + `landlock.rs`).
- **Binary**: `/home/ps/vistmp/st354a-target/debug/vis` sha256
  `9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` — **trùng hệt** baseline
  ST-347b/…/ST-353b ⇒ cùng nguồn, build tái lập được (`BUILD_EXIT=0`, 30,33 s).

## 1. Repro — driver LSP tương tác, không ssh

Driver bơm frame `Content-Length` trực tiếp vào `vis lsp --stdio` (subprocess local), đọc từng
response frame, đo latency bằng `time.perf_counter()`. Không dùng mạng/không ssh.

Ca A — file **1211 dòng / 14.729 byte** gồm 400 hàm filler + `type P {x, ten}` + `impl P::hien`
+ `fn main` với `let p: P = …` và dòng cuối `    print(p.)`. Con trỏ đặt **ngay sau dấu chấm**
(`(1210,12)`, trước `)`), tức đường `goi_y_thanh_vien` → `tu_van_ban_sua`. Đối chứng: 6 completion
cùng lúc ở prefix thường `(1209,9)` (không có `.`), đi qua `KetQua` đã cache của `AnalysisHost`.

| nhóm | 6 lần liên tiếp, cùng `(uri, text, byte)` | labels | median | min / max |
|---|---|---|---:|---|
| **DOT** (sau `p.`) | id 10..15 | `['hien','ten','x']` **ổn định 6/6** | **63,502 ms** | 58,037 / 181,737 ms (lần đầu lạnh) |
| **PLAIN** (prefix `p`) | id 20..25 | `['panic','print','pub']` ổn định 6/6 | **0,925 ms** | 0,899 / 0,990 ms |

- `RATIO_DOT_OVER_PLAIN = 68,64×`.
- `SERVER_EXIT=0`, `STDERR=''`, `REPRO_OK=True`.
- **Không có hiện tượng cache hit**: 5 lần DOT sau lần đầu vẫn ~58–64 ms (không giảm dần), dù
  `text` và `byte` **không đổi** giữa các request. Đây là bằng chứng trực tiếpcho mô tả “mỗi
  completion sau `.` parse/lower lại với sentinel `__vis` (~1 lần phân tích); chưa cache theo
  phiên/tệp” của `#66`.

Ca B (control scaling) — 4 kích thước file, 6 DOT completion mỗi kích thước:

| filler | dòng | byte | median DOT | labels |
|---:|---:|---:|---:|---|
| 0 | 11 | 149 | **1,224 ms** | `['hien','ten','x']` |
| 50 | 161 | 1.879 | **12,105 ms** | `['hien','ten','x']` |
| 200 | 611 | 7.329 | **43,760 ms** | `['hien','ten','x']` |
| 400 | 1.211 | 14.729 | **83,121 ms** | `['hien','ten','x']` |

Tỷ lệ: `11→161` dòng (14,64×) ⇒ latency 9,89×; `161→611` (3,80×) ⇒ 3,62×; `611→1211`
(1,98×) ⇒ 1,90×. **Latency tăng gần tuyến tính theo kích thước tệp** ⇒ chi phí đúng là một lần
lex+parse+lower toàn tệp, không phải tra cứu cache. Kết quả completion **đúng và không đổi** ở mọi
kích thước (`hien`/`ten`/`x`) ⇒ **không có gap correctness**.

> Ghi chú phương pháp: lần chạy đầu tiên của driver A đặt nhầm con trỏ ở `(1210,13)` (sau `)`),
> `nhan_sau_cham` trả `None` ⇒ rơi fallback, log đó **bị thay thế** bởi log cuối cùng ở trên; không
> dùng làm bằng chứng. Log được giữ là bản chạy lại với con trỏ đúng `(1210,12)`.

## 2. Đối chiếu mã nguồn (vì sao repro đúng mô tả `#66`)

| Vị trí | Hành vi |
|---|---|
| `crates/vis-lsp/src/analysis/thanh_vien.rs:140-158` (`tu_van_ban_sua`, ST-91/VD-110) | Chèn `__vis` vào `text` tại `byte`, rồi **mỗi lần gọi** `vis_syntax::lex` (`:149`), `vis_syntax::parse_voi` (`:150`), `lower_into` (`:153`), `gom`. Hàm **thuần**, không nhận/cache tham số nào — mọi lời gọi là một lần phân tích mới. |
| `crates/vis-lsp/src/features/goi_y.rs:227-240` (`goi_y_thanh_vien`) | Gọi `tu_van_ban_sua(&kq.text, byte)` **vô điều kiện** ngay khi `nhan_sau_cham` tìm thấy dấu chấm (`:230`), trước cả khi biết kiểu receiver; `ds_goi_y` (`:295`) đi đường này trước module/fallback. |
| `crates/vis-lsp/src/server/run.rs:175-190` | `textDocument/completion` → `host.phan_tich(&uri)` → `goi_y::tra_loi_completion(&kq, byte, &id)`. Cache của host chỉ áp cho `KetQua`. |
| `crates/vis-lsp/src/analysis/host.rs:42,120-136` (`AnalysisHost`) | `kq_cache: HashMap<uri,(text,Rc<KetQua>)>` cache phân tích **chính** theo `(uri, text)` — giải thích tại sao nhóm PLAIN chỉ ~0,9 ms. **Không** cache kết quả `tu_van_ban_sua` (theo `byte`). |
| `host.rs:2,174` / `module.rs:17-19,122` | Comment `ST-317c (#81/#66)` và `ST-100`: cache item **module phụ**, tệp chính luôn phân tích lại từ `text`. Không có cache theo con trỏ. |

**Kết luận trung gian**: `#66` (`SO-NO.md:153`, `R14 §5`) **mô tả đúng trạng thái hiện tại** — không
hết hạn, không bị change nào sau đó fix. ST-317c (`VD-294`) thêm `AnalysisHost` có cache phiên nhưng
**chỉ cho `KetQua`/module**, không chạm đường sentinel completion; chính comment `host.rs:2` có nhắc
`#66` như phần còn lại.

## 3. Kết luận: **gap thật — GIỮ NỢ cho A0**, KHÔNG sửa mã

`#66` là **nợ hiệu năng có chủ đích nhưng chưa giải quyết**, không phải lỗi correctness và cũng không
phải mục đã hết hạn:

1. **Repro tái lập được và đo được**: cùng `(uri,text,byte)` lặp 6 lần vẫn ~60 ms/lần (không có
   cache hit), ~68× chậm hơn đường dùng cache; latency tăng ~tuyến tính với số dòng (1,2 ms ở 11
   dòng → 83 ms ở 1211 dòng). Đây là gap đo được, không phải suy đoán từ source.
2. **Độ đúng không bị ảnh hưởng**: labels `['hien','ten','x']` ổn định ở mọi kích thước; gate
   3965/3965 xanh. Không tuyên bố “completion sai” hay hồi quy.
3. **So sánh tiền lệ**: `#57` (frontend chạy lại mỗi lần `--vm` dù cache codegen hit, ~1 ms) là nợ
   **hiệu năng thuần** và A0 vẫn **GIỮ MỞ** qua VD-332…VD-368. `#66` (68×, ~60 ms/tệp 12 KB) cùng
   lớp nợ, thậm chí nặng hơn ⇒ không tự đóng dạng “đúng thiết kế/hết hạn”.
4. **Vì sao Builder không tự sửa** (VD-279/VD-289): muốn cache phải (a) thêm field cache mới trong
   `AnalysisHost` khoá theo `(uri, text, byte)` (hoặc `(text, byte)`), (b) đổi chữ ký
   `goi_y::tra_loi_completion`/`ds_goi_y`/`goi_y_thanh_vien` từ `&KetQua` sang có `&mut` cache,
   (c) luân chuyển `&mut host` qua dispatch `run.rs`, (d) thêm test hit/miss + invalidate trên `didChange`/`didClose`
   + isolation giữa 2 host. Đây là **đổi kiến trúc nội bộ `vis-lsp`** thuộc quyền A0, nằm ngoài lane
   repro-first; **không** đụng LSP/VM. **Blast radius** chỉ trong `vis-lsp` (không compiler/runtime/
   VM/SPEC) ⇒ **không đủ tiêu chí DỪNG HOLD**, nhưng đủ tiêu chí “cần A0 quyết” ⇒ giữ nợ.

**Caveat gửi A0 (KHÔNG tự mở/đóng nợ khác)**:
- Việc **parse lại với sentinel** là **đúng thiết kế** (ST-91: `p.` là cú pháp dở ⇒ HIR rỗng, cần
  chèn tên giả để lấy thành viên). Cái cần cache là **kết quả** `ThanhVien`, không phải bỏ re-parse.
  Nếu A0 chọn “chấp nhận chi phí này là tối ưu” thì có thể đóng `#66` dạng đúng thiết kế — nhưng
  nên ghi rõ caveat measured 68×/tuyến tính để không xoá mất thông tin hiệu năng.
- Cache theo `(text, byte)` chỉ hưởng lợi khi client gửi **cùng một vị trí** nhiều lần không đổi
  buffer; LSP thường chỉ gửi 1 completion mỗi lần gõ phím ⇒ lợi ích thực tế có thể nhỏ hơn con số
  68× trong driver. Cần A0 cân nhắc trước khi cấp task fix.
- Không gộp vào `#81` (đang `mở`, phần isolation/cross-session đã được ST-317c xử lý nhưng sổ chưa
  cập nhật), `#65` (đóng ST-345b phần receiver), `#28`/`#67` (completion/hover field). Giữ nguyên
  dòng `#66 = mở` trong `agent/SO-NO.md` cho A0 cập nhật theo VD-279.

## 4. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`, log
`/home/ps/vislogs/st354a-gate-fast.log` sha256
`f85803b20fa89ca78be7fc3b1777c958723d8b9a67f09cf5c04cb418188364e7`): fmt / clippy / R1..R10 / DAG
/ self-test case âm / toolchain / release / build / doc-examples / readme-examples / báo cáo R* đều
OK; nextest **3965 run / 3965 passed / 4 skipped** (66,301 s) + doc-test 0 fail; dòng cuối
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --porcelain` rỗng trước và sau gate; `git diff --stat` rỗng;
`git diff --name-only main...HEAD` rỗng. Chỉ commit `[ST-354a]` mang đúng tệp journal này.
**Không** chạy `vis-diff` vì không đổi mã. Đĩa cuối **9,3 G** (> ngưỡng dừng 5 G).

## 5. Đề xuất A0

**Giữ `#66` `mở`** dạng **gap hiệu năng chờ quyết định** (không đóng dạng “đúng thiết kế/hết hạn”):
bằng chứng repro A/B ở mục 1 cho thấy completion sau `.` vẫn parse/lower lại toàn tệp mỗi lần, ~60 ms
ở 12 KB, 68× đường cache, tăng tuyến tính theo kích thước, dù kết quả đúng. Nếu muốn fix, cần A0 cấp
task riêng trong `vis-lsp` (cache `ThanhVien` theo `(uri,text,byte)` trong `AnalysisHost` + đổi chữ ký
completion + test hit/miss/isolation) — Builder **không** tự đổi LSP. Không merge/push, không diff,
không tag, không mở hay đóng nợ khác.
