<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-329b — repro-first nợ `#45`: `assert đk, "msg"` — **KHÔNG tái lập** (đã hỗ trợ từ R20a/ST-195)

- **Nhánh** `plan/st329b`, worktree `/home/ps/viswt/st329b`, HEAD `7effc58a75cef7863c5bb79f48bd9506df3715a5`.
  Nền `main` `5ce5738b674d09f85ffea95b02944c56c7ad0c20` (`merge-base` = HEAD ⇒ `main` là ancestor).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` (VD-279).
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml`; cargo trên PATH là 1.93.1 nên dùng
  `~/.cargo/bin/cargo` + `RUSTUP_TOOLCHAIN=1.100.0`), `CARGO_BUILD_JOBS=2`,
  `TMPDIR=/home/ps/vislogs/tmp` (đĩa, không tmpfs), `CARGO_TARGET_DIR` mặc định = `<worktree>/target`.
  Đĩa đầu **25 G**, cuối **18 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis -j2`, exit 0),
  `/home/ps/viswt/st329b/target/debug/vis`.
  - lúc repro: sha256 `56bd07f646a0469f33036099f3fe1502dbc6674aef2082c5925552ca7a3529f0`;
  - sau `gate --fast` (vis-dev tự đặt `CARGO_PROFILE_DEV_DEBUG=0`, build lại cùng nguồn): sha256
    `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85`.
- **Ca tối thiểu** nằm **ngoài repo**: `/home/ps/vislogs/st329b-case.vis`, sha256
  `96bce3370b40905d0633f063e99b92b19e5b1fc61d4c0fa723227f61c80901e5`:

```vis
# ST-329b repro #45: assert thong diep
fn main():
    assert false, "thong bao"
```

## 1. Repro (bốn lệnh theo lệnh giao) — triệu chứng **KHÔNG** tái lập

Log đầy đủ stdout/stderr/exit + sha binary: `/home/ps/vislogs/st329b-repro-summary.log`
(sha256 `196bd53070bf0ac7942969c150caa2ce729b1ff6e353f3dfa5bc5c6f38d5cf62`), các log thành phần
`/home/ps/vislogs/st329b-repro-{check,check-json,run,run-vm}.log`.

| Lệnh | Exit | stdout / stderr |
|---|---|---|
| `vis check` | **0** | `TAP version 13 / 1..1 / ok 1 - st329b-case.vis`; stderr rỗng |
| `vis check --json` | **0** | `{"ok":true,"files":[{"file":"…","diagnostics":[]}]}`; stderr rỗng |
| `vis run` (interp) | **101** | `…:3:5: error VS0501: assert thất bại: thong bao`; stderr rỗng |
| `vis run --vm --no-cache` | **101** | `…:3:5: error VS0501: assert thất bại: thong bao` — **byte-bằng** interp |

### Biến thể (log `/home/ps/vislogs/st329b-repro-variants.log`, sha256
`91439239f3f049e86612d1f5d1de7fcf7037ef2bc076eb7fa7604bfc07520b73`)

| Ca | `run` | Đọc |
|---|---|---|
| `assert true, "ok-msg"` + `print("x")` | 0, in `x` | đối số thứ hai được parse, không gây lỗi |
| `assert false` (không msg) | 101, `VS0501: assert thất bại` | không có thông điệp ⇒ khác ca có msg |

**Kết luận repro**: nợ `#45` (gốc ST-83 / `R13 §5`) mô tả "`assert` câu lệnh chỉ một biểu thức,
chưa `assert đk, \"msg\"`". Trên nền này cú pháp **đã chạy được**: parser nhận dấu `,` + chuỗi
(**không** có `VS0201`), `check`/`check-json` sạch, và **cả hai engine** in thông điệp người dùng
`thong bao` trong `VS0501` với exit **101** ổn định ⇒ **không tái lập**. Đây là nợ đã hết hạn,
**không phải feature gap**: không cần thêm cú pháp, không đụng parser/tyck/SPEC.

## 2. Bằng chứng độc lập (đọc mã/tài liệu, không sửa)

Năng lực này có từ **R20a / ST-195 (VD-178)** (`agent/QUEUE.md:466`, `journal-pre-v040/2026-11-18.md:543`):
- `test/sem/loi/assert-thong-diep.vis` — `assert 1 + 1 == 2, "toán sai"` với ghi chú
  *"R20a (VD-178): `assert cond, "thông điệp"` — đối số thứ hai tuỳ chọn"*;
- `CHEAT-SHEET-ViScript.md:78` — `[ĐÃ CÓ] assert cond, "msg"` (R20a, 1–2 đối số);
- `docs/SPEC.md:273` — "`assert` nhận 1–2 biểu thức; `assert cond, \"msg\"`";

## 3. Gate xác nhận (không đổi mã)

`./vis-dev gate --fast` với `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/tmp` ⇒ **GATE_EXIT=0**,
**3955 tests run / 3955 passed / 4 skipped**, mọi doc-test `ok`, `check` (fmt/clippy/R1..R10/DAG)
sạch. Log `/home/ps/vislogs/st329b-gate-fast.log`, sha256
`fdd0168d55869b87236f1f27e2d420b04e0ebbe1b425fa49e707f067cf65fff4`.
`git status` sạch, `git diff --stat` rỗng ⇒ **không có thay đổi mã**, không chạy `vis-diff` (không cần).

## 4. Đề xuất Agent 0

Đóng nợ `#45` dạng **"hết hạn"** (tương tự `#3`/`#14`/`#20` đã chốt ở `VD-318`), cập nhật dòng
132 `agent/SO-NO.md` thành `đóng ở ST-195/R20a` — **do Agent 0 thực hiện** (VD-279: Builder không
tự sửa sổ nợ/DECISIONS). Giữ nguyên các nợ liên quan chưa giải quyết: `#46` (tên `assert` nhập
nhằng) và phần "chưa đếm/nhãn" của `#45` nếu A0 muốn tách riêng.
