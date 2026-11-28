<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-349a — Repro-first `#67`: `self` in gọn — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st349a`, worktree `/home/ps/viswt/st349a`, HEAD
  `cabc9e4f9daa263a1a3f526e811079629766436f` (`[ST-00] VD-358: chot Song 37 … + VD-359 mo Song 38`).
  Nền giao `main` `33fe030682d60ef8f8798ecb92ecac465072a837`
  (`[ST-00] QUEUE: them 4 hang ST-349a..d (VD-359)`); HEAD là **tổ tiên trực tiếp** của nền,
  `git merge-base main HEAD` = HEAD ⇒ **0 dòng mã đổi** giữa nền và HEAD. **Không** đụng repo
  chính, **không** merge/push/tag.
- **Lane** (R7 — mọi nguồn/driver/log nằm **ngoài repo**): build/repro `TMPDIR`
  `/home/ps/vislogs/st349a-tmp`, gate `TMPDIR` `/home/ps/vistmp/st349a/gate-tmp` (đều là đĩa,
  không tmpfs); driver + `.vis`
  `/home/ps/vislogs/st349a-repro-67-driver.py` + `/home/ps/vislogs/st349a-repro-mod/`; log
  `/home/ps/vislogs/st349a-{build,repro-67*,gate-fast}`. **0 dòng mã sản phẩm**, **0 tệp
  `crates/`**, **0 fixture trong repo**, **không** đụng `agent/SO-NO.md` (`#67` giữ nguyên
  `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật `agent/DECISIONS.md`/`QUEUE.md`/SPEC,
  **không** diff.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa **16 G → 9,4 G** sau build + repro + gate (**> ngưỡng dừng 5 G**).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` + `vis-host-linux/tests/` = **39/40**.

## 1. Repro (binary debug dựng trong worktree)

`cargo build -p vis-cli --bin vis` → `BUILD_EXIT=0` (27,12 s; log
`/home/ps/vislogs/st349a-build.log` sha256
`5a3708f5314b41d4aaefe40d9b1941cb51e5a5f29becefd6d9b68d75a5c90246`). Binary
`/home/ps/viswt/st349a/target/debug/vis`, sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** (trùng hệt baseline
ST-347b/ST-348a ⇒ cùng nguồn, build tái lập được).

Driver Python `/home/ps/vislogs/st349a-repro-67-driver.py` (sha256
`2c21ad6374d7d090629e051cadbc060c245157e63d28e7157face87d94267b1e`) dựng server
`vis lsp --stdio` thật bằng frame `Content-Length`/JSON-RPC 2.0: `initialize` + 4× `didOpen`
+ hover/signatureHelp/completion/typeDefinition/inlayHint, đóng stdin ⇒ EOF exit 0, stderr rỗng.
Log chính `/home/ps/vislogs/st349a-repro-67.log` (sha256
`f14668458914013f040eb4adcfd85c4b1aff709edbe3d1f2f72c4ec951150415`), stdout thô + exit code
+ sha binary đều nằm trong log này; driver stdout `/home/ps/vislogs/st349a-repro-67-driver.out`.

Nguồn thử (generic receiver — đúng yêu cầu ca tối thiểu):

```vis
type Hop[T]:
    v: T

impl Hop[T]:
    fn show(self) -> str:
        "hop"

    fn goi(self) -> T:
        self.v

fn main():
    let h: Hop[int] = Hop(v: 1)
    print(h.show())
```

| id | Yêu cầu | Quan sát (`result`) | Kết luận |
|---|---|---|---|
| 2 | hover `show` khai báo (`impl Hop[T]`) | ` ```vis\nfn show[T](self) -> str\n```\n\nphương thức của \`Hop[T]\`` | Chữ ký **in gọn** `self` (không `: {error}`); dòng chủ `Hop[T]` chính là kiểu impl = kiểu thật của `self`. |
| 3 | hover `self` khai báo | `từ khoá: self` | `self` được xử lý như từ khoá — không in kiểu tại token (xem caveat). |
| 4 | hover `show` lời gọi `h.show()` | `fn show[T](self) -> str` + `phương thức của \`Hop[T]\`` | Hệ maintained cả hai vị trí; chủ lấy từ impl generic, không đoán. |
| 5 | hover `self` trong thân `self.v` | `từ khoá: self` | Như id=3. |
| 6 | `signatureHelp` trong `h.show()` | `null` | **Đúng thiết kế**: `chu_ky.rs:3-5` chỉ hỗ trợ hàm cấp tệp có trong `items`; method ⇒ `null` (không đoán). |
| 7 | completion sau `h.` (`h: Hop[int]`) | 51 item fallback, **không** có `show` | Nợ receiver generic của **#65**, không phải #67 — ghi caveat, không gộp vào đây. |
| 8 | `typeDefinition` trên `self` (thân `self.v`) | `Location` tại `line 0, char 5..8` = định danh `Hop` | **Bằng chứng suy kiểu `self` thật đã hoạt động**: `type_definition.rs:487-497` ghi đè `sym` của `self` bằng `imp.ty`. |
| 9 | `inlayHint` toàn tệp | `[]` | Không có `let`/`var` không nhãn — không nhiễu. |

**Đối chứng không generic** (tách nợ #67 khỏi #65):

| id | Yêu cầu | Quan sát |
|---|---|---|
| 11 | completion sau `p.` (`p: P`, `impl Show for P`) | `show`, kind 2, **`detail = "fn show(self) -> str"`** — khớp nguyên văn mô tả nợ #67. |
| 12 | hover `show` khai báo (tệp hợp lệ) | ` ```vis\nfn show(self) -> str\n```\n\nphương thức của \`P\`` |
| 13 | hover `show` lời gọi `p.show()` | y hệt id=12 |

> Ghi chú phương pháp: `didOpen` tệp có dòng cuối `p.`/`h.` dở ⇒ `VS0201 mong định danh` là
> lỗi cú pháp có chủ đích để chạy completion; tệp đó hover trả `null` (id=10) nên tôi thêm tệp
> `main-plain-valid.vis` hợp lệ cho hover đối chứng (id=12/13). Không đổi mã, chỉ đổi đầu vào.

`publishDiagnostics`: 4 frame / 2 chẩn đoán, cả hai đều `VS0201` tại dòng `p.`/`h.` dở của
hai tệp completion — đúng kỳ vọng; tệp hover generic **sạch**. Exit **0**, stderr **rỗng**.

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#67` (`agent/SO-NO.md:154`, nguồn `R14 §5`, còn `mở`) có hai vế:

1. **"Chữ ký method hiển thị `fn show(self) -> str` (bỏ `: {error}`)"** — chính là hành vi
   được **chọn và khoá bằng mã**, không phải thiếu tính năng. `crates/vis-lsp/src/analysis/
   phan_tich.rs:85-92` ghi rõ: *"`self` trong `impl` chưa có kiểu cụ thể (tyck để `{error}`)
   ⇒ in gọn `self`, không để `self: {error}` trong chữ ký gợi ý."* Repro tái lập đúng byte
   `fn show(self) -> str` ở `completion.detail` (id=11) và `fn show[T](self) -> str` ở hover
   generic (id=2/4). Đây là giao diện có chủ đích từ ST-91, không phải rác cần sửa.

2. **"Chưa suy kiểu `self` thật cho hover/detail"** — đã **hết hạn** sau VD-270. Hover phương
   thức (`goi_y.rs:411-437`) lấy chủ từ `Phuong.chu = tbl.show(&imp.ty)` (`phan_tich.rs:242-251`),
   tức **kiểu impl thật** (`P`, `Hop[T]`) — in thành dòng `phương thức của \`<chủ>\`` ngay dưới
   chữ ký. Thêm vào đó `type_definition.rs:487-497` và `inlay_hint.rs:114-117` dùng `dat_kieu`
   gán `imp.ty` cho `sym` của `self`; repro id=8 chứng minh `self` trong thân method nhảy đúng tới
   khai báo `Hop`. Như vậy kiểu `self` **đã được suy thật** trong LSP; phần còn lại của chữ ký
   in gọn là lựa chọn trình bày, không phải thiếu suy kiểu.

**Caveat (ghi để A0 cân nhắc, KHÔNG tự mở nợ/sửa mã)**:
- hover trực tiếp vào token `self` trả `từ khoá: self` (id=3/5) — `self` nằm trong bảng từ khoá,
  được `gia_tri_hover` xử lý trước `hover_phuong` (`goi_y.rs:487-489`). Muốn hiện `self: Hop[T]`
  tại token này là **thay đổi hành vi hover từ khoá**, cần VD mới.
- `signatureHelp` trên lời gọi method trả `null` (id=6) — phạm vi thiết kế `chu_ky.rs`, không phải #67.
- completion sau receiver generic do **người dùng định nghĩa** (`h: Hop[int]`) vẫn fallback 51 mục,
  chưa member-scoped (id=7) — vế receiver generic của **#65**, nằm ngoài #67 (đã đóng ở ST-345b
  cho `list[P]`/`Option[P]`); nếu A0 muốn coi là nợ riêng, cấp số mới, không gộp vào #67.

## 3. Gate xác nhận 0 đổi mã

`./vis-dev gate --fast` → **PASS** (log `/home/ps/vislogs/st349a-gate-fast.log` sha256
`5486dfda264325f76d30fb35b8ee377f0aacdc5ad38a83de790a55687016f0f0`): fmt / clippy /
R1..R10 / DAG 5 tầng / DAG self-test / toolchain / release / self-test case âm / `vis explain`
/ báo cáo R* / fixture âm / build / doc-examples (31 khối: 26 xanh + 5 ngoại lệ đỏ đúng) /
readme-examples **đều OK**; nextest **3965 run / 3965 passed / 4 skipped** (64,383 s) +_doc-test_
0 fail; `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`.

> **Gate attempt #1 — hạ tầng, không phải mã**: lần đầu dùng `TMPDIR=/home/ps/vislogs/
> st349a-gate-tmp`, thư mục bị xoá giữa chừng ⇒ `bin/vis-dag-check:33` `mktemp` báo
> *"No such file or directory"*, `--- DAG 5 tầng: FAIL`, `GATE_EXIT=1` (fmt/clippy/R1..R10
> đã OK trước đó). Đổi `TMPDIR=/home/ps/vistmp/st349a/gate-tmp` (đã `mkdir -p`) rồi chạy lại ⇒
> PASS. Không sửa mã, không đổi cổng, chỉ đổi đường dẫn tạm ngoài repo.

**Ổn định sau gate**: chạy lại đủ 13 ca với binary sau gate sha
**`eec80e2e325953290678d85a382f1ef4ed6fd726dbaba1891821cfbe0b2f37f4`** (khác sha trước gate
chỉ vì `vis-dev` build `--workspace`, cùng nguồn) ⇒ hover/detail/signature/typeDefinition
**byte-bằng logic** với trước gate, `VERDICT` vẫn `GON_CO_CHU_DUNG_THIET_KE`
(`/home/ps/vislogs/st349a-repro-67-postgate.log` sha
`69f5976c4468c93cde261f37e3b84bccb9804aa5f9465c7f960cd1ee2bcb63e0`, driver stdout
`...-postgate-driver.out`).

**Kiểm chứng 0 đổi mã**: `git status --short` rỗng, `git diff --stat` rỗng trước khi commit
journal này; R8 `8` tệp cấp 1 trong `crates/vis-cli/tests` (≤ 15) và `39/40` tổng tệp `.rs`
cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/`. Đĩa cuối **9,0 G** (> ngưỡng dừng 5 G).

## 4. Đề xuất A0

Đóng `#67` dạng **đúng thiết kế / hết hạn** (kèm 3 caveat mục 2), giữ nguyên dòng
`agent/SO-NO.md` cho A0 cập nhật theo VD-279. Không sửa HIR/LSP, không mở/đóng nợ khác,
không diff, không merge/push.
