<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-358a — Repro-first `#101`: `lower/cmd.rs` 1060 / `parse/cmd.rs` 1007 vs mục tiêu ≤1000 — **đã tách xong từ ST-318c/ST-318f**, R1 OK, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st358a`, worktree `/home/ps/viswt/st358a`, HEAD
  `f1411e3adac7b0df4f004375af01e0e5fa875dd5` (`[ST-00] VD-376: chot Song 46 (dong #100/#102,
  #23 giu mo, so 11/184) + VD-377 mo Song 47`). Nền giao `main`
  `0027b0a110128706a53255a1f789262659cfaa36` (`[ST-00] QUEUE: them 4 hang ST-358a..d (VD-377)`):
  commit đó là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit QUEUE docs-only,
  `git log main..HEAD` rỗng, `git merge-base main HEAD` = HEAD, `git diff --stat main...HEAD` rỗng)
  ⇒ **0 dòng mã sản phẩm** trên nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st358a-repro-20261128T213618Z.log` (sha256
  `77fbe2e29d853bf19a489b24699a54ffcdab320ec4ca40d05a0194b0734aa723`),
  `/home/ps/vislogs/st358a-gate-20261128T213651Z.log` (sha256
  `31d8cd7ec7ed88b155375801d09c598d06eb3a9bde585ad547bacc00679fb002`).
  `TMPDIR` đĩa riêng (không tmpfs) `/home/ps/vistmp/st358a/gate-tmp`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **0 test mới**, **không** chạy
  `vis-diff` (không đổi mã — theo lệnh), **không** đụng `agent/SO-NO.md` (`#101` giữ nguyên
  `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ `/home/ps/.cargo/bin`
  với `RUSTUP_TOOLCHAIN=1.100.0` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vistmp/st358a/gate-tmp`.
  Đĩa **14 G → 8,9 G** sau gate (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro đo số dòng (không build nặng, `wc -l`/`grep` trên tệp nguồn)

Nguồn nợ `agent/SO-NO.md:188` (`#101`, R22 §5) — R22 §5 (báo cáo cũ, dòng 96/97): "`lower/cmd.rs`
**1060** — dưới luật R1 1500 nhưng trên mục tiêu nội bộ ≤1000; `parse/cmd.rs` **1007** cũng vậy;
cần task tách riêng nếu muốn ≤1000 toàn cục." Đo hiện trạng tại worktree:

| Đối tượng | Số đo được | Ngưỡng R1 (≤1500) | Mục tiêu nội bộ (≤1000) | Kết luận |
|---|---|---|---|---|
| `vis-types/src/lower/cmd/` — tệp lớn nhất `stage.rs` | **680** dòng (`ha_stage` **669**) | đạt | đạt | không còn 1060; 7 tệp, max 680 |
| `vis-syntax/src/parse/cmd/` — tệp lớn nhất `file.rs` | **217** dòng | đạt | đạt | không còn 1007; 9 tệp, max 217 |
| Tệp đơn `lower/cmd.rs` / `parse/cmd.rs` cũ | **đã không tồn tại** (`ls` báo `No such file`) | — | — | cả hai nay là thư mục |
| Tệp sản phẩm `.rs` lớn nhất toàn workspace (`crates/*/src`) | **958** (`vis-vm/src/vm_frame.rs`), kế `949` (`codegen/than.rs`), `906` (`frame/expr.rs`) | đạt | **đạt** | 0 tệp nguồn > 1000 |
| Tệp `.rs` > 1000 toàn workspace | chỉ có **test** (`async_api_it/st317b_worker_orchestrate.rs` 1436, `types_it/stdlib_ty.rs` 1275, …) | — | — | nằm ngoài phạm vi `#101` (vốn chỉ nêu 2 tệp nguồn) |

Chi tiết 7 tệp `lower/cmd/`: `mod.rs` 37, `complete.rs` 59, `args.rs` 120, `hop.rs` 213,
`doc.rs` 240, `text.rs` 278, `stage.rs` **680** (tổng 1627 dòng — **tổng sau tách**, không phải 1 tệp).
Chi tiết 9 tệp `parse/cmd/`: `mod.rs` 39, `lenh_let.rs` 71, `closure.rs` 89, `tu.rs` 95,
`nhom.rs` 96, `stage.rs` 143, `dong.rs` 155, `phan_loai.rs` 200, `file.rs` **217** (tổng 1105).

Bằng chứng lịch sử trong chính mã nguồn:

- `lower/cmd/mod.rs:6-7` ghi rõ: *"**ST-318c** — tách tệp theo trách nhiệm (0 đổi hành vi/API):
  `text`, `stage` (`ha_stage`), `complete`, `args`, `doc`/`hop` (đã tách từ ST-106)."*
  `lower/cmd/stage.rs:2`, `args.rs:2-3`, `complete.rs:2`, `text.rs:2` đều mang mốc `ST-318c`.
  `ha_stage` giờ nằm ở `lower/cmd/stage.rs:12` trong tệp 680 dòng (số **669/782** trong
  `#91`/R19 là lịch sử ST-106, đã đóng ở ST-356a).
- `parse/cmd/mod.rs:22` ghi rõ: *"**ST-318f** — tách **nguyên văn** theo nhóm (R1 mềm):
  `phan_loai` (luật let/khai), …"*; 8 tệp con (`closure/dong/file/lenh_let/nhom/phan_loai/stage/tu`)
  đều mang dòng `//! **ST-318f** — tách nguyên văn khỏi `parse/cmd.rs` … chỉ đổi vị trí`.

Repro stdout đầy đủ: `/home/ps/vislogs/st358a-repro-20261128T213618Z.log`.

## 2. Kết luận: **đã xử lý / hết hạn** ⇒ KHÔNG sửa mã

`#101` là nợ **đo lường** của thời trước ST-318c/ST-318f ("1060/1007 dòng — cần task tách riêng
nếu muốn ≤1000 toàn cục"). Hiện trạng đã vượt cả hai:

1. **`lower/cmd.rs` 1060 → thư mục `lower/cmd/`**: ST-318c tách nguyên văn theo trách nhiệm;
   tệp lớn nhất `stage.rs` **680** (chứa `ha_stage` 669). R1 `≤1500` **OK**, mục tiêu nội bộ
   `≤1000` **đạt** trên từng tệp. Tổng 1627 chỉ là cộng các module đã tách, không phải 1 tệp.
2. **`parse/cmd.rs` 1007 → thư mục `parse/cmd/`**: ST-318f tách nguyên văn thành 9 module;
   tệp lớn nhất `file.rs` **217**. R1 `≤1500` **OK**, `≤1000` **đạt**.
3. **Mục tiêu "≤1000 toàn cục" hiện cũng đạt cho mã nguồn**: tệp nguồn lớn nhất toàn workspace
   là `vm_frame.rs` **958** < 1000. Các tệp > 1000 còn lại đều là **test** (thuộc nợ/đo lường khác,
   không phải 2 tệp nguồn `#101` nêu) — A0 cần chốt nếu muốn tính cả test vào R1.
4. **Blast radius = KHÔNG áp dụng**: không có thay đổi mã nào được đề xuất; theo lệnh, nhánh này
   **KHÔNG** tự tách tiếp (VD-289 chế độ Phát triển Kiến trúc). Dừng ở mức repro + gate + journal.

## 3. Cổng (bắt buộc, không đổi mã ⇒ không diff)

`./vis-dev gate --fast` với `TMPDIR` đĩa riêng, `CARGO_BUILD_JOBS=2`, log ngoài repo
(2026-11-28T21:36:51Z → 21:40:58Z UTC, 187 s):

| Bước | Kết quả |
|---|---|
| `fmt` / `clippy` / `luật R1..R10` / `DAG 5 tầng` / `DAG self-test` / `toolchain` / `release` / `self-test case âm` / `build` / `doc-examples` / `readme-examples` | **OK** (từng dòng `--- …: OK` trong log) |
| `report-check` | **PASS** (37 báo cáo, 528 hàng QUEUE phủ đủ) |
| `vis-dev check` | **PASS** |
| `L0 test` (cargo-nextest song song + doc-test) | **3965 tests run: 3965 passed (2 slow), 4 skipped**, `Summary [131.314s]` |
| `vis-dev gate --fast` | **PASS** — `GATE_EXIT=0` (`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) |
| `git status --short` sau gate | chỉ `?? agent/JOURNAL/st358a-repro-101-da-xu-ly.md` (file journal này, chưa commit); gate không sinh diff mã |
| R8 | **39/40** tệp `.rs` cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/` (≤40); `crates/vis-cli/tests` = 8 (≤15) |

Log: `/home/ps/vislogs/st358a-gate-20261128T213651Z.log`. **Không** chạy
`VIS_DIFF_N=100000 ./bin/vis-diff` (0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM);
**không** fuzz/soak. `git diff --stat main...HEAD` rỗng trước và sau gate.

## 4. Đề xuất A0 (VD-279/VD-289 — Builder chỉ đề xuất, không tự đóng)

- **Đóng `#101`** trong `agent/SO-NO.md` với nhãn **"đã xử lý / hết hạn bởi ST-318c
  (`lower/cmd/`) + ST-318f (`parse/cmd/`) — kèm caveat"**: con số 1060/1007 là **lịch sử**; hiện
  trạng `lower/cmd/` max tệp 680, `parse/cmd/` max tệp 217, tệp nguồn lớn nhất toàn workspace 958
  — tất cả dưới `1000` và R1 `≤1500`.
- **Caveat bắt buộc khi ghi nhãn**: (a) `lower/cmd/` là **thư mục 7 tệp** (tổng 1627 dòng), max
  `stage.rs` 680 chứa `ha_stage` 669 — "≤1000" là **theo tệp**, không phải theo tổng thư mục;
  (b) `parse/cmd/` là **thư mục 9 tệp** (tổng 1105), max `file.rs` 217 — tách **nguyên văn**,
  không đổi API/CST/token; (c) mốc "≤1000 toàn cục" mới đạt cho **mã nguồn** (max 958), còn một số
  **tệp test** > 1000 (ca `st317b_worker_orchestrate.rs` 1436) — A0 cần chốt nếu định tính cả test
  vào R1; (d) 0 dòng mã đổi trong ST-358a ⇒ không có ca test mới hay diff hành vi để đối chứng —
  chỉ repro số dòng + gate xanh; (e) `#101` đã được ST-357a nhắc là cùng hết hạn (xem journal
  ST-357a mục 4), ST-356a đã đóng `#91`/`#95` theo cùng bằng chứng — nhất quán.
- Không bump `SPEC`, không mở VD/số mới; A0 quyết trong Sóng 47 theo luồng chốt thường lệ.

## 5. Bàn giao

- Commit: `[ST-358a] journal: #101 da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st358a-repro-20261128T213618Z.log` — debt resolved, R1 OK, `≤1000` đạt.
- Gate: `/home/ps/vislogs/st358a-gate-20261128T213651Z.log` — PASS 3965/3965, 4 skip, exit 0.
- Disk cuối **8,9 G** (> 5 G) ⇒ không HOLD. Không merge/push, repo chính nguyên vẹn.
