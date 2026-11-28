<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-332b — repro-first nợ `#5`: siêu trait bắc cầu mới kiểm một tầng — **KHÔNG tái lập** (kiểm đã đầy; hết hạn)

- **Nhánh** `plan/st332b`, worktree `/home/ps/viswt/st332b`, HEAD
  `9a0903ccb4380a31395254887e19a4b7771db112` (`[ST-00] VD-324…`; nền `main`
  `2c9e1f17693d73ce8c4038995271ef6cbf6423b0` theo lệnh). **Không** đụng repo chính, **không**
  merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
- **Lane**: journal + repro. **Không đổi dòng mã sản phẩm nào**, không tạo test, không `.rs` cấp 1
  mới (R8 giữ **39/40** — gate xác nhận 2 case âm R8 “bị bắt”), `git status` sạch trước khi commit.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH` + `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` là 1.93.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp-st332b` (đĩa, không tmpfs). Đĩa đầu **23 G** → cuối **17 G**
  (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build --jobs 2 -p vis-cli --bin vis`),
  `BUILD_EXIT=0`, `/home/ps/vislogs/st332b-build.log` (sha256
  `6c732aa25bb42fe3c5e69e527610f7e9efd3b49b3dbbb43ce0da2fec4fc20836`).
  Mọi lệnh §1 chạy **một binary duy nhất**: sha256
  `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77` (trùng binary repro của
  ST-331a ⇒ nguồn không đổi). Sau `gate --fast` (vis-dev build lại cùng nguồn) sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro — ca tối thiểu `trait A: B: C` (2 tầng), kiểu `impl A`, gọi method `C`

Log đầy đủ stdout/stderr/exit + sha binary + sha từng nguồn + script:
`/home/ps/vislogs/st332b-repro-final.log` (sha256
`7a214a50d967683d04f15b54903d8ce4a70a63b1d2f67d0ee25dd34fdddd816f`; script
`/home/ps/vislogs/st332b-repro.sh`, sha256
`3e660a40905c3dcf1f40b5ce7280daa1e1369b9cb87953399875bbdce7c7c27d`). Các ca nằm **ngoài repo**
tại `/home/ps/vislogs/st332b-case*.vis` (**đuôi `.vis` / chế độ script** — xem ghi chú cuối §1).

**Ca đích** (`st332b-case1-full-chain.vis`, sha256
`8abaa87b30e23590f9c0382456757ded8138ab3d3941e76d6335f006a35f2a43`): `trait C` có `fn ba`,
`trait B: C` có `fn hai`, `trait A: B` có `fn mo`; `type P` có `impl A for P` + `impl B for P` +
`impl C for P`; gọi `p.mo()`, `p.hai()`, **`p.ba()`** (method của `C` qua chuỗi `A → B → C`):

```
trait C:
    fn ba(self) -> int
trait B: C:
    fn hai(self) -> int
trait A: B:
    fn mo(self) -> int
# impl A/B/C for P defined ...
let p: P = {x: 40}
print(p.mo())
print(p.hai())
print(p.ba())
```

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| **đích** (đủ 3 impl) | `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 …`, stderr rỗng |
| **đích** | `vis run` (interp) | **0** | `40 / 41 / 42`, stderr rỗng |
| **đích** | `vis run --vm --no-cache` | **0** | `40 / 41 / 42` — **byte-bằng** interp |
| thiếu `impl C` (`impl A` + `impl B`, vẫn gọi `p.ba()`, sha `f4171117…`) | check / run / VM | **1 / 2 / 2** | `VS0403 19:1 \`impl B for …\` thiếu \`impl C for …\` (siêu trait \`C\` — kiểm **một tầng**, VD-98)` + `VS0403 26:7 trait \`C\` có phương thức \`ba\` nhưng \`P\` chưa cài (\`impl C for P\`)` ở run/VM |
| chỉ `impl A` (vẫn gọi `p.ba()`, sha `2a1dd01b…`) | check / run / VM | **1 / 2 / 2** | `VS0403 15:1 \`impl A for …\` thiếu \`impl B for …\` (siêu trait \`B\` …)` + `VS0403 21:7 trait \`C\` có phương thức \`ba\` nhưng \`P\` chưa cài (\`impl C for P\`)` ở run/VM |

**Kết luận repro**: với `impl A + B + C` đầy đủ, method `C::ba` **được thấy và chạy đúng** qua
`A → B → C`, check/run/VM `0/0/0`, stdout `40 41 42` byte-bằng cả 2 engine. Với chuỗi bị hở
(thiếu `impl C` hoặc chỉ có `impl A`), tyck **bắt** đúng: chẩn đoán `VS0403` thiếu `impl` ở mỗi
cặp, **đồng thời** nhận diện `ba` là *phương thức đã biết* của trait `C` (`trait \`C\` có phương
thức \`ba\` nhưng \`P\` chưa cài`) thay vì “không có phương thức” chung chung. Triệu chứng `#5`
**KHÔNG tái lập**. Không có lệch để vá ⇒ **không sửa mã**, không mở lane tyck, không tạo test,
blast radius = 0 ⇒ **không HOLD**.

**Ghi chú tái lập (bẫy môi trường)**: lần đầu dùng đuôi `.vish` (chế độ lệnh `vish`) cho cùng nguồn
⇒ `vis check` vẫn `0` nhưng `vis run` trap `VS0501 … HIR error` ở chính lời gọi method. Đây là **khác
biệt chế độ file**, không phải triệu chứng `#5`; mọi số liệu ở bảng trên dùng `.vis` (script) — đã
đối chiếu với fixture có sẵn `test/sem/trait/sieu-trait-du.vis` chạy `42 / 41` exit 0 bằng chính
binary này.

## 2. Giải thích (đọc mã/lịch sử, không sửa)

- `crates/vis-types/src/lower/trait_impl/sieu.rs:15-37` — `kiem_sieu_trait()` lấy **mọi** cặp
  `impl_pairs` và với mỗi cặp `(ty, Trait)` kiểm các **siêu trait trực tiếp** của `Trait` có `impl`
  cùng kiểu hay không (`VS0403`). Nhận xét trong tệp ghi “kiểm **một tầng** (bắc cầu = nợ)” — mô tả
  đúng **mỗi cặp**, nhưng vì hàm lặp qua **toàn bộ** các cặp `impl`, chuỗi `A: B: C` được phủ:
  `impl A for P` kéo `impl B for P`, và `impl B for P` kéo `impl C for P`. Ca 2/3 xác nhận điều này
  (thiếu mắt xích nào ⇒ `VS0403` ngay mắt đó).
- `crates/vis-types/src/lower/expr/goi.rs:328-343` — nhánh `khop_impl` trả `0` tìm trait có chứa
  tên phương thức (`traits` + `traits_ngoai`) và phát đi thông điệp “trait `C` có phương thức `ba`
  nhưng `P` chưa cài” — chính là bằng chứng **method `C` được biết**, không phải lỗi “không có
  phương thức”. Với `impl C for P` có thật, `khop_impl` (`lower/trait_impl/mod.rs:163-179`) dispatch
  tới `sym` phương thức và lower/tyck/codegen cùng thấy (`40 41 42` ở cả 2 engine).
- `agent/SO-NO.md:92` vẫn ghi `#5 … mở` ⇒ **stale**: cơ chế kiểm bắc cầu đã đầy (dù comment nguồn
  còn dùng từ “một tầng”). Đây là nợ **hết hạn**, không phải feature gap và không phải “đúng thiết kế”.
  Lát này **không** đổi comment/mã để tránh churn; chỉ đề xuất A0 đóng sổ.

## 3. Cổng xác nhận (log `/home/ps/vislogs/st332b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (`BUILD_EXIT=0`, 1.100.0, jobs=2, TMPDIR đĩa) | OK | `6c732aa25bb42fe3c5e69e527610f7e9efd3b49b3dbbb43ce0da2fec4fc20836` |
| Repro 3 ca × 3 lệnh (stdout/stderr/exit + sha binary) | đích 0/0/0 byte-bằng `40 41 42`; 2 ca hở chain đều bị `VS0403` + acknowledged method `ba` | `7a214a50d967683d04f15b54903d8ce4a70a63b1d2f67d0ee25dd34fdddd816f` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- clippy: OK`, `--- luật R1..R10: OK`, DAG self-test OK, self-test case âm OK, build OK, nextest **3955 passed / 4 skipped**, doc-tests OK; R8 39/40 | `ec55b7a2360460801c833b87070c2be5ab33ed811ef006a9d03a8bced1f6d91b` |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK`) — không chạy riêng. **Không chạy `vis-diff`**:
lát này **không đổi dòng mã sản phẩm** (không chạm compiler/runtime/VM), theo điều kiện cổng
VD-289/VD-290; repro chỉ đọc/so sánh hành vi. `git status` sạch, `git diff --stat` rỗng trước khi
commit journal.

## 4. Đề xuất Agent 0

- Đóng nợ **`#5` dạng “hết hạn / kiểm bắc cầu đã đầy”** trong `agent/SO-NO.md` (`SO-NO.md:92`):
  căn cứ §1 — `trait A: B: C` + `impl A/B/C for P` gọi `p.ba()` cho `check/run/VM 0/0/0` stdout
  `40 41 42` byte-bằng 2 engine; thiếu mắt xích ⇒ `VS0403` và `ba` vẫn được nhận diện là phương thức
  đã biết của `C`; §2 — `kiem_sieu_trait` lặp mọi cặp `impl` nên phủ cả chuỗi. Gợi ý dòng sổ:
  *“đóng ở ST-332b — hết hạn: siêu trait `A: B: C` kiểm đủ qua từng cặp `impl`, method `C` thấy qua
  `A`, check/run/VM 0/0/0 byte-bằng, chain hở bị VS0403 + acknowledged method”*.
- **Không** sửa comment “một tầng” trong `sieu.rs` từ lát này (không tạo churn code), **không** mở
  nợ mới. Builder **không** tự sửa sổ nợ/DECISIONS (VD-279). Không merge/push, không tag phát hành;
  VD-289 tiếp diễn.
