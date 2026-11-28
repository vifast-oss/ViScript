<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-337a — Repro-first `#38`: `.vish` không chuẩn hoá thụt lề ⇒ **đúng thiết kế, không tái lập lỗi**

- **Nhánh** `plan/st337a`, worktree `/home/ps/viswt/st337a`, nền `main` `bdcb97df`
  (`[ST-00] QUEUE: them 4 hang ST-337a..d (VD-335)`). Checkout ban đầu tại `e5411058`
  (`[ST-00] VD-334: chot Song 25 …`); đã `merge --ff-only bdcb97df` — thay **docs-only**
  4 hàng QUEUE, **không đổi mã** ⇒ binary repro build tại `e5411058` vẫn đúng mã.
  Cây sạch trước/sau fast-forward. **Không** đụng repo chính, **không** merge vào `main`,
  **không** push.
- **Lane**: journal này + `/home/ps/vislogs/st337a-*.log` (ngoài repo, R7).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture `.vish` bị sửa**, **không** đụng sổ nợ
  (`agent/SO-NO.md` giữ `#38` nguyên trạng để A0 đóng), **không** cập nhật QUEUE.
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`,
  `cargo 1.100.0 (3acc79c0c)`) qua `PATH="$HOME/.cargo/bin:$PATH"`; `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st337a-tmp` (**đĩa**, không phải
  tmpfs `/tmp`). Đĩa đầu **19 G** (> ngưỡng dừng 5 G).

## 1. Repro (binary debug trong worktree)

Build: `cargo build -p vis-cli --bin vis` → `target/debug/vis`,
sha256 **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`**
(log build `/home/ps/vislogs/st337a-build.log`).

Ca tối thiểu (4 tệp `.vish` trong `/home/ps/vislogs/st337a-repro/`, **ngoài repo**):

| Tệp | Thụt lề thân `cmd` | `vis fmt` (stdout) | `vis fmt --check` | `vis fmt --indent-report` |
|---|---|---|---|---|
| `repro-indent2.vish` | **2 dấu cách** (chuẩn = 4) | giữ **2**, không đổi | **cảnh báo**, `exit=0` | 1 tệp / 1 dòng lệch, `exit=0` |
| `repro-cmd-block2.vish` | **2** (có `cmd { … }` + `fn f():`) | giữ **2**, không đổi | **cảnh báo**, `exit=0` | 1 tệp / 2 dòng lệch, `exit=0` |
| `repro-indent4.vish` (đối chứng) | 4 (chuẩn) | giữ 4 | sạch, `exit=0` | 0 tệp / 0 dòng, `exit=0` |
| `repro-tab.vish` (đối chứng) | TAB | đổi TAB → **4 dấu cách** | cảnh báo + in đường dẫn, `exit=1` (thật sự khác) | 1 tệp / 1 dòng, `exit=0` |

Thông điệp cảnh báo **nguyên văn** (từ `vis fmt --check`):
`# cảnh báo: …: 1 dòng thụt lề khác chuẩn 4×độ sâu — KHÔNG tự sửa (thụt lề .vish có ngữ nghĩa; xem agent/HOST-BAO-DAM.md)`.

Logs (kèm stdout/exit từng lệnh + sha binary + sha input):
`/home/ps/vislogs/st337a-repro-20261128T1623Z.log` (sha `d3e5637556ea902da3ea9d1ddfd31f366e68024fce1a429bc8244f6b0f049d78`),
`/home/ps/vislogs/st337a-repro-final-20261128T1625Z.log` (sha `b108e196307e4b8a5a0eb9fb58a4a8b93de5ea4f62eec6526d31481de333db99`, tại HEAD `bdcb97df`).

## 2. Kết luận: **đúng thiết kế — KHÔNG tái lập lỗi**

Hành vi quan sát được **khớp chính xác** thiết kế đã chốt, ở 5 nguồn độc lập:

0. **Lịch sử quyết định — `VD-109`(2) đã bị A0 đính chính sau khi đo.** `agent/DECISIONS.md:838`
   từng giao *"`vis fmt` chuẩn hoá thụt lề khối `cmd` trong `.vish` (đổi 68 fixture có lý do)"*
   (= nguồn gốc con số 68 trong sổ nợ). Khi thi công ST-85, 6 phép đo
   (`agent/archive/journal-pre-v040/st85-do.log:66-70`) cho thấy **thân `cmd` 2/4 cùng nghĩa,
   nhưng cấp tệp thụt lề ĐỔI hành vi** ⇒ chọn **nhánh B: KHÔNG chuẩn hoá, 0 fixture đổi**;
   **`agent/QUEUE.md:1639-1647` ghi `APPROVED 2026-11-14 Agent 0` — "ST-85 DONE — nhánh B,
   đúng luật (đo trước, không đổi khi ngữ nghĩa)"**. Vậy #38 không phải VD chưa thi công mà là
   **quyết định đã được A0 phê chuẩn thay thế VD-109(2)**; sổ nợ chỉ chưa đóng số.
1. **`agent/HOST-BAO-DAM.md` §"Thụt lề `.vish` — có ngữ nghĩa ở cấp tệp" (ST-85, `VD-109`)**,
   dòng 217–219: *"⇒ **Không** chuẩn hoá thụt lề trong `vis fmt` (giữ nguyên văn).
   `vis fmt --check` chỉ **cảnh báo** (không đỏ) và `vis fmt --indent-report` **đếm** dòng
   lệch chuẩn `4 × độ sâu khối` … Tại thời điểm ST-85: **8 tệp / 10 dòng** trong `test/` lệch
   (không sửa)."* — đúng cảnh báo + exit 0 lẫn công cụ đếm ở bảng §1.
2. **`agent/QUEUE.md` dòng 1562–1566 (`ST-77 DONE`, `VD-108`)**: sửa *"render script lên
   `.vish` **mất thụt lề khối `cmd`**"* bằng *"`.vish` = `Mode::Command` + **giữ thụt lề gốc**"*;
   nợ được ghi rõ: *"`.vish` **không** chuẩn hoá độ sâu khối (giữ thụt lề gốc)"*. Tức hành vi
   #38 là **kết quả của một ca sửa lỗi có chủ đích**, không phải lỗi sót.
3. **`docs/ViScript-thiet-ke.md:1649`**: *"Thụt lề cấp tệp trong `.vish` có ngữ nghĩa;
   `vis fmt` không chuẩn hoá thụt lề `.vish`."*
4. **`crates/vis-fmt/src/lib.rs:60–65`** (`format_mode`, `Mode::Command`): *"không tự đổi độ
   sâu khối (sẽ làm lệch 50 fixture `.vish` đang đúng)"*;
   **`crates/vis-cli/src/cli/fmt.rs:811`** xử lý `Check` + `Mode::Command` bằng cảnh báo,
   không đỏ.

Lý do ngữ nghĩa (§"Thụt lề `.vish`" ở HOST-BAO-DAM.md): trong thân `cmd`, 2 vs 4 dấu cách
cho **cùng** stdout/exit, nhưng **ở cấp tệp thụt lề đổi hành vi** (mọi dòng thụt ⇒ không in
gì, exit 0; dòng thụt đầu bị bỏ, đứng sau được chạy). Chuẩn hoá sẽ **âm thầm đổi ngữ nghĩa**
chương trình — vì vậy không được làm.

Con số "68 fixture" là **chi phí ước lượng của VD-109(2) ban đầu** (mã `vis-fmt/src/lib.rs:64`
ghi `50`, sổ ghi `68`, thực tế `find test -name '*.vish'` = **94** tệp — cả ba là ước lượng);
A0 đã chọn nhánh B nên **0 fixture nào cần sửa**. Không có gap cần vá. **Blast radius = 0** ⇒
không vào diện DỪNG HOLD.

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** tự sửa 68/94 fixture `.vish`, **không** đụng `SO-NO.md`.
  **Đề xuất A0**: đóng `#38` dạng **"đúng thiết kế / hết hạn"** — căn cứ
  `QUEUE.md:1639-1647` (A0 APPROVED nhánh B ST-85), `HOST-BAO-DAM.md:210-219` (VD-109),
  `ViScript-thiet-ke.md:1649`, repro log ở §1. Gợi ý sửa dòng `#38` thành: *"…đúng thiết kế
  (ST-85 nhánh B, A0 2026-11-14): thụt lề cấp tệp có ngữ nghĩa nên `vis fmt` giữ nguyên,
  `--check` chỉ cảnh báo; không chuẩn hoá 68 fixture"*. Lệnh giao yêu cầu **đề xuất A0** nên
  giữ nợ nguyên trạng (dù `QUEUE` ST-337a cho phép docs-only đóng).
- Không diff `vis-diff` (không đổi mã), không soak/fuzz/clippy 3 OS (`VD-289`: chế độ phát
  triển kiến trúc), R8 **39/40** (0 binary cấp 1 mới).

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T16:26:30Z) | `/home/ps/vislogs/st337a-gate-20261128T1626Z.log`, sha256 `6885d03d054535e5d866709a38f3f83f7c1d3dcf3bb01812b0c97f51981dfdc2` |
| `vis-dev check` (fmt / clippy / R1..R10 / DAG 5 tầng + self-test / toolchain / release / self-test case âm / explain / báo cáo / build / doc-examples / readme) | mọi bước **OK** | report-check **37 báo cáo / 448 hàng QUEUE** phủ đủ; doc-examples **31 khối: 26 xanh + 5 ngoại lệ đỏ đúng**, 12 fixture QD |
| L0 nextest | **3956/3956 passed, 4 skipped** (66 binary, 71,4 s, 0 failed) | dòng 4193 của log gate |
| R8 | **39/40** (0 binary cấp 1 mới; `vis-cli/tests` cấp 1 = 8 ≤ 15) | kiểm `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |

Môi trường cổng: `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
`TMPDIR=/home/ps/vislogs/st337a-tmp` (đĩa). Đĩa đầu/cuối **19 G → 13 G** (> ngưỡng dừng 5 G).
