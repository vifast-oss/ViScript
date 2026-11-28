<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-333c — repro-first nợ `#53`: `khai::tach` chưa dọn gốc (ST-85b) — **TÁI LẬP, HOLD chờ A0**

- **Nhánh** `plan/st333c`, worktree `/home/ps/viswt/st333c`, HEAD `c5d9fa84862c98e302b209e92cada0466fa6563b`
  (`[ST-00] VD-326…`; nền `main` `e1b05e03` theo lệnh — worktree đứng ở **cha** của mốc đó,
  các commit sau chỉ là `[ST-00]`/merge **docs** của ST-333a..d). **Không** đụng repo chính,
  **không** merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` / `agent/QUEUE.md` (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 self-test case âm “bị bắt”).
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin:$PATH`;
  `/usr/bin/cargo` là 1.93.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp-st333c` (đĩa, không tmpfs). Đĩa đầu **23 G** → cuối **16 G**
  (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`), `BUILD_EXIT=0`,
  log `/home/ps/vislogs/st333c-build.log` (sha256 `f26ee9bd8e2bba4fa8f66d0c001c48fa9fc366ee98b74293e5854210e8585be1`).
  Mọi lệnh repro chạy **một binary duy nhất** `target/debug/vis`, sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`.
  Sau `gate --fast` (vis-dev build lại cùng nguồn) sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro — đúng ca tối thiểu yêu cầu

Log đầy đủ stdout/stderr/exit + sha binary + sha từng nguồn:
`/home/ps/vislogs/st333c-repro-53.log` (sha256
`3616608f7445adceae4c042a59a98095bea644d2b1738dc23c2873ce2f381e43`).
Các ca nằm **ngoài repo** tại `/home/ps/vislogs/tmp-st333c/repro53/`.

| Ca (nguồn `.vish`) | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| `topmix2` — `print("y")` rồi ` print("x")` (ST-85b (c)) | `vis run` / `vis run --vm --no-cache` | **2 / 2** | stdout rỗng; `VS0201 2:2: câu lệnh cấp tệp không được thụt lề (`.vish` không có block cấp tệp)` — **byte-bằng** hai đường |
| `khai_roi_thut` — `let a = 1` rồi ` print(a)` (**đúng wording nợ: dòng thụt sau khai báo**) | `vis run` / `--vm` | **2 / 2** | stdout rỗng; `VS0201 2:2` (chặn ST-85b) + `VS0201 2:1: mong biểu thức, thật \` \` (INDENT)` — byte-bằng |
| `ca_tep_thut` — cả hai dòng thụt 1 dấu cách (ST-85b (a)) | `vis run` / `--vm` | **2 / 2** | stdout rỗng; `VS0201` ở `1:2` **và** `2:2` — byte-bằng |
| `trong_khong_bat` — `fn f():` + `    return 1` + `  print("x")` (ngoài ca đích) | `vis run` / `--vm` | **2 / 2** | không ra `VS0201` “thụt lề cấp tệp”; ra `VS0109 3:1 thụt lề không khớp…` + `VS0412 2:5 return: cần ()` — parser bắt DEDENT, **không** dùng để kết luận gốc |
| cả 4 ca | `vis fmt --indent-report` | **0** | `1 / 1 / 2 / 2 dòng lệch` (chuẩn `4 × độ sâu khối`); exit 0, stderr rỗng |

**Kết luận repro**: chặn `VS0201` của ST-85b **vẫn hoạt động** ở mọi dạng ca đích (exit 2, stdout rỗng,
không chạy dòng sai, interp ≡ VM byte-bằng) — nhưng điều đó **không** có nghĩa gốc đã dọn. Đọc mã
xác nhận nợ **tái lập**, không phải hết hạn:

- `crates/vis-types/src/lower/khai.rs:23-30` — `la_khai_bao_voi` vẫn có nhánh
  `if d.starts_with(' ') || d.starts_with('\t') { return true; // dòng thụt: thân item (hoặc tiếp nối) — thuộc vùng đang mở }`
  ⇒ **mọi** dòng thụt, kể cả dòng thụt sau khai báo, được coi là tiền tố khai báo.
- `crates/vis-types/src/lower/khai.rs:104-120` — `tach` gọi `la_khai_bao_voi` ở dòng 110; dòng thụt
  không trả về mốc tách mà bị nuốt, `moc` dừng ở EOF.
- `crates/vis-types/src/lower/co_so.rs:101` — `let (moc, co_khai) = khai::tach(self.text);` dùng mốc
  đó để chia tiền tố/stage; `VS0201` ở `co_so.rs:90-99` chỉ là **chẩn đoán chặn trước**, không sửa `tach`.
- `crates/vis-types/src/lower/than.rs:393` — `while … la_khai_bao_voi(…)` là đường thân `cmd` dùng chung
  cùng luật.

⇒ Trả lời câu hỏi của lệnh: **`khai::tach` VẪN coi dòng thụt là tiền tố khai báo**. Không rơi vào
nhánh “đã dọn gốc ⇒ không tái lập”, nên **không** commit dạng `#53 da don goc`, **không** đề xuất
A0 đóng hết hạn.

## 2. Blast radius — DỪNG HOLD

- Gốc nằm ở **hạ tầng chung của chế độ lệnh** (`vis-types/lower/khai.rs`), có **2 call site sản phẩm**
  (`co_so.rs:101`, `than.rs:393`) và chi phối toàn bộ việc chia tiền tố khai báo / stage của `.vish`.
- Diện kiểm chứng: **94 fixture `.vish`**, **39 tệp `test/cmd`**, 7 ca `cli_it/vish_indent.rs`,
  6 ca `fmt_indent.rs`, goldens `test/cmd/**` — cộng thêm đống nợ heuristic liên quan
  **#52** (`dong_thut_sai` văn bản, `:` trong chuỗi/comment, khối một dòng, nối dòng `\`).
- Muốn dọn tận gốc phải thay luật “bất kỳ dòng thụt = tiền tố” bằng luật **nhận diện khối mở/ngoặc
  chưa đóng** (CST hoặc tối thiểu dùng chung logic `dong_thut_sai` với `tach`), rồi chạy lại đỏ-trước,
  toàn bộ fixture `.vish`, gate 3 OS + differential. Dù kỳ vọng tệp **hợp lệ** không đổi hành vi,
  diện kiểm chứng là toàn bộ chế độ lệnh ⇒ **blast radius lớn**.
- Theo lệnh: `nếu blast radius lớn ⇒ DỪNG HOLD báo A0`. Builder **dừng ở đây**, không sửa mã,
  không mở lane `fmt`/parser tối thiểu (một vá ở `fmt`/chẩn đoán không sửa được `tach`, chỉ lặp lại
  ST-85b), không tạo test, không đụng sổ nợ.

**Đề xuất A0 quyết** (không tự áp):
1. Mở task riêng **dọn gốc `khai::tach`** với định nghĩa rõ “dòng thụt thuộc khối đang mở / ngoặc chưa
   đóng” và dùng một nguồn luật chung cho `tach` + `dong_thut_sai` + `than`; kèm ca đỏ-trước,
   94 fixture `.vish`, 7+6 ca hiện hữu, gate + diff (`lech=0`).
2. Hoặc nếu chấp nhận kiến trúc “**chỉ chặn bằng chẩn đoán VS0201, không dọn gốc**” ⇒ đóng `#53`
   dạng `không làm có lý do` bằng **VD mới**. Builder không tự đóng nợ (VD-279).

## 3. Cổng

- `./vis-dev gate --fast` — **PASS**, log `/home/ps/vislogs/st333c-gate.log` (sha256
  `2b6ecffcb1c6da0a56828d97dfc031e840575b70c4fdcc078e1eeb8c086baca7`); 3 dòng cuối:
  `test result: ok. 0 passed; …` / `--- L0 test: OK` / `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.
- `cargo clippy --workspace --all-targets -- -D warnings` — **PASS**, log
  `/home/ps/vislogs/st333c-clippy.log` (sha256 `0c640d3e6056e973186018eb9b5813373e71f3ed6be436183c1506ae0042300e`).
- **Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: không đụng compiler/runtime/VM, **0 dòng mã sản phẩm đổi**
  (điều kiện của lệnh không thỏa); `lech` = N/A.
- R8 **39/40**, **0 `.rs` cấp 1 mới**. `git status` sạch trước khi commit journal.

**Trạng thái**: **HOLD** — đã repro, đã giải thích gốc, chờ A0 chọn (1) task dọn gốc hoặc (2) đóng nợ có lý do.
