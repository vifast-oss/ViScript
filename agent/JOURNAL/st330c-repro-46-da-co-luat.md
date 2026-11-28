<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-330c — repro-first nợ `#46`: `assert` làm định danh — **KHÔNG tái lập** (đã có luật từ khoá mềm / xử lý đúng)

- **Nhánh** `plan/st330c`, worktree `/home/ps/viswt/st330c`, HEAD `2738ac7b758b254dce24bc3aae9b6f84d8cf219d`
  (`[ST-00] VD-320: chot Song 18 + VD-321 mo Song 19`). Nền theo lệnh `main` `5b3ab94f`
  (`[ST-00] QUEUE: them 4 hang ST-330a..d`); `main` địa phương đã tiến tới `d0d44cf4`,
  `merge-base(HEAD, main) = HEAD` ⇒ worktree là ancestor, **không** đụng repo chính.
  **Không** merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
- **Môi trường**: rustc/cargo **1.100.0** (`~/.cargo/bin/cargo` + `RUSTUP_TOOLCHAIN=1.100.0`;
  cargo trên PATH là 1.93.1 nên không dùng), `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/tmp-st330c`
  (đĩa, không tmpfs). Đĩa đầu **24 G**, cuối **16 G** (> ngưỡng dừng 5 G — không có HOLD).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`, `BUILD_EXIT=0`),
  `/home/ps/viswt/st330c/target/debug/vis`.
  - lúc repro: sha256 `067898e9db51533e50a296ac8273f7c9c953aa4e502ff631d8802e297158ba8d`;
  - sau `gate --fast` (vis-dev tự đặt `CARGO_PROFILE_DEV_DEBUG=0`, build lại cùng nguồn): sha256
    `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85` — **không đổi mã**.
- **Ca tối thiểu** nằm **ngoài repo** tại `/home/ps/vislogs/st330c-repro/` (sha256 nguồn):
  - `case-a.vis` `5e474e92ccdaad15f12f90c6c24d4746adb52f52453f48ab645db69cfce8fc42` —
    `let assert = 1` + `print(assert)`.
  - `case-b.vis` `ff3b265c99be3268baa60097f978751e288096ec9e0ff39d147a93754e5474f7` —
    `fn assert() -> int: return 7` + `fn main(): print(assert())` (tương đương `fn assert() {}`).
  - `case-c.vis` `cb749c85c9c2bd62eae406d8a1d426bf444139098f109b37c71cf970209283ee` —
    `var assert: int = 5` + `print(assert)`.
  - `variants.vis` `06840d8e78d4a431bad2a9b6940bc4fb92c6eaacd6716b70f859996f16458596` —
    `var assert = 3`, gán lại `assert = 4` **đầu câu lệnh**, gọi hàm, để kiểm chứng phân giải.

## 1. Repro (ba lệnh theo lệnh giao) — triệu chứng **KHÔNG** tái lập

Log đầy đủ stdout/stderr/exit + sha binary: `/home/ps/vislogs/st330c-repro-summary.log` (sha256
`8f84e88e1b9582a713c9f884fc5f4f5da0600532598606f2ee2b337f688f3b72`), log thành phần
`/home/ps/vislogs/st330c-repro-{a,b,c,variants}.log`. Mọi lệnh chạy **một binary duy nhất** ở trên.

| Ca | `vis check` | `vis run` | `vis run --vm --no-cache` | Đọc |
|---|---|---|---|---|
| **A** — `let assert = 1` | **exit 0**, `ok 1 - case-a.vis`, stderr rỗng | **exit 0**, in `1` | **exit 0**, in `1` — **byte-bằng** interp | `assert` sau `let` là định danh, không sinh lỗi |
| **B** — `fn assert() -> int` | **exit 0**, `ok 1 - case-b.vis` | **exit 0**, in `7` | **exit 0**, in `7` — **byte-bằng** | tên hàm `assert` hợp lệ, gọi `assert()` đúng |
| **C** — `var assert: int = 5` | **exit 0**, `ok 1 - case-c.vis` | **exit 0**, in `5` | **exit 0**, in `5` — **byte-bằng** | khai báo kiểu có tên `assert` hợp lệ |
| **variants** — `assert = 4` đầu câu | **exit 0** | **exit 0**, in `4` rồi `9` | **exit 0**, in `4` rồi `9` — **byte-bằng** | `assert = …` được phân giải là **gán**, không phải câu lệnh assert |

**(Ghi chú ca B lần đầu)**: bản nháp dùng `fn assert(): return 7` (không ghi kiểu trả) ⇒ `VS0412
… cần (), được int` — lỗi do **suy luận kiểu trả**, không phải do tên `assert`; thêm `-> int` thì
check/run/vm đều sạch. Ca B cuối cùng dùng dạng đã sửa.

**Kết luận repro**: nợ `#46` (gốc `R13 §5`, `agent/SO-NO.md:133`) mô tả "`assert` là từ khoá câu
lệnh; dùng `assert` làm định danh (biến/hàm) bị nhập nhằng — chưa có luật đặt tên/chẩn đoán riêng".
Trên nền này cả ba hình thức `let assert` / `fn assert()` / `var assert: int` **chạy đúng** ở cả hai
engine, `check`/`check-json`-tương đương sạch, stdout **byte-bằng** interp ↔ VM, exit **0** ổn định;
phép gán `assert = …` đầu câu cũng được phân giải đúng (không nhầm thành câu `assert`). ⇒
**không tái lập lỗi nhập nhằng**, **KHÔNG sửa mã**, không mở lane tối thiểu, không đụng SPEC.

## 2. Bằng chứng độc lập (đọc mã/tài liệu, không sửa)

- `docs/SPEC.md:52` — "`test`, `assert`, `spawn` là **từ khoá mềm** theo ngữ cảnh"; `:68` —
  "`assert` là từ khoá mềm ở đầu câu lệnh (xem §3.3); `assert(...)` vẫn là lời gọi"; `:255` EBNF
  `assert_stmt := 'assert' expr [',' expr]`; `:273` ngữ nghĩa `assert cond[, "msg"]`.
- `CHEAT-SHEET-ViScript.md:62` — "`assert` là **soft keyword** theo ngữ cảnh, không nằm trong bảng
  từ khoá của lexer" (bảng `KEYWORDS` 40 mục trong `crates/vis-syntax/src/lex/token.rs:185` **không**
  chứa `assert`).
- `crates/vis-syntax/src/parse/lenh.rs:89–131` (ST-83 / VD-109, `cst.rs:70` `AssertStmt`) — quy tắc
  chẩn đoán ngữ cảnh tường minh: `assert` **không** được coi là câu lệnh khi theo sau là `(`, `.`,
  `[`, `=` (gán), `+=`/`-=`/… (gán ghép), hoặc xuống dòng/EOF; các trường hợp đó giữ đường
  **biểu thức/định danh**. Đây chính là "luật" mà nợ `#46` ghi là "chưa có" — luật đã có từ ST-83.
- Không có mã chẩn đoán riêng cho "dùng `assert` làm tên" vì **không phát sinh nhập nhằng** cần chẩn
  đoán; khi dùng sai ngữ cảnh, lỗi là lỗi biên dịch thường (vd `VS0412` không gán được cho `let`,
  `VS0201` sai cú pháp), interp ≡ VM byte-khớp. Đây là **xử lý đúng**, không phải feature gap.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st330c-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (toolchain **1.100.0**, `--jobs 2`) | `BUILD_EXIT=0` | `03e77b9fa06726e5dc56dea0cd7558725b21df0efdab131f9ac794a10aba5cae` (`st330c-build.log`) |
| Repro (3 ca × 3 chế độ + variants) | tất cả `exit 0`, interp ≡ VM byte-bằng | `8f84e88e1b9582a713c9f884fc5f4f5da0600532598606f2ee2b337f688f3b72` (`st330c-repro-summary.log`) |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955 passed / 3955 run, 4 skipped**, mọi doc-test `ok`, check fmt/clippy/R1..R10/DAG sạch, self-test 20 ca âm OK, **L0 OK** | `fcc586d3f5ebef89542b76e7a395b2d0b527c3aa29ba9b0d84d8516aff398f45` (`st330c-gate-fast.log`) |

Log thành phần: `st330c-repro-a.log` `fd2ab0c29f1bc0249cdf7ad7b2059982340a994412fa6e710fad37439ac9bc2f`;
`st330c-repro-b.log` `abd86050f570e00164241ca4d81649812731a140040f2e7088ebba986ed67ced`;
`st330c-repro-c.log` `6226404cd06c0b1fbc9b09036a7b160687ca828bf4058b9f906506d4a28f5032`;
`st330c-repro-variants.log` `686bef0dbe6274298efa01e820b5451c8197e8179a8e374a637fedd466215e6c`.
`git status --short --branch` = `## plan/st330c` (sạch), `git diff --stat` rỗng ⇒ **0 dòng mã đổi**,
không chạy `vis-diff` (không đụng compiler/runtime/VM, theo VD-289).

## 4. Đề xuất Agent 0

- Đóng nợ **`#46` dạng "hết hạn / đã có luật (từ khoá mềm) và xử lý đúng"** trong `agent/SO-NO.md`
  (dòng 133: `mở` → `đóng ở ST-83/VD-109`, do **Agent 0** thực hiện — VD-279 Builder không tự sửa sổ).
  Căn cứ §1: `let assert` / `fn assert()` / `var assert: int` đều chạy được, `check` 0,
  `run`/`run --vm --no-cache` 0, stdout byte-bằng; luật phân giải đã có ở `SPEC.md:52,68` và
  `parse/lenh.rs:89–131` từ **ST-83 / VD-109**; "chẩn đoán riêng" là không cần thiết vì không có
  nhập nhằng để chẩn đoán.
- **Không** tự mở rộng ngôn ngữ/SPEC, **không** nợ mới. Nếu A0 vẫn muốn một mục tài liệu riêng
  biệt (ví dụ ghi rõ ví dụ `let assert` / `fn assert()` trong CHEAT-SHEET) thì đó là thay đổi
  **docs-only do A0 hoặc lát docs riêng** quyết, không nằm trong lát repro-first này.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không có blast radius ⇒ không HOLD.
