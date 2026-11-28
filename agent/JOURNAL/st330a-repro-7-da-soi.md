<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-330a — repro-first nợ `#7`: `co_float_sau` không soi bản ghi lồng (`Eq` derives) — **KHÔNG tái lập** (hết hạn: đã soi đệ quy từ ST-316b)

- **Nhánh** `plan/st330a`, worktree `/home/ps/viswt/st330a`, HEAD `2738ac7b`
  (`[ST-00] VD-320: chot Song 18 ... + VD-321 mo Song 19`; nền `main` `5b3ab94f`, `merge-base` = HEAD ⇒ `main` là ancestor).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
  **Không** đổi dòng mã sản phẩm nào, **không** tạo test/không `.rs` cấp 1 mới (R8 giữ **39/40** — gate xác nhận `ok R8 … bị bắt`).
- **Lane**: journal + repro. `crates/vis-types/src/lower/trait_impl/{sinh,kiem}.rs` và
  `crates/vis-types/tests/types_it/trait.rs` **giữ nguyên** (đã có fix + test từ ST-316b, xem §2).
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml`; cargo trên PATH là 1.93.1 nên dùng
  `~/.cargo/bin/cargo` + `RUSTUP_TOOLCHAIN=1.100.0`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/tmp-st330a` (đĩa, không tmpfs), `CARGO_TARGET_DIR` mặc định = `<worktree>/target`.
  Đĩa đầu **24 G**, cuối **17 G** (> ngưỡng dừng 5 G; không đụng ngưỡng dừng).
- **Binary repro**: dựng **trong worktree** bằng `cargo build -p vis-cli --bin vis -j2`,
  `BUILD_EXIT=0` (`/home/ps/vislogs/st330a-build.log`, sha256
  `bfaaa9d4b9e6b74882aff9f1e5105afaee8c74a72fb20d17b680de04b152fcd7`).
  - lúc repro: `target/debug/vis` sha256 `0357521bac62e02675deec65b9d686e7008248bfb9bb604e7863efbd8b823940`
    (ghi tại `/home/ps/vislogs/st330a-repro-binary.sha`);
  - sau `gate --fast` (vis-dev tự đặt `CARGO_PROFILE_DEV_DEBUG=0`, build lại cùng nguồn): sha256
    `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.

## 1. Repro (ca tối thiểu nằm ngoài repo tại `/home/ps/vislogs/st330a-{repro,control}.vis`)

Ca đích (`st330a-repro.vis`, sha256 `2263f6af1c3144fbc6f8786c8dd4c4cc5c5c37ca758291ad52430519228216f1`):
**bản ghi lồng chứa `float`** (`Trong.x`) làm trường của bản ghi `derives Eq` (`Ngoai.t`), rồi dùng
`==`/`!=` giữa hai bản ghi — đúng mô tả `#7`. Đối chứng (`st330a-control.vis`, sha256
`4ab10add5b45d554f4631c6c3030ffbc22233f5cc1d8b3db4cdf6ef43cd657c3`) đổi `x: float` → `x: int`.

Mọi lệnh chạy với `TMPDIR=/home/ps/vislogs/tmp-st330a`; stdout + stderr + exit + sha binary ghi tại
`/home/ps/vislogs/st330a-repro-run.log` (sha256
`98c2f376fb810a9e5d214e3c8b0b5e8d3e3f654a73abf5b8674d9fa72bbac0a6`) và
`/home/ps/vislogs/st330a-repro-control.log` (sha256
`dbecd4a1e4012dda57a3b523f89d38a772f4bdc5f42bb4c948769aa408364a0b`).

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| **đích** (nested `float`) | `vis check` | **1** | `not ok 1 …` / `# VS0403 6:1 derive \`Eq\` không dùng được: trường \`Trong\` (số thực/hàm so sánh không toàn phần — VD-93)` |
| **đích** | `vis run` (interp) | **2** | `st330a-repro.vis:6:1: error VS0403: derive \`Eq\` không dùng được: trường \`Trong\` …` |
| **đích** | `vis run --vm --no-cache` | **2** | **byte-bằng** interp (cùng `VS0403` dòng 6:1, exit 2) |
| **đối chứng** (`int`) | `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 …` |
| **đối chứng** | `vis run` (interp) | **0** | `false` / `true` |
| **đối chứng** | `vis run --vm --no-cache` | **0** | `false` / `true` — **byte-bằng** interp |

**Ổn định sau gate**: lặp lại cả 6 lệnh với binary sau `gate --fast` (sha `b669ebc9…`) cho **kết quả
y hệt** — `/home/ps/vislogs/st330a-repro-postgate.log`, sha256
`3e11eb645cdb757de8e2cdc301a9d4542fdba850bbe4759d87247d1154302850`. Không treo, không panic,
không sửa tệp.

**Kết luận repro**: `co_float_sau` **có soi đệ quy** — bản ghi lồng mang `float` bị từ chối ngay tại
khai báo `derives Eq` (dòng 6) với `VS0403`, cả hai engine **byte-bằng**; đối chứng không-float chạy
sạch `check 0 / run 0 / VM 0` và in `false` / `true` giống hệt. Triệu chứng `#7` **KHÔNG tái lập**;
hành vi **đúng** ("float trong bản ghi lồng bị từ chối"). Không có lệch để vá ⇒ **không sửa mã**,
không cần HOLD (blast radius = 0).

## 2. Bằng chứng độc lập (đọc mã/lịch sử, không sửa)

- `crates/vis-types/src/lower/trait_impl/sinh.rs:309-347` — `co_float_sau` có nhánh `Type::Record(id)`/
  `Type::Enum(id)` tra `tbl.rec`/`tbl.enum_def` rồi đệ quy vào `fields`/`variants`; tập `da_tham`
  chặn kiểu tự quy chiếu (`next: Node?`, `A ⇄ B`) không vòng vô hạn. Comment dòng 309 ghi rõ
  **"ST-316b (`#7`) … bản ghi/enum lồng qua `TypeTable`"**.
- `crates/vis-types/src/lower/trait_impl/kiem.rs:100-120` — `kiem_derives` gọi `co_float_sau` trên
  **mọi** trường của kiểu `derives Eq` ⇒ `VS0403` tĩnh khi có `float`/`Fn` ở bất kỳ độ sâu.
- `crates/vis-types/tests/types_it/trait.rs:304-345` — 5 test khoá hành vi: `derives_eq_ban_ghi_long_float_bao_vs0403`,
  `derives_eq_enum_long_float_bao_vs0403`, `derives_eq_ban_ghi_tu_quy_chieu_khong_lap`,
  `derives_eq_enum_tu_quy_chieu_khong_lap`, `derives_eq_hai_ban_ghi_vong_nhau_khong_lap` — repro §1
  khớp hai test đầu; `gate --fast` chạy xanh cả 5.
- **Nguồn gốc**: commit `da5590e3 [ST-316b] #199 lowering O(N) + #48 is_pub + #7 Eq long + …`
  (merge `940f6ac0`, Sóng 16 / VD-314, 2026-11-27). Nợ `#7` ở `agent/SO-NO.md:94` vẫn ghi `mở`
  ⇒ **stale** (đã sửa từ ST-316b nhưng chưa được đóng bằng văn bản A0). Đây là nợ **hết hạn**, không
  phải feature gap và không phải "đúng thiết kế" (đúng thiết kế là hệ quả của fix đã có).

## 3. Cổng xác nhận (log `/home/ps/vislogs/st330a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro | `BUILD_EXIT=0`, toolchain 1.100.0, jobs=2, TMPDIR đĩa | `bfaaa9d4b9e6b74882aff9f1e5105afaee8c74a72fb20d17b680de04b152fcd7` |
| Repro 3 lệnh (đích) + 3 lệnh (đối chứng) | `VS0403` exit 1/2/2 · `check 0 / run 0 / VM 0`, in `false`/`true` | `98c2f376…` · `dbecd4a1…` |
| Repro lặp với binary sau gate | byte-bằng 6/6 | `3e11eb645cdb757de8e2cdc301a9d4542fdba850bbe4759d87247d1154302850` |
| `./vis-dev gate --fast` | **PASS exit 0**, nextest **3955/3955 (4 skipped)**, `--- clippy: OK`, R1..R10 + self-test + doc-test OK | `91fd5beff42d6567c9813cb79d8a95c2d0cb2c4bf737d44bff980a43bdd2a8f7` |

Clippy **nằm trong** `gate --fast` (`--- clippy: OK` ở dòng 94) — không chạy riêng. **Không chạy
`vis-diff`**: lát này **không đổi dòng mã sản phẩm** (không chạm compiler/runtime/VM), theo điều kiện
cổng VD-289/VD-290; repro chỉ đọc/so sánh hành vi. `git status` sạch, `git diff --stat` rỗng trước
khi commit journal; R8 **39/40**, 0 tệp `.rs` cấp 1 mới, 0 dòng mã sản phẩm đổi.

## 4. Đề xuất Agent 0

- Đóng nợ **`#7` dạng "hết hạn"** trong `agent/SO-NO.md` (`SO-NO.md:94`): căn cứ §1 — bản ghi lồng
  mang `float` bị `VS0403` ở khai báo `derives Eq` (exit 1 check / exit 2 run+VM, byte-bằng), đối
  chứng `int` sạch 0/0/0, ổn định ×2 lượt binary; §2 — fix có từ `da5590e3` (ST-316b/VD-314) kèm
  5 test đã xanh trong gate. Cập nhật dòng 94 thành `đóng ở ST-316b` — **do Agent 0 thực hiện**
  (VD-279: Builder không tự sửa sổ nợ/DECISIONS).
- Không tuyên bố gì về các nợ `derives`/trait khác (`#4`/`#5`/`#6`/`#8`) hay `#145` (cùng nguồn
  ST-316b): lát này chỉ phủ `#7`.
- Không merge/push, không tag phát hành; VD-289 tiếp diễn. Không nợ mới từ lát này.
