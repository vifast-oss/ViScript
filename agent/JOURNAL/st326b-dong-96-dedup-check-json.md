<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-326b — repro-first `#96`: `check --json` nhiều đối số lặp module — **tái lập, đã đóng**

- **Ngày**: 2026-11-28 · **Vai**: Builder (Agent 2) · **Nhánh** `plan/st326b`,
  worktree `/home/ps/viswt/st326b`, nền `main` @ `7194bbb6`.
- **Không** đụng repo chính, **không** merge/push (VD-279). Không sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md` (việc của A0/Gatekeeper).
- **Lane (đúng đề bài)**: `crates/vis-cli/src/cli/check.rs` (`run_check_json`/`xuat_check_json`)
  + `crates/vis-cli/tests/cli_it/json_ra.rs` (đã khai `#[path]` trong `cli_it.rs` ⇒ **không** tạo
  tệp `.rs` cấp 1 mới, R8 giữ **39/40**). **Không** đụng parser/tyck/runtime.
- **Môi trường**: toolchain **1.100.0** (`/home/ps/.cargo/bin` trên PATH, khớp `rust-toolchain.toml`),
  `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st326b-tmp` (đĩa). Đĩa đầu **28 G**, cuối **18 G**
  (≫ ngưỡng dừng 5 G). Log `/home/ps/vislogs/st326b-*.log`, repro `/home/ps/vislogs/st326b-repro/`.

## 1. Repro TRƯỚC (bước 1 — bắt buộc)

Dựng binary trong worktree: `cargo build -p vis-cli --bin vis` ⇒ rc 0,
sha256 `90535dedf1c703afb071127bae4bb563565bc22eb243528394cc14735b1967f1`
(`binary-sha256-before.txt`).

Ba tệp ngoài repo, cùng thư mục `/home/ps/vislogs/st326b-repro/`:

```vis
# common.vis
pub fn f() -> int:
    1
# a.vis
use ./common
print(f())
# b.vis
use ./common
print(f())
```

`vis check --json a.vis b.vis` ⇒ **exit 0**, stderr rỗng, stdout (`repro-before.stdout`,
sha256 `12cdf66b…d95edcd`):

```json
{"ok":true,"files":[{"file":"a.vis","diagnostics":[]},{"file":"common.vis","diagnostics":[]},{"file":"b.vis","diagnostics":[]},{"file":"common.vis","diagnostics":[]}]}
```

`python3` đọc độc lập: `n_files=4`, `files=['a.vis','common.vis','b.vis','common.vis']`
⇒ **`common.vis` lặp 2 lần — #96 TÁI LẬP**.

Ca có chẩn đoán trong module chung (`return "s"`): exit **1**, 4 mục, `common.vis` xuất hiện
**hai** lần, mỗi lần 1× `VS0412` (`repro-before-loi.stdout`, sha `4c64428b…f4791a2e94`).
TAP (không `--json`) vẫn đúng **2** dòng `not ok`, exit 1 — không đụng đường này.

## 2. Nguyên nhân & sửa

`run_check_json` tạo một `KetQuaCheck` **cho mỗi đối số**; mỗi kết quả đều đã chứa toàn bộ cây module
nạp được (`files` = chính + module theo `use`). `xuat_check_json` nối **toàn bộ** `kq.files` của
mọi kết quả ⇒ module dùng chung bị lặp theo số đối số.

Sửa trong `xuat_check_json`: dedup `files` theo `rel` bằng `BTreeSet`, giữ **lần gặp đầu**
(thứ tự đối số rồi thứ tự nạp); mỗi mục giữ cùng `KetQuaCheck` đã giới thiệu `rel` đó để lọc
chẩn đoán bằng logic cũ (`phu == rel` hoặc `phu == ""` và `rel` là tệp chính). Hệ quả:
- chẩn đoán vẫn gán đúng `phu`, **không nhân đôi** (mỗi tệp một bộ chẩn đoán);
- `diagnostics` giữ thứ tự phát hiện;
- `ok` vẫn tính trên **mọi** kết quả (Độ lập với dedup) ⇒ exit **0/1/2 không đổi**;
- TAP (`run_check`) và `--stdin` không đổi (cùng dùng `xuat_check_json`, một kết quả ⇒ dedup no-op).

## 3. Repro SAU (bước 2)

Binary dựng lại: sha256 `fd114031c436e6d435141ef968f99893a1036cb6870c9ac173c3d8194563e298`
(`binary-sha256-after.txt`). Cùng lệnh/input:

| Ca | Trước | Sau |
|---|---|---|
| sạch | 4 mục, `common.vis` ×2, exit 0 | **3 mục** `a.vis, common.vis, b.vis`, exit **0** (`repro-after.stdout`, sha `23124260…3c72ac0`) |
| lỗi trong `common` | 4 mục, `common.vis` ×2 (mỗi mục 1 `VS0412`), exit 1 | **3 mục**, `common.vis` **1** chẩn đoán `VS0412` đúng `phu`, exit **1** (`repro-after-loi.stdout`, sha `3977f312…6345f92`) |
| TAP 2 đối số | 2 dòng `not ok`, exit 1 | byte y hệt, exit 1 |

Stdout vẫn **một dòng JSON**, stderr rỗng.

## 4. Test mới (`cli_it/json_ra.rs`, +3 ca, 527 tổng binary)

- `check_json_dedup_module_dung_chung` — sạch: đúng 3 mục + thứ tự `a/common/b`, exit 0.
- `check_json_dedup_giu_chan_doan_phu` — lỗi: `common.vis` đúng 1 `VS0412`, `a`/`b` rỗng, exit 1.
- `check_json_dedup_tap_khong_doi` — TAP 2 đối số byte y hệt, exit 1.

## 5. Cổng (log `/home/ps/vislogs/st326b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| `cargo fmt --all -- --check` | **exit 0** | `1a670175…d64f8a` |
| `cargo test -p vis-cli --test cli_it` | **527 passed / 0 failed** | `e8956715…a67595` |
| `./vis-dev gate --fast` | **exit 0 PASS** — nextest **3955 passed (2 slow), 4 skipped**; `check` + `clippy` + `R1..R10` + `vis-dag-check` + `report-check` (37 báo cáo / 400 hàng QUEUE) OK; doc-tests OK | `ce0b86b0…81fa3e` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0**, 0 warning | `f24bfb20…80ed20` |

**Không chạy `vis-diff`** (CLI-only, 0 byte parser/tyck/runtime/VM đổi). Nền Sóng 14 có
**3952** test; +3 ca mới ⇒ **3955** — khớp.

## 6. Kết luận

`#96` tái lập và đóng ở lát này: `files` dedup theo `rel`, `phu` và exit giữ nguyên.
Commit `[ST-326b] dong #96: dedup check --json files` gồm 2 tệp lane + journal này.
Chờ Gatekeeper/Agent 0 audit & cập nhật sổ `SO-NO.md` (`#96 mở → đóng`); **không** merge/push.
