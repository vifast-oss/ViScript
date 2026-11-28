<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-334a — repro-first nợ `#6`: `impl_pairs` per-tệp / dispatch xuyên tệp — **KHÔNG tái lập** (VD-270 đã đưa `impl` vào bảng chung; hết hạn)

- **Nhánh** `plan/st334a`, worktree `/home/ps/viswt/st334a`, HEAD
  `6ae0be67ecfc3fd7666cb17f2fe49dd5b364b465` (`[ST-00] VD-328: chot Song 22 …` + VD-329 mở Sóng 23).
  Lệnh ghi nền `main` `6fb2c239` (`[ST-00] QUEUE: them 4 hang ST-334a..d`); commit đó có trong lịch sử
  nhưng **không phải tổ tiên** của HEAD worktree này — mọi số liệu dưới đây đo tại HEAD nêu trên.
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` /
  `agent/QUEUE.md` (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận luật R8 OK), `git status` sạch trước khi commit.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`,
  `RUSTUP_TOOLCHAIN=1.100.0`; `/usr/bin/cargo` là 1.93.1 nên **không** dùng),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st334a`
  (đĩa, không tmpfs). Đĩa đầu **20 G** → cuối **14 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --bin vis`), `BUILD_EXIT=0`,
  log `/home/ps/vislogs/st334a-build.log` (sha256
  `b1f77d15c0ec38ee7e154d6c7c5f3e67fb424f25816630df24acf5cd817c06a2`).
  Mọi lệnh §1 chạy **một binary duy nhất** `target/debug/vis`, sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`. Sau `gate --fast` (vis-dev build
  lại cùng nguồn) sha256 **không đổi** (`b669ebc9…`) ⇒ nguồn không đổi.

## 1. Repro — ca tối thiểu đúng lệnh: A khai `type P derives Eq` + `impl` method, B `use ./a` rồi gọi method P

Log đầy đủ stdout/stderr/exit + sha binary: `/home/ps/vislogs/st334a-repro-1.log` (sha256
`b072790294ecdbf2db8416c1e2d8bc3706f7d79fe7b885738908ad0bab36bf5c`); script
`/home/ps/vislogs/st334a-repro-run.sh` (sha256
`20f67ca6072200242d76c2760a9404afa15cc028cffd9ac552eb297d971022e1`). Case nằm **ngoài repo** tại
`/home/ps/vislogs/st334a-repro-case/`, đuôi `.vis` (chế độ script).

**`a.vis`** (sha256 `1860665c8a7e69097f9ed8aba651aacca6727185b2fffb39ae4a5e6376f94c26`):

```
pub type P derives Eq:
    x: int

impl P:
    fn tong(self) -> int:
        self.x + 1
```

**`main.vis`** (sha256 `6684994dfc60e73cf8f8d29c43fb3d1faac21c233e18b60245ac28b9d8884344`):

```
use ./a

fn main():
    let a: P = P(x: 3)
    let b: P = P(x: 3)
    print(a.tong())
    print(a.eq(b))
```

Ca trên gọi **cả hai** vế của `#6` xuyên tệp: `a.tong()` = `impl` viết tay ở `a.vis`, và
`a.eq(b)` = phương thức **sinh từ `derives Eq`** ở `a.vis`.

| Lệnh | Exit | stdout / stderr |
|---|---|---|
| `vis check main.vis` | **0** | TAP `version 13 / 1..1 / ok 1 - …/main.vis`, stderr rỗng |
| `vis run main.vis` (interp) | **0** | `4` / `true`, stderr rỗng |
| `vis run --vm --no-cache main.vis` | **0** | `4` / `true` — **byte-bằng** interp, stderr rỗng |

**Kết luận repro**: dispatch xuyên tệp **thấy impl** ở cả hai dạng — `impl` viết tay lẫn `impl` sinh
từ `derives Eq`. `check/run/VM 0/0/0`, stdout `4\ntrue\n` byte-đều, stderr rỗng, **không** có
`VS0403` “trait có phương thức nhưng chưa cài”, không trap. Triệu chứng `#6` **KHÔNG tái lập**.
Không có lệch để vá ⇒ **không sửa mã**, không mở lane tyck/compiler, không tạo test, blast radius = 0
⇒ **không HOLD**.

## 2. Giải thích (đọc mã/lịch sử, không sửa)

Nợ `#6` mô tả bảng `impl_pairs` **cục bộ từng tệp** (`Lowerer::impls`) — `impl` sinh từ `derives` ở tệp
khác không thấy khi dispatch. Cơ chế đó **đã bị thay bởi VD-270** (“`impl Trait for Type` xuyên module”):

- `crates/vis-types/src/lower/trait_impl/mod.rs:140-159` — `dang_ky_impl()` đăng ký phương thức vào
  **bảng cục bộ** `self.impls` **và** bảng **chung** `Symbols::impls` (mỗi bản ghi `ImplDangKy` kèm
  `mod_id`, khử trùng theo `(sym, mod_id)`).
- `crates/vis-types/src/lower/trait_impl/mod.rs:161-179` — `khop_impl()` tra **cục bộ + chung của module
  khác**: lặp `symbols.impls`, bỏ bản ghi cùng `mod_id`, và trả `sym` khớp `(ten kiểu, tên method)`.
  `method_sym()`/`dispatch_tinh` dùng kết quả này ⇒ call-site ở tệp khác vẫn thấy `sym` phương thức.
- `crates/vis-types/src/lower/trait_impl/sinh.rs:145-160` — `sinh_pt()` (đường sinh `derives Show/Eq`)
  gọi chính `dang_ky_impl()` ở dòng 160 ⇒ `impl` sinh từ `derives` cũng vào bảng chung, y hệt `impl`
  viết tay. `sinh_derive()` (`sinh.rs:96-140`) đưa cặp `(ty, "Show"/"Eq")` vào `impl_pairs` rồi nối
  `HItem::Impl` sinh vào cuối `items` (`co_so.rs:150-170`) — đúng lượt 1c trước khi hạ thân.
- `crates/vis-loader/src/modules/nap.rs:330-348` — `lower_into(&mut self.symbols, …)` dùng **một**
  `Symbols` chung cho mọi module trong đơn vị biên dịch ⇒ bản ghi `impl` của `a.vis` có mặt khi hạ
  `main.vis`.
- Hợp đồng đã có test trong cây: `crates/vis-cli/tests/lang_it/vd270_impl_module.rs:399-424`
  `derives_impl_xuyen_module()` (`pub type SanPham derives Show, Eq` ở tệp phụ, gọi `a.show()`/`a.eq(b)`
  từ tệp chính, kỳ vọng `{ten: banh, gia: 3}\ntrue\n`) — cùng bản chất ca repro này, xanh trong gate.

`agent/SO-NO.md:93` vẫn ghi `#6 … mở` ⇒ **stale**: cơ chế bảng chung đã đầy từ VD-270/ST-270. Đây là nợ
**hết hạn**, không phải feature gap, và không phải “đúng thiết kế” (không ghi cụm đó). Lát này **không**
đổi mã/comment để tránh churn; chỉ đề xuất A0 đóng sổ.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st334a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa, `BUILD_EXIT=0`) | OK | `b1f77d15c0ec38ee7e154d6c7c5f3e67fb424f25816630df24acf5cd817c06a2` |
| Repro 1 ca × 3 lệnh (stdout/stderr/exit + sha binary) | `0/0/0`, stdout `4\ntrue\n` byte-bằng 2 engine, stderr rỗng | `b072790294ecdbf2db8416c1e2d8bc3706f7d79fe7b885738908ad0bab36bf5c` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- clippy: OK`, `--- luật R1..R10: OK`, DAG 5 tầng OK, DAG self-test OK, build OK, nextest **3955 passed / 4 skipped**, doc-tests OK; R8 **39/40** | `9b32acd752ca7d7a820d94b36626215ce9b72111749ce878951031ff5255ba63` |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. **Không chạy
`VIS_DIFF_N=100000 ./bin/vis-diff`**: lát này **không đổi dòng mã sản phẩm**, không chạm
compiler/runtime/VM (điều kiện lệnh không thỏa); `lech` = N/A. Binary sau gate cùng sha với binary repro
⇒ không có thay đổi nguồn. `git status` sạch, `git diff --stat` rỗng trước khi commit journal.

## 4. Đề xuất Agent 0

- Đóng nợ **`#6` dạng “hết hạn / VD-270 đã đưa `impl` (kể cả sinh từ `derives`) vào bảng chung”** trong
  `agent/SO-NO.md` (`SO-NO.md:93`): căn cứ §1 — `a.vis` khai `type P derives Eq` + `impl P` method,
  `main.vis` `use ./a` rồi gọi `a.tong()` và `a.eq(b)` ⇒ `check/run/VM 0/0/0`, stdout `4\ntrue\n`
  byte-bằng 2 engine, stderr rỗng; §2 — `dang_ky_impl()` ghi cả bảng chung `Symbols::impls`,
  `sinh_pt()` (đường derives) đi qua đó, và `khop_impl()` tra bảng chung của module khác; loader dùng
  một `Symbols` chung cho mọi tệp. Gợi ý dòng sổ:
  *“đóng ở ST-334a — hết hạn: VD-270 đưa mọi `impl` (viết tay + sinh từ `derives`) vào bảng chung
  `Symbols::impls`; dispatch tra cục bộ + module khác; ca `derives Eq` + `impl` ở tệp phụ, gọi từ tệp
  chính ⇒ check/run/VM 0/0/0 `4/true` byte-bằng, không VS0403”*.
- **Không** sửa `impl_pairs`/`khop_impl`/comment từ lát này (không tạo churn), **không** mở nợ mới.
  Builder **không** tự sửa sổ nợ/DECISIONS (VD-279). Không merge/push, không tag phát hành; VD-289 tiếp diễn.
