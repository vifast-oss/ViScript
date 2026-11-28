<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-350b — Repro-first `#69`: `.vish` pipeline + `fn main` ⇒ HIR bỏ `main` — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st350b`, worktree `/home/ps/viswt/st350b`, HEAD
  `62f72906e5aa6cfe91256d3158433b45f2d96f26` (`[ST-00] VD-360: chot Song 38 … + VD-361 mo Song 39`).
  Nền giao `main` `58977522bd3f2bf366bdcbbd8dd5c880d9f42fc6`
  (`[ST-00] QUEUE: them 4 hang ST-350a..d (VD-361)`); `git merge-base HEAD main` = HEAD ⇒ HEAD là
  **tổ tiên trực tiếp** của nền, `main` chỉ thêm **1 commit QUEUE** ⇒ **0 dòng mã đổi** giữa nền và
  HEAD. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane** (R7 — mọi nguồn/driver/log nằm **ngoài repo**): driver + `.vish`
  `/home/ps/vislogs/st350b-repro-69.sh` và `st350b-repro-69-addendum.sh`; `TMPDIR`
  `/home/ps/vistmp/st350b-tmp`, `CARGO_TARGET_DIR` `/home/ps/vistmp/st350b-target` (đều là đĩa,
  không tmpfs); log `/home/ps/vislogs/st350b-repro-69.log` và `st350b-gate-fast.log`. **0 dòng mã
  sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng `agent/SO-NO.md` (`#69`
  giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật `DECISIONS`/`QUEUE`/SPEC,
  **không** diff.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa **15 G → 8,6 G** sau build + repro + gate (**> ngưỡng dừng 5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis --bin test-child` → `BUILD_EXIT=0` (52,71 s). Binary
`/home/ps/vistmp/st350b-target/debug/vis` sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt** baseline
ST-347b/ST-348a/ST-349a ⇒ cùng nguồn, build tái lập được. `test-child` sha256
`bbee27ec35663626bff4f7d06d189beb0a8da5710cd7c1547ef26a57af94cec1`. Log chính
`/home/ps/vislogs/st350b-repro-69.log` sha256
`db84934522f470b4ad294dc081e65d81780f97f82eff544114c5ec25718c6d9d` — chứa stdout/stderr/exit
thô, lệnh gọi, nguồn ca và sha binary.

Ca tối thiểu (yêu cầu) — `a.vish`, **vừa có pipeline cấp tệp vừa `fn main`**:

```vish
fn main(p: cap[Proc]):
    pass

/home/ps/vistmp/st350b-target/debug/test-child echo A
```

| id | Lệnh | Exit | stdout | stderr | Kết luận |
|---|---|---:|---|---|---|
| 1 | `vis check a.vish` | 0 | `TAP version 13 / 1..1 / ok 1 - a.vish` | rỗng | Hợp lệ (check không chặn) |
| 2 | `vis run a.vish` (interp) | 0 | `[A]` | rỗng | **Pipeline chạy**, không phải thân `main` |
| 3 | `vis run --vm --no-cache a.vish` | 0 | `[A]` | rỗng | VM **cùng byte** interp — cùng HIR đã lọc |
| 4 | `vis run --vm --dump-bytecode --no-cache a.vish` | 0 | `[A]` | `VBC1 version=2 entry=0 consts=6 funcs=1`, `func[0] main arity=0 … code=8` gồm `Const "echo"`, `Const "A"`, `exec…test-child`, `render` | `funcs=1`: chỉ có **entry tổng hợp** quanh pipeline; **`main` nguồn đã bị bỏ trước codegen** |

> **Đọc đúng dump**: chữ `main` trong `func[0] main` là tên hàm entry do codegen sinh ra cho
> pipeline (xem `vis-bytecode/src/codegen.rs`), **không phải** `fn main` trong nguồn. Số
> `funcs=1` và thân hàm toàn lệnh `exec/render` của pipeline là bằng chứng `main` nguồn không
> còn trong HIR đưa vào codegen.

Đối chứng (tách hành vi, không đổi mã):

| id | Ca | Exit | Quan sát |
|---|---|---:|---|
| 5 | `b.vish`: `fn main(): print("X")` + pipeline | 2 | `b.vish:2:5: error VS0201: trong .vish, fn main chỉ dùng để khai cap; thân main không được chạy — chuyển câu lệnh ra cấp tệp hoặc dùng .vis`; stdout rỗng |
| 6 | `c.vish`: `.vish` **chỉ** `fn main(): print("Y")` (không pipeline) | 2 | cùng `VS0201` ở 2:5 — quy tắc "main chỉ khai cap" áp cả khi không có pipeline |
| 7 | `d.vis`: `.vis` `fn main(): print("Y")` | 0 | stdout `Y` — **`.vis` không bị ảnh hưởng** |
| 8 | `e.vish`: `.vish` **chỉ** `fn main(): pass` (không pipeline) | 101 | `VS0501: tên pass chưa hỗ trợ ở VS0` — chứng minh `main` **KHÔNG** bị bỏ khi thiếu pipeline; thân `pass` được thực thi ⇒ đúng điều kiện `run_cmd.rs:354-364` (bỏ `main` chỉ khi **có cả** pipeline + main) |

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#69` (`agent/SO-NO.md:156`, nguồn `R15 §5` mục 69, còn `mở`) mô tả: *"khi tệp có cả pipeline
cấp tệp và `fn main`, HIR bỏ `main` để pipeline chạy; `main` chỉ khai `cap` — thay đổi ngữ nghĩa
so trước, có thể ảnh hưởng tệp lạm dụng `main`; chỉ xảy ra khi thân `main` rỗng/`pass`"*.

Hành vi repro ở mục 1 **khớp nguyên văn** mô tả đó, và mô tả đó chính là **quyết định có thẩm
quyền**, không phải lỗi:

1. **VD-111** (`agent/reports/R15-viscript.md` §6; nguồn sự thật cao hơn tài liệu thiết kế) chốt:
   *"`.vish` `fn main` **chỉ khai `cap`** — thân có câu lệnh ⇒ `VS0201` tại câu lệnh đầu, không
   chạy; thân rỗng/`pass` hợp lệ"* và *"pipeline cấp tệp là entry"*. Repro id 1–4 (pipeline chạy,
   hai đường cùng byte) và id 5 (VS0201) tái lập đúng chữ ký này.
2. **Mã hiện hành** `crates/vis-cli/src/cli/run_cmd.rs:351-364` mang comment tường minh
   *"**ST-93 (VD-111)**: trong `.vish`, pipeline cấp tệp là chương trình; `fn main` (nếu có) chỉ
   khai `cap` — không được 'nuốt' pipeline. Chỉ bỏ `main` khi có **cả** câu lệnh cấp tệp; `.vish`
   chỉ có `main` vẫn chạy `main` như cũ. Cả interp + VM nhận **cùng** HIR đã lọc."* — đúng điều
   kiện đã kiểm chứng ở id 8.
3. **Khoá bằng test** `crates/vis-cli/tests/cli_it/vish_main.rs`: ca (a) `main_rong_va_pipeline_hop_le`
   khẳng định interp + VM cùng in `[a]\n`, exit 0; ca (b)(c)(e) khẳng định `print`/`let`/`assert`
   trong thân `main` ⇒ `VS0201` exit 2, **không chạy**; ca (d) khẳng định `.vis` không đổi. Repro
   id 1–7 trùng từng ca.

Vậy `#69` là **ghi chú rủi ro tại thời điểm đổi ngữ nghĩa (ST-93)** nằm trong danh sách *nợ có chủ
đích* R15 §5 — không phải khoảng trống giữa mã và quyết định. Quyết định đã chốt (VD-111), mã đã
thi hành và test đã khoá ⇒ finding **hết hạn / đúng thiết kế**. Không sửa HIR, không mở nợ mới.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:
- Đây là **đổi ngữ nghĩa có chủ đích** so với trước ST-93: `.vish` từng đặt câu lệnh trong `fn main`
  nay trả `VS0201` (exit 2). Muốn tương thích ngược cần **VD mới**, không được sửa im lặng HIR.
- `pass` được nhận diện **theo tên** (`HStmt::Expr(Var("pass"))`) — nếu đổi lowering, phải sửa cả
  phép nhận diện "main rỗng" này (ngụ ý nợ kế cận **#70** trong R15 §5). Không gộp vào `#69`.
- Pipeline gọi lệnh ngoài cần `cap[Proc]` dưới `--strict-caps`; chế độ mặc định vẫn không siết
  (`R15 §5` mục 68/74). Nằm ngoài phạm vi `#69`.
- Giữ nguyên dòng `agent/SO-NO.md` `#69 = mở` cho A0 cập nhật theo VD-279.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (log `/home/ps/vislogs/st350b-gate-fast.log` sha256
`1c9927012e1679a1f4ad695eb3b63658c80bbb27fb5fa18d9536d57dc208bf29`): fmt / clippy /
R1..R10 / báo cáo R* (37 báo cáo, 496 hàng QUEUE) / build / doc-examples **đều OK**; nextest
**3965 run / 3965 passed / 4 skipped** (61,993 s) + doc-test 0 fail;
`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng, `git diff --stat` rỗng trước khi commit journal
này (chỉ có commit `[ST-350b]` mang đúng tệp journal). R8 `8` tệp cấp 1 trong
`crates/vis-cli/tests` (≤ 15) và `39/40` tổng tệp `.rs` cấp 1 trong `crates/*/tests/` +
`vis-host-linux/tests/`. Đĩa cuối **8,6 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng `#69` dạng **đúng thiết kế / hết hạn** (kèm 4 caveat mục 2), giữ nguyên dòng
`agent/SO-NO.md` cho A0 cập nhật theo VD-279. Không sửa HIR/LSP, không mở/đóng nợ khác, không
diff, không merge/push.
