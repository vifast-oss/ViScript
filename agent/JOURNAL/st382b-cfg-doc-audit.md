<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-382b — Audit doc-comment intra-doc link trên file cfg(target_os)

- **VD-426 §2** / Builder Agent 2 / worktree `/home/ps/viswt/st382b`, nhánh `plan/st382b`, nền `bb631b8e`.
- **Disjoint**: KHÔNG đụng `vis-host-linux/src/lib.rs` (lane a / ST-382a); KHÔNG merge/push; KHÔNG đụng docs/sổ/QUEUE/`bin/`.

## 1. Việc đã làm

- `grep -rn '#!\[cfg(target_os' .` → **3 file** crate-level; `grep -rn '#\[cfg(target_os' .` → item-level ở **9 file** khác.
- `grep -rnF '[`' . --include='*.rs'` → liệt kê mọi intra-doc link dạng backtick; đối chiếu từng link với vùng cfg của file.
- Bảng đầy đủ (12 dòng: file / cfg / link / có bị loại trên Darwin-MINGW / kết luận): `/home/ps/vislogs/st382b-cfg-doc-audit.log`.

## 2. Kết quả audit

| Kết luận | Số |
|---|---|
| File khớp **đúng** mẫu lỗi VD-425 | **1** — `vis-host-linux/src/lib.rs` (5 link crate-root) |
| Thuộc lane b / cần tự sửa | **0** |
| An toàn (link không tồn tại, hoặc đích không bị cfg loại, hoặc cả crate bị gated nên doc không phát sinh) | 11 |

Ca duy nhất là `vis-host-linux/src/lib.rs`: doc `//!` crate-root dùng `[`Probe::Co`]`, `[`Probe::Khong`]`, `[`Probe::KhongRo`]`, `[`probe`]`, `[`sandbox`]`; crate `#![cfg(target_os="linux")]` ⇒ item bị loại trên Darwin/MINGW, `-D warnings` (ST-379a) biến thành lỗi. **Đây là ca lane a (ST-382a) — KHÔNG đụng.**

`vis-host-linux/tests/landlock.rs` có `[`ap`]` ở item doc nhưng cả test crate bị gated out trên nền khác ⇒ không phát sinh doc ⇒ an toàn. `ngoai.rs` có `[`DuongDanHandle`]` nhưng item định nghĩa vô điều kiện ở `vis-core/src/host/fs.rs:22` ⇒ an toàn. 10 file còn lại chỉ dùng backtick thường, không phải intra-doc link.

## 3. Quyết định / đề xuất A0

- **Không tự sửa** (0 ca bounded trong lane b). Không thêm `#![allow(...)]` (bị cấm). Không đổi API.
- Giữ phân vai VD-426: ST-382a sửa 5 link trong `vis-host-linux/src/lib.rs`; lane b chỉ audit; re-verify 3-OS do lane c; cập nhật Go/No-Go do lane d.
- Không mở debt/sổ/QUEUE mới; không chốt nợ.

## 4. Cổng

- `./vis-dev gate --fast` — log `/home/ps/vislogs/st382b-gate-fast.log`; TMPDIR riêng, `CARGO_BUILD_JOBS=2`, toolchain `1.100.0` (`PATH=~/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`).
- Kết quả: **PASS**, `GATE_EXIT=0`, **3989/3989 passed, 4 skipped** (đúng baseline). Các mốc: `vis-dev: chọn cargo … (1.100.0)`, `--- rustdoc: OK`, `--- luật R1..R10: OK`, `--- L0 test: OK`, `vis-dev gate --fast: PASS`.
- sha256 gate log: `d71e3826612bf5509deac32744f5b748b08eaa42a5cd60418440a933b1e0548b` (`/home/ps/vislogs/st382b-gate-fast.log.sha`).
- Không chạy `vis-diff` (lane b không sửa code/runtime/compiler — docs-only audit).

## 5. Bằng chứng

- Audit log: `/home/ps/vislogs/st382b-cfg-doc-audit.log` — sha256 `1974929b5aee6c098882a4a09b50e279c7dd67040ad40404ee319ff24109804f`.
- Gate log + sha: `/home/ps/vislogs/st382b-gate-fast.log`, `/home/ps/vislogs/st382b-gate-fast.log.sha`.
- Disk: 17G available (>5G) — không dừng.
