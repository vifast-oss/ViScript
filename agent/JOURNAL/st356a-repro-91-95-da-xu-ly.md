<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-356a — Repro-first `#91`/`#95`: `ha_stage` 782 / `cmd.rs` 1060 — **đã tách xong từ ST-318c**, R1 OK + mục tiêu `<900` đã đạt, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st356a`, worktree `/home/ps/viswt/st356a`, HEAD
  `4c596d2557c2e9357401b4f5261ba9a559978f06` (`[ST-00] VD-372: chot Song 44 … + VD-373 mo Song 45`).
  Nền giao `main` `362ea63a5918c10f260a1034a20b29028dba5824` (= HEAD + 1 commit `[ST-00] QUEUE: them 4 hang ST-356a..d`),
  `git merge-base main HEAD` = HEAD ⇒ `git diff main...HEAD` = 0 tệp. **Không** đụng repo chính,
  **không** merge/push/tag.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st356a-repro-lines.log` (sha256 `014a02d1596ee2fce2cfcfa2a9bb2221b822e51d223a2a553e293d8a1def9fdb`),
  `/home/ps/vislogs/st356a-gate-20261128T210642Z.log` (sha256 `f645e50a2c88e63edd7dc7315cc5887bfb1ea77b3c1a93c629ec16bb11d36bc2`).
  `TMPDIR` đĩa riêng (không tmpfs) `/home/ps/vistmp/st356a/gate-tmp`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng
  `agent/SO-NO.md` (`#91`/`#95` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`, **không** diff `vis-diff` (không đổi mã — theo lệnh).
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ `/home/ps/.cargo/bin`
  (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vistmp/st356a/gate-tmp`. Đĩa **15 G → 9,3 G** sau gate (> ngưỡng dừng 5 G ⇒
  **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro đo số dòng (không build nặng, `wc -l`/`grep` trên tệp nguồn)

Nguồn nợ `agent/SO-NO.md:178` (`#91`) và `:182` (`#95`), phát sinh từ `ST-106` (`6514d224`:
`cmd.rs` 1491→1060, `ha_stage` 782). Đo hiện trạng tại worktree:

| Đối tượng | Số đo được | Ngưỡng R1 (≤1500) | Mục tiêu nội bộ (<900) | Kết luận |
|---|---|---|---|---|
| `lower/cmd/stage.rs` (chứa `ha_stage`) | **680** dòng | đạt | đạt | max tệp trong `cmd/` |
| `ha_stage` (hàm duy nhất trong `stage.rs`) | **669** dòng (`12..680`, brace-match) | đạt | đạt | không còn 782 |
| `lower/cmd/` — tệp lớn nhì `text.rs` | 278 | đạt | đạt | — |
| `doc.rs` / `hop.rs` / `args.rs` / `complete.rs` / `mod.rs` | 240 / 213 / 120 / 59 / 37 | đạt | đạt | — |
| `cmd.rs` đơn tệp 1060 dòng | **không còn tồn tại** (đã là thư mục `cmd/`) | đạt | đạt | nợ `#91`/`#95` hết hạn |

Bằng chứng lịch sử (`git log --oneline --follow crates/vis-types/src/lower/cmd/stage.rs`):

- `8b368d78` **[ST-318c]** tách `lower/cmd.rs` 1115 → `mod` 36 + `text`/`stage`/`args`/`doc`/`hop` (max 720).
- `62117ecd` **[ST-318c]** tách `cmd/stage`: `| complete` → `complete.rs` (stage **720 → 680**, mục tiêu `<700`).

`cmd/mod.rs:5-9` ghi rõ: *"ST-318c — tách tệp theo trách nhiệm (0 đổi hành vi/API): `text`,
`stage` (`ha_stage`), `complete`, `args`, `doc`/`hop` (đã tách từ ST-106)"*. `grep 'fn ha_stage'`
chỉ ra **1** định nghĩa, ở `stage.rs:12`, là hàm duy nhất của tệp — không còn hàm 782 dòng.

Repro stdout đầy đủ: `/home/ps/vislogs/st356a-repro-lines.log`.

## 2. Kết luận: **đã xử lý / hết hạn** ⇒ KHÔNG sửa mã

`#91` và `#95` là nợ **đo lường** của thời `ST-106` (Cuối R18/R19): "`ha_stage` 782 ... `cmd.rs` 1060
... tách tiếp nếu muốn <900". Hiện trạng đã vượt cả hai mốc:

1. **`cmd.rs` 1060** ⇒ đã tách thành thư mục `lower/cmd/` (ST-318c). Tệp lớn nhất `stage.rs` **680**
   dòng < 900 (mục tiêu nội bộ) < 1500 (R1). `#101` (`lower/cmd.rs` 1060 > mục tiêu ≤1000) cũng hết hạn theo.
2. **`ha_stage` 782** ⇒ giờ **669** dòng, nằm trọn trong `stage.rs` 680 dòng; ST-318c còn tách riêng
   `| complete` (721→680) với mục tiêu `<700` — đã đạt.
3. R1 (`≤1500`) **OK**; mục tiêu nội bộ (`<900`) **đã đạt**; nợ chỉ còn là "muốn tách tiếp" ⇒
   **tối ưu không bắt buộc**, blast-radius refactor tiếp (sửa `ha_stage`) là không cần thiết.
4. **Blast radius = KHÔNG áp dụng**: không có thay đổi mã nào được đề xuất; theo lệnh, nhánh này
   **KHÔNG** tự tách tiếp. Dừng ở mức repro + gate + journal.

## 3. Cổng (bắt buộc, không đổi mã ⇒ không diff)

`./vis-dev gate --fast` với `TMPDIR` đĩa riêng, `CARGO_BUILD_JOBS=2`, log ngoài repo:

| Bước | Kết quả |
|---|---|
| `fmt` / `clippy` / `luật R1..R10` / `DAG self-test` / `self-test case âm` / `build` | **OK** (từng dòng `--- …: OK` trong log) |
| R1 self-test | `ok - tệp 1.501 dòng bị bắt`; `ok 2 - tệp 1.501 dòng bị bắt` ⇒ ngưỡng vẫn thi hành, không file nào vượt |
| `L0 test` (cargo-nextest song song + doc-test) | **3965 tests run: 3965 passed (2 slow), 4 skipped**, summary `[132.922s]` |
| `vis-dev gate --fast` | **PASS** — `GATE_EXIT=0` (`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) |
| `git status --short` sau gate | **sạch** (0 tệp; gate không sinh diff) |
| R8 | **39/40** tệp `.rs` cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/` (≤40); `crates/vis-cli/tests` = 8 (≤15) |

Log: `/home/ps/vislogs/st356a-gate-20261128T210642Z.log`. Không chạy `vis-diff`, không fuzz/soak
(chế độ VD-289: phát triển kiến trúc; gate --fast là cổng bắt buộc duy nhất).

## 4. Đề xuất A0 (VD-279/VD-289 — Builder chỉ đề xuất, không tự đóng)

- **Đóng `#91` và `#95`** trong `agent/SO-NO.md` với nhãn **"đã xử lý / hết hạn bởi ST-318c (kèm caveat)"**:
  con số 782/1060 là **lịch sử của ST-106**; hiện trạng `stage.rs` 680, `ha_stage` 669, tệp lớn nhất
  trong `lower/cmd/` 680 dòng — đã dưới cả `<900` lẫn R1 `≤1500`.
- **Caveat bắt buộc khi ghi nhãn**: (a) `ha_stage` vẫn là **một hàm 669 dòng** — đạt mục tiêu `<900`
  nhưng không phải "nhỏ gọn"; (b) ST-318c tách theo **trách nhiệm** với nguyện vọng `<700` cho `stage`,
  không phải tách sâu hơn `ha_stage`; (c) `cmd.rs` **không còn là tệp đơn** — nếu A0 vẫn muốn một mốc
  "≤1000 toàn cục", `#101` cũng đã hết hạn theo cùng bằng chứng; (d) 0 dòng mã đổi trong ST-356a,
  nên không có ca test mới hay diff hành vi để đối chứng — chỉ repro số dòng + gate xanh.
- Không bump `SPEC`, không mở VD/số mới; A0 quyết trong Sóng 45 theo luồng chốt thường lệ.

## 5. Bàn giao

- Commit: `[ST-356a] journal: #91-95 da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st356a-repro-lines.log` — debt resolved, R1 OK, `<900` đạt.
- Gate: `/home/ps/vislogs/st356a-gate-20261128T210642Z.log` — PASS 3965/3965, 4 skip, exit 0.
- Disk cuối 9,3 G (> 5 G) ⇒ không HOLD. Không merge/push, repo chính nguyên vẹn.
