<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-328a — repro-first nợ `#14`: `p.x += 1` — **KHÔNG tái lập** (đã đúng thiết kế từ VD-268)

- **Nhánh** `plan/st328a`, worktree `/home/ps/viswt/st328a`, HEAD `e834dd88`
  (`[ST-00] VD-316`, gần nhất trước `main` `9ee4e781` = `[ST-00] QUEUE ST-328a..d`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` (VD-279).
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml`; cargo trên PATH là 1.93.1 nên
  dùng `~/.cargo/bin/cargo`), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/tmp/st328a` (đĩa, không tmpfs). Đĩa đầu **25 G**, cuối **17 G**
  (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`, exit 0),
  `/home/ps/viswt/st328a/target/debug/vis`.
  - lúc repro: sha256 `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`;
  - sau `gate --fast`/clippy (cùng nguồn, build lại): sha256
    `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.
- **Ca tối thiểu** nằm **ngoài repo**: `/home/ps/vislogs/st328a-repro-cases/p-xy.vis`, sha256
  `1a345ffbf8cf4930756dbb8fc9e13a6f5ce1da81342f77f0f09a03a59bde494b`:

```vis
# SPDX-License-Identifier: MIT OR Apache-2.0
type P:
    x: int

fn main():
    var p: P = {x: 1}
    p.x += 1
    print(p.x)
```

## 1. Repro (bốn lệnh theo lệnh giao) — triệu chứng **KHÔNG** tái lập

Log đầy đủ stdout/stderr/exit + sha binary: `/home/ps/vislogs/st328a-repro-20261128T134927Z.log`
(sha256 `c94f9c4f0b197224e5f438fdc25c094aee52c5a942984e004e55a8f2599790b9`).

| Lệnh | Exit | stdout / stderr |
|---|---|---|
| `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 - p-xy.vis`; stderr rỗng |
| `vis check --json` | **0** | `{"ok":true,"files":[{"file":"p-xy.vis","diagnostics":[]}]}`; stderr rỗng |
| `vis run` (interp) | **0** | `2`; stderr rỗng |
| `vis run --vm --no-cache` | **0** | `2` — **byte-bằng** interp; stderr rỗng |

**Kết luận repro**: nợ `#14` mô tả "`p.x += 1` là lỗi cú pháp `VS0201` (front end chặn trước
tyck)". Trên nền này `p.x += 1` **chạy được**: `check` xanh, không một chẩn đoán nào (kể cả JSON),
hai engine cùng in `2`, exit 0 ổn định ở cả bốn lệnh. **Không có `VS0201`**, không có `tyck` chặn,
không có bất nhất check/run ⇒ **không tái lập**, không sửa mã (theo mục 2 của lệnh giao).

### Biến thể ngữ cảnh (log `/home/ps/vislogs/st328a-repro-variants.log`, sha256
`095c35dcb782fe576cafca2c1e004f509e60a6ce345a0b78b8bc3df7f6650de0`)

| Ca | `check` | `run` | Đọc |
|---|---|---|---|
| `p-xy.vis` (`fn main()`, `var`) | 0 | 0, in `2` | ca tối thiểu — đúng |
| `p-xy-top.vis` (kịch bản cấp tệp, `var`) | 0 | 0, in `2` | vùng lvalue một tầng cũng xanh |
| `p-xy-let.vis` (`let p` thay `var`) | 1 | 2 | `VS0412 6:5 bản ghi là bất biến` — **đúng** kỳ vọng, check/run cùng chẩn đoán, **không** phải `VS0201` |
| `p-xy.vish` (chế độ lệnh) | 1 | 2 | `VS0201 3:12 mong tham số, thật '{'` — lỗi nằm ở **literal bản ghi `{`** của khai báo `var p: P = …`, **không** nằm ở `p.x += 1`; là giới hạn cú pháp chế độ `.vish`, ngoài phạm vi `#14` |

## 2. Giải thích ngắn (đọc mã, không sửa)

- Nợ `#14` gốc từ `R11 §5 + R12 §5` (trước Sóng 26) mô tả gán ghép trên *đường* field bị front end
  từ chối. Hành vi đó **đã được thay thế** bởi **VD-268** — merge `2b187493` *"gan long interp+VM
  (var.field/index, += la, COW)"* (cùng dãy `1d6802db`/`7b2727cd`/`4f3e17dc`): parser nhận `+=`
  sau đường lvalue, tyck kiểm như `n + 2`, runtime ghi lá (COW), **interp và VM cùng đường**.
- Hồi quy đã có trong aggregator có sẵn, **không cần thêm test**:
  `crates/vis-cli/tests/lang_it/vd268_nestassign.rs::ghep_mot_tang_tren_truong_va_phan_tu` khẳng
  định `p.x += 1` và `xs[1] += 1` in `2\n[1, 7]\n` trên **hai engine**; ca
  `ghep_long_tren_so_nguyen` (`q.p.n += 2` ⇒ `42`) phủ đường sâu hơn. `gate --fast` chạy xanh cả
  hai ca. R8 giữ **39/40** — **không** tạo tệp `.rs` cấp 1 mới, không dòng mã sản phẩm nào bị đụng.
- "Đúng thiết kế" ở đây nghĩa là **hành vi hiện tại là thiết kế đã hỗ trợ** (VD-268), **không** phải
  "`VS0201` chặn là đúng thiết kế" như văn phạm cũ của nợ — xin A0 đọc đúng chi tiết này khi chốt sổ.

## 3. Cổng xác nhận

| Cổng | Kết quả | sha256 log |
|---|---|---|
| Repro 4 lệnh (§1) | `0/0/0/0`, interp≡VM byte-bằng, 0 chẩn đoán | `c94f9c4f0b197224e5f438fdc25c094aee52c5a942984e004e55a8f2599790b9` |
| Biến thể ngữ cảnh | `var` xanh; `let` → `VS0412` check 1/run 2; `.vish` `VS0201` tại `{` | `095c35dcb782fe576cafca2c1e004f509e60a6ce345a0b78b8bc3df7f6650de0` |
| `./vis-dev gate --fast` | **PASS exit 0** — nextest **3955 passed / 4 skipped**, fmt/clippy/R1..R10/DAG/toolchain/release/doc-examples/readme/self-test/L0 OK | `e98f407075e54b7eb75b647cc824c2204611bb1017be9a9882de418164d36362` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **exit 0, `lech=0`** (`tong=100000`, `chay=94425`, `loi_tinh=5575`, seed `3523158054`) | `cace0405b5fc3e7c2f33346f11d29e4640249ed7ead8115d743f64cac4d97c39` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0** | `9ae36bb22d8f0f810a77044760863f70b81405396a32cce477ec08eecd4e6d59` |

Chạy diff dù không đổi mã để khớp tiền lệ `ST-327b` (cùng dạng repro-first "không tái lập") và vì
ca repro chạm trực tiếp đường compiler/runtime/VM. `gate --fast` đã gồm clippy; chạy riêng thêm để
đúng lệnh giao. Blast radius: **0 dòng sản phẩm**, 0 test mới, 0 cờ mới; R8 **39/40**, 0 tệp > 1.000.

## 4. Đề xuất Agent 0

- Đóng **`#14`** trong `agent/SO-NO.md` (Builder **không** tự sửa sổ) với căn cứ §1–§3: triệu chứng
  "`VS0201` chặn trước tyck" **không còn tái lập** — `p.x += 1` là tính năng được hỗ trợ từ
  **VD-268** (`2b187493`), có hồi quy trong `vd268_nestassign.rs`, `check` xanh, `run` interp≡VM
  byte-bằng, exit 0 ổn định. Đóng dạng **"đã hết hạn / không tái lập (VD-268)"**, **không** viết
  "VS0201 chặn là đúng thiết kế" (đó là văn phạm của nợ cũ, không còn đúng trên nền hiện tại).
- **Không** mở nợ mới từ lát này. Biến thể `p-xy.vish` (VS0201 tại `{`) là giới hạn khai báo bản ghi
  trong chế độ lệnh, độc lập với `+=` — nếu A0 muốn chốt riêng, cấp số riêng, không gộp vào `#14`.
- Không merge/push, không tag phát hành, `ST-309` giữ `BLOCKED`; **VD-289** tiếp diễn (không soak,
  không fuzz dài).
