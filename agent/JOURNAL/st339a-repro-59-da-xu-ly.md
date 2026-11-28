<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-339a — Repro-first `#59`: lệnh ngoài chạy tuần tự là **đúng thiết kế có chủ đích** ⇒ **không tái lập lỗi**

- **Nhánh** `plan/st339a`, worktree `/home/ps/viswt/st339a`, HEAD `243f52a658fc5366c52a87fe375c7caaf4c34844` (nền `main` `8b536174`). Cây sạch trước/sau. **Không** đụng repo chính, **không** merge/push.
- **Lane**: journal này + `/home/ps/vislogs/st339a-*.log` (ngoài repo, R7). **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#59` nguyên trạng để A0 đóng), **không** cập nhật QUEUE.

## 1. Repro (binary debug trong worktree)

Build: `cargo build -p vis-cli --bin vis -j2 --offline` → `BUILD_EXIT=0` (log `/home/ps/vislogs/st339a-build.log`). Binary `/home/ps/vislogs/st339a-target/debug/vis`, sha256
**`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`**.

Môi trường: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`, `cargo 1.100.0 (3acc79c0c)`); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st339a-tmp` (**đĩa**, không phải tmpfs `/tmp`), `CARGO_TARGET_DIR=/home/ps/vislogs/st339a-target`. Đĩa đầu/cuối **15 G → 14 G** (> ngưỡng dừng 5 G).

**Ca tối thiểu** — script ngoài repo `/home/ps/vislogs/st339a-work/` (R7):

- `seq2.vish`: hai lệnh ngoài độc lập `sleep 0.5` × 2 (tuần tự ⇒ ~1,0 s; song song ⇒ ~0,5 s).
- `bg.vish`: cố spawn lệnh ngoài chạy nền `sleep 0.5 &` × 2 rồi tiếp tục.
- `drive.py`: đo `time.monotonic()` 3 lần/mỗi đường, ghi stdout/stderr/exit.

| Script | Đường | wall (3 lần) | exit | stdout / stderr | Kết luận |
|---|---|---|---|---|---|
| `seq2.vish` | interp | 1,025 / 1,035 / 1,037 s | 0 | `[]\n[]\n` / rỗng | **TUẦN TỰ** |
| `seq2.vish` | VM (`--vm --no-cache`) | 1,034 / 1,025 / 1,025 s | 0 | `[]\n[]\n` / rỗng | **TUẦN TỰ** |
| `bg.vish` | interp | ~0,005 s | 2 | rỗng / `VS0605: chạy nền \`&\` chưa hỗ trợ (chưa có tiến trình)` ×2 | **KHÔNG CÓ API NỀN** |
| `bg.vish` | VM | ~0,006 s | 2 | rỗng / `VS0605` ×2 | **KHÔNG CÓ API NỀN** |

Tổng hợp (sha binary + stdout/stderr/exit/timing + phân tích): `/home/ps/vislogs/st339a-repro-final.log`; raw: `/home/ps/vislogs/st339a-repro-raw.log`.

**Hai lệnh ngoài mất ~1,0 s ở cả hai đường** (không phải ~0,5 s) ⇒ chạy tuần tự. `&` bị chặn `VS0605` ở cả hai đường ⇒ ngôn ngữ không có API spawn process song song/async. interp ≡ VM **byte-bằng** (stdout `[]\n[]\n`, exit 0, stderr rỗng) — không có lệch.

## 2. Kết luận: **đúng thiết kế có chủ đích — KHÔNG tái lập lỗi**

`#59` (`SO-NO.md:146`, nguồn `R14 §5`, còn `mở`) mô tả **đúng trạng thái thiết kế hiện tại**, không phải bug scheduler mới. Năm nguồn độc lập khớp phép đo:

1. **`docs/SPEC.md:642`**: *"Không work-stealing; không song song mặc định; async vẫn một luồng logic."* — vế "async vẫn một luồng logic" là thiết kế được ghi trong SPEC, không phải thiếu sót.
2. **`crates/vis-host-native/src/ngoai.rs`** (đầu tệp): *"cap đồng thời = 1 (VS0/VS1 chưa có job)"*; `chay_raw` dùng `std::process::Command` + `wait_with_output()` **đồng bộ**, từng lệnh một.
3. **`crates/vis-cli/src/cli/run_cmd.rs:391-399,476+`**: `.vish` truyền **cùng một runner `Ngoai`** cho cả interp lẫn VM (ST-89) — hai đường cùng cơ chế, không có đường song song riêng cho VM (giải thích byte-equal ở §1).
4. **`crates/vis-diag/src/books.rs:376-377`**: `VS0605` = *"chạy nền `&` chưa hỗ trợ"* — giới hạn đã được **đánh mục mã chẩn đoán** (tracked), không phải lỗi ngẫu nhiên; (ST-50/R9) mã này có chủ đích cho "tính năng chưa hỗ trợ".
5. **`agent/SO-NO.md:310` (`#12`)**: *"VD-123: async song song thật + GC là dự án VS3 có tài liệu thiết kế riêng"* — song song thật đã được điều độ sang VS3, không phải nợ cần vá scheduler ở dòng hiện tại.

**Blast radius = 0** (không đổi mã, không đụng sổ nợ) ⇒ **không** vào diện DỪNG HOLD, **không** có gap scheduler cần A0 vá gấp.

**Đề xuất A0**: đóng `#59` dạng **"hết hạn / đúng thiết kế (hiện tại)"** — căn cứ repro §1 + năm nguồn trên; gợi ý sửa dòng `SO-NO.md:146` thành: *"…đúng thiết kế/hết hạn — SPEC §5.2 'async vẫn một luồng logic'; `Ngoai::chay` đồng bộ, cap đồng thời = 1; `&` ⇒ VS0605 (tracked); interp≡VM byte-bằng (ST-339a repro 1,03 s ×2, không có ~0,5 s); song song process thật điều độ VS3 theo VD-123 (#12). Không tuyên bố đã có song song process."* Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng (dù QUEUE ST-339a cho phép docs-only đóng).

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đổi scheduler/host `Ngoai`, **không** đụng `agent/SO-NO.md`, **không** cập nhật QUEUE, **không** merge/push.
- **Không diff `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz dài, không lặp 3× full gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T16:54:58Z) | `/home/ps/vislogs/st339a-gate-20261128T165458Z.log`, sha256 `b25f9d5249a182058da46cc6f817f774d4402f7b284f7f4c72bc9c197d245a1e` |
| L0 nextest | **3956/3956 passed, 4 skipped** (74,9 s, 0 failed) | dòng `Summary` của log gate |
| R8 | **39/40** (0 binary cấp 1 mới; `vis-cli/tests` cấp 1 = **8** ≤ 15) | `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |

Lần chạy gate đầu (`/home/ps/vislogs/st339a-gate-20261128T165303Z.log`) **FAIL** ở *self-test case âm* (`doc-examples: khối đỏ ngoài allowlist bị bắt nhưng sai lý do`) do file tạm `tmp.ncgS5Jmzv8/out` bị mất — lỗi môi trường tạm thời trên `TMPDIR` đĩa, **không dính mã** (repo sạch, 0 tệp mã đổi). Chạy lại với `TMPDIR` mới `/home/ps/vislogs/st339a-tmp2` ⇒ **PASS**. Không có thay đổi mã giữa hai lần.

Môi trường cổng: `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR` đĩa. Đĩa đầu/cuối **15 G → 14 G** (> ngưỡng dừng 5 G).
