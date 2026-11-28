<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-363b — repro-first #9 góc MỚI: `sort_by` lambda 2 đối số **KHÔNG hồi quy** (VD-331/VD-332)

- **Nhánh** `plan/st363b`, worktree `/home/ps/viswt/st363b`, HEAD nền `main` `177da0de`
  (`3d3ee426` = `[ST-00] VD-386/VD-387`, không tạo commit sản phẩm mới). **Không** đụng repo
  chính, **không** merge/push, **không** sửa SPEC / `SO-NO.md` / `DECISIONS.md` / `QUEUE.md`
  (VD-279). **0 dòng mã sản phẩm đổi** — đây là ca kiểm chứng (repro-first), không phải vá lỗi.
- **Góc mới khác các góc đã đo**: `agent/SO-NO.md` nợ #9 có 3 tiểu mục — (a) `sort_by` lambda
  2 đối số (đã fix parity ở ST-335a), (b) map `get_or`/`remove` hardcode `Ty::Str` (`ST-335b`,
  `registry.rs:157-158`, vẫn gap), (c) thứ tự khoá map (đúng SPEC §4.9). Các task repro gần đây
  đo (b)/(c); task này **chỉ đo lại (a)** để kiểm hồi quy sau các thay đổi từ `b43a02e5` →
  `177da0de`. Không tự đóng/mở số nợ; chỉ đề xuất A0.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`,
  `RUSTUP_TOOLCHAIN=1.100.0`), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp-st363b` (đĩa riêng). Đĩa đầu **12 G** → cuối **7,3 G**
  (> ngưỡng dừng 5 G); dừng mọi việc nặng sau gate.

## 1. Build + repro

Binary debug dựng **trong worktree**: `cargo build -p vis-cli --bin vis`, `BUILD_EXIT=0`,
sha256 `9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`
(log `/home/ps/vislogs/st363b-build.log`, sha256
`e5323377076949f03ffae17c43d87b5e5b6df33677194b9a1298d1a0e77a375a`).

Script `/home/ps/vislogs/tmp-st363b/repro/repro.sh` (sha256
`263e0a3f0d20dd5eec1bb35e994011d186d380fc62769b210c89d6b0a2847cb2`); chạy mỗi nguồn `.vis`
trên **interp** (`vis run <file>`) và **VM** (`vis run --vm --no-cache <file>`), so sánh
**exit + stdout + stderr byte-bằng** (`cmp`) kèm sha256 từng luồng. Log:
`/home/ps/vislogs/st363b-repro.log`, sha256
`e6db6713c743d55c02fb4aa5087b9121c537fa33abea24896cd1bd79c0a2eb6e`.

| Ca (nguồn, sha256) | interp | VM `(--vm --no-cache)` | Parity |
|---|---|---|---|
| `a_comparator2.vis` `d7af1e57…` — `list.sort_by([3,1,2], (a,b) => a-b)` | exit **101**, stderr `a_comparator2.vis:3:11: error VS0501: hàm \`<fn>\` cần 2 đối số, được 1`, stdout rỗng | **y hệt** exit/stderr/stdout (sha stderr `52ceeaa6…` cả 2) | **byte-bằng** |
| `b_comparator2_fn.vis` `fb4c3363…` — `list.sort_by([3,1,2], fn(a,b): a-b)` | exit **101**, stderr `b_comparator2_fn.vis:3:11: error VS0501: hàm \`<fn>\` cần 2 đối số, được 1`, stdout rỗng | **y hệt** (sha stderr `d74f80e5…` cả 2) | **byte-bằng** |
| `c_control1.vis` `1217442f…` — `x => x`, khoá `int` (ST-56) | exit **0**, stdout `[1, 2, 3]` (sha `67358ed8…`), stderr rỗng | **y hệt** | **byte-bằng** |
| `d_control1_str.vis` `ee8c0bff…` — `s => s`, khoá `str` | exit **0**, stdout `[a, b, c]` (sha `72c2b4e4…`), stderr rỗng | **y hệt** | **byte-bằng** |

**Kết luận repro**: 4/4 ca byte-bằng; thông điệp arity `VS0501` và **span `3:11`** của
ST-335a vẫn giữ nguyên ở `main` hiện tại. **Không có hồi quy** ở góc `sort_by` lambda 2 đối số.
Kiểm chứng mã: `crates/vis-vm/src/vm/host.rs::call` nhánh `Value::Vm(v)` vẫn tra `fc.nparams`
và trap `VS0501` cùng `span` lời gọi (đúng vá ST-335a); `crates/vis-cli/tests/stdlib_it/sort_by_str.rs::
lambda_hai_doi_so_trap_arity_cung_byte` vẫn xanh trong cổng.

## 2. Cổng (`/home/ps/vislogs/st363b-gate.log`, sha256
`1fd373b0fdae86011e8f6aa43d780b601ecb8b89a0fa11835c51444284fb3289`)

`./vis-dev gate --fast` (cùng env 1.100.0 / jobs=2 / TMPDIR đĩa) ⇒ **PASS exit 0**:
fmt OK, clippy OK, luật R1..R10 OK, DAG 5 tầng (23 crate, 0 cạnh cấm) OK, DAG self-test OK,
toolchain/release OK, self-test 20 case âm OK, doc-examples OK (26 xanh + 5 ngoại lệ đỏ đúng,
12 fixture QD), build OK, `vis explain` OK, báo cáo OK (37 báo cáo/548 hàng QUEUE phủ đủ);
nextest **3965 passed / 4 skipped**, doc-tests OK. **R8 39/40** — không thêm tệp `.rs` cấp 1
nào (xác nhận `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' | wc -l` = 39).
Không chạy `vis-diff` vì **không đụng mã** (theo lệnh task: "KHÔNG diff").

## 3. Phạm vi + đề xuất A0

- Task này **không sửa runtime**, không mở rộng `Ty::Fn`, không đổi opcode/bytecode/cache,
  không bump `PHIEN_BAN`. Blast radius = 0 ⇒ **không HOLD**.
- **Đề xuất A0**: có thể **đóng riêng góc (a)** (`sort_by` lambda 2 đối số) của nợ #9 với căn cứ
  repro 4/4 byte-bằng ở HEAD `177da0de` + gate xanh; **caveat bắt buộc**: nợ #9 **vẫn mở** do
  tiểu mục (b) map `get_or`/`remove` hardcode `Ty::Str` (`ST-335b`, chờ A0 chọn mở rộng
  `Var(1)` hay giữ `str`-only). Tiểu mục (c) thứ tự khoá đã đúng SPEC §4.9. Không tự sửa
  `agent/SO-NO.md` — A0 quyết chốt số nợ theo VD-279.
