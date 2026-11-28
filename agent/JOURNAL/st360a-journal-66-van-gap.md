<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-360a — Xác minh lại bằng chứng `#66`: gap cache LSP **68,64× vẫn còn** — GIỮ NỢ `mở`, chờ A0

- **Nhánh** `plan/st360a`, worktree `/home/ps/viswt/st360a`, HEAD
  `e7858891c086b80657d4f6a92586ec7622df1dbc` (`[ST-00] VD-380: chot Song 48 (dong #154, #9 giu
  mo, so 8/187) + VD-381 mo Song 49`). Nền giao `main`
  `1bdecfc479d136d0ccc305c5fdac03ebe18d93ee` (`[ST-00] QUEUE: them 4 hang ST-360a..d (VD-381)`)
  là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit docs-only,
  `git log main..HEAD` rỗng, `git merge-base main HEAD` = HEAD). `git diff --name-only main...HEAD`
  rỗng trước khi commit ⇒ **0 dòng mã sản phẩm** trên nhánh. **Không** đụng repo chính, **không**
  merge/push/tag/rebase.
- **Lane** (R7 — log nằm **ngoài repo**): `/home/ps/vislogs/st360a-evidence-66.log` (sha256
  `8e04ada7b0024e0dfaf430ef68356f347a67e7e8e41bb30de604db04ff49e363`, kèm `.sha256`), gate
  `/home/ps/vislogs/st360a-gate-fast.log` (sha256
  `7c9506a08a82e47998397ca4630ee65cabc9e84026c5bfb3aec9c04eced960a3`, kèm `.sha256`). **Không**
  chạy repro nặng mới: chỉ đọc/đối chiếu 2 log có sẵn của ST-354a. **0 dòng mã sản phẩm**, **0
  test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** = 38 tệp `crates/*/tests/` cấp 1 +
  1 `vis-host-linux/tests/`; `crates/vis-cli/tests` **8/15**). **Không** sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); nợ `#66` giữ nguyên `mở`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` với `RUSTUP_TOOLCHAIN=1.100.0` (`/usr/bin/cargo` 1.93.1 ⇒ không dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vistmp/st360a-tmp`, `CARGO_TARGET_DIR=/home/ps/vistmp/st360a-target`
  (đều **đĩa**, ngoài repo). Đĩa đầu **14 G** → cuối **6,9 G** (> ngưỡng dừng 5 G ⇒ **không**
  HOLD; trong lúc gate có lát `st360c` chạy song nên đĩa tụt nhanh hơn thường lệ). `ST-309` vẫn
  `BLOCKED`.

## 1. Đối chiếu bằng chứng có sẵn (không đo lại)

Hai log được giữ nguyên, kiểm sha256 trước khi đọc:

| tệp | sha256 hiện tại | đối chiếu ST-354a journal |
|---|---|---|
| `/home/ps/vislogs/st354a-repro-66.log` | `137aa08f2e41fa76cc4c17fe9f4e9842ac620ba782bdcd729c8139e0d99d1ce8` | **khớp hệt** giá trị đã ghi (`137aa08f…`) |
| `/home/ps/vislogs/st354a-repro-66b.log` | `143d51c496c8927f690f7e4d05059ebdb8d3b2066f5023e200605631c287a824` | log control (driver B `7de10d04…` khớp) |

**Ca A — 6 completion cùng `(uri,text,byte)`** (log A dòng 10–25; `INPUT_LINES=1211`,
`INPUT_BYTES=14729`, `DOT_POS=(1210,12)`, `PLAIN_POS=(1209,9)`):

| nhóm | 6 lần liên tiếp | labels | median | min / max |
|---|---|---|---:|---|
| **DOT** (sau `p.`) | id 10..15 | `['hien','ten','x']` ổn định 6/6 | **63,502 ms** | 58,037 / 181,737 ms (lần đầu lạnh) |
| **PLAIN** (prefix `p`, đường cache `KetQua`) | id 20..25 | `['panic','print','pub']` ổn định 6/6 | **0,925 ms** | 0,899 / 0,990 ms |

`RATIO_DOT_OVER_PLAIN = 68,64×`; `SERVER_EXIT=0`, `STDERR=''`, `REPRO_OK=True`,
`REPRO_DRIVER_EXIT=0`. Đối chiếu đề bài (63,5 / 0,925 ms) ⇒ **khớp** (63,502 / 0,925). 5 lần DOT
sau lần lạnh vẫn 58–64 ms, **không giảm dần** ⇒ không có cache hit dù `text`/`byte` không đổi.

**Ca B — control scaling** (log B dòng 4–12), 6 DOT completion mỗi kích thước:

| filler | dòng | byte | median DOT | labels |
|---:|---:|---:|---:|---|
| 0 | 11 | 149 | **1,224 ms** | `['hien','ten','x']` |
| 50 | 161 | 1.879 | **12,105 ms** | `['hien','ten','x']` |
| 200 | 611 | 7.329 | **43,760 ms** | `['hien','ten','x']` |
| 400 | 1.211 | 14.729 | **83,121 ms** | `['hien','ten','x']` |

Tỷ lệ: 11→161 dòng (14,64×) ⇒ latency 9,89×; 161→611 (3,80×) ⇒ 3,62×; 611→1211 (1,98×) ⇒
1,90×. **Latency tăng gần tuyến tính theo kích thước tệp**, kết quả không đổi ở mọi kích thước ⇒
**gap hiệu năng thật, không phải gap correctness**.

## 2. Đối chiếu mã hiện hành — chưa có fix từ ST-354a

Kiểm trực tiếp trên HEAD `e7858891` (chỉ đọc, không sửa):

- `crates/vis-lsp/src/analysis/thanh_vien.rs:143` — `pub fn tu_van_ban_sua(text: &str, byte: usize)`
  vẫn là hàm **thuần**, chèn sentinel `__vis` (`:147`) rồi lex/parse/lower mỗi lần gọi; không nhận
  /cache tham số nào.
- `crates/vis-lsp/src/features/goi_y.rs:227,230,295` — `goi_y_thanh_vien(kq: &KetQua, byte, …)`
  vẫn gọi `tu_van_ban_sua(&kq.text, byte)` **vô điều kiện** và được `ds_goi_y` đi qua trước.
- `crates/vis-lsp/src/analysis/host.rs:42,122,134,140` — `kq_cache: HashMap<String, (String,
  Rc<KetQua>)>` chỉ cache `KetQua` theo `(uri, text)`; **không** có cache kết quả `ThanhVien` theo
  con trỏ `byte`.

⇒ Mô tả `#66` vẫn đúng trạng thái hiện tại. ST-317c (`VD-294`) thêm `AnalysisHost` nhưng chỉ cache
`KetQua`/module, không chạm đường sentinel completion. **Không** có commit nào sau ST-354a sửa 3
điểm trên; không tự đổi LSP (VD-279/VD-289).

## 3. Trạng thái nợ — vẫn `mở`

- `VD-370` (DECISIONS.md:4965, 4983): chốt Sóng 43, **`#66` GIỮ MỞ — A0**.
- `VD-372` / `VD-376` / `VD-378` / `VD-380` (các journal `quyet-dinh-a0-…`): đều liệt kê
  `#9`/`#23`/`#57`/`#66`/`#99` **GIỮ MỞ**. `VD-380` là quyết định A0 mới nhất (đóng `#154`,
  `#9` giữ mở) và mở Sóng 49 `VD-381` = `ST-360a..d`.
- `agent/SO-NO.md` dòng `#66` giữ nguyên `mở`. Hàng QUEUE `ST-360a` (`main:agent/QUEUE.md:2410`)
  xác nhận: *"Chỉ cập nhật bằng chứng đo completion sau `.` (63,5 ms vs 0,925 ms), KHÔNG tự đổi
  LSP; nếu vẫn gap ⇒ giữ nợ, journal + gate; A0 quyết riêng"*.

## 4. Kết luận: **gap vẫn còn — GIỮ MỞ**, đề xuất A0

Không phát hiện dấu hiệu "đã xử lý/hết hạn" ⇒ chọn nhánh **GIỮ MỞ** (không nhánh "đã xử lý"). Hai
phương án đã chốt từ ST-354a journal (mục 3/5), giữ nguyên để A0 quyết:

1. **Giữ `#66 = mở` dạng gap hiệu năng chờ quyết định.** Nếu A0 cấp task fix riêng: cache
   `ThanhVien` theo `(uri, text, byte)` trong `AnalysisHost` + đổi chữ ký
   `goi_y::tra_loi_completion`/`ds_goi_y`/`goi_y_thanh_vien` từ `&KetQua` sang có `&mut` cache +
   luân chuyển `&mut host` qua dispatch `run.rs` + test hit/miss và invalidate trên
   `didChange`/`didClose` + isolation giữa 2 host. Blast radius **chỉ `vis-lsp`** (không
   compiler/runtime/VM/SPEC) ⇒ Builder không tự làm.
2. **Nếu A0 chọn "chấp nhận chi phí là tối ưu"** (re-parse với sentinel là đúng thiết kế ST-91:
   `p.` là cú pháp dở ⇒ HIR rỗng) ⇒ có thể đóng `#66` dạng *đúng thiết kế*, nhưng **phải ghi caveat**
   đo được 68,64× / tăng tuyến tính theo tệp, và lợi ích thực tế của cache có thể nhỏ hơn con số
   68× (client LSP thường chỉ gửi 1 completion mỗi lần gõ phím, cùng vị trí lặp lại là hiếm).

Caveat kèm theo: **không** gộp vào `#81` (isolation/cross-session), `#65`, `#28`/`#67`; không mở
hay đóng nợ khác; Builder **không** đụng LSP/VM, không chạy repro nặng mới, không merge/push/tag.

## 5. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (`GATE_EXIT=0`, log
`/home/ps/vislogs/st360a-gate-fast.log` sha256
`7c9506a08a82e47998397ca4630ee65cabc9e84026c5bfb3aec9c04eced960a3`): fmt / clippy / R1..R10 /
DAG / self-test case âm / toolchain / release / build / doc-examples / readme-examples / báo cáo R*
đều OK; nextest **3965 run / 3965 passed / 4 skipped** (147,471 s) + doc-test 0 fail; dòng cuối
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --porcelain` rỗng trước và sau gate; `git diff --name-only
main...HEAD` rỗng trước commit. Chỉ commit `[ST-360a]` mang đúng tệp journal này. **Không** chạy
`vis-diff` vì không đổi mã. Đĩa cuối **6,9 G** (> ngưỡng dừng 5 G).

## 6. Đề xuất A0 (tóm tắt)

**GIỮ `#66` `mở`** — gap hiệu năng chờ quyết định: 63,502 ms vs 0,925 ms (68,64×) tại cùng
`(uri,text,byte)`, tăng gần tuyến tính theo kích thước tệp, dù kết quả completion đúng. Builder
không tự đổi LSP; A0 chọn (1) cấp task fix riêng trong `vis-lsp` (caching + đổi chữ ký + test
hit/miss/isolation) hoặc (2) đóng dạng đúng thiết kế kèm caveat 68×/tuyến tính. Không merge/push,
không diff, không tag, không mở hay đóng nợ khác.
