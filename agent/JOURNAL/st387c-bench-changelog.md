# ST-387c — bench yên tĩnh A/B + CHANGELOG `v1.0.0-rc1` (VD-437 §3 / Sóng 76)

- Ngày: 2026-11-30 · Builder Agent 2 · worktree `/home/ps/viswt/st387c`, nhánh `plan/st387c`
- Nền: `main` `e5294ccd` (`[ST-00] VD-436` chốt Sóng 75 / mở Sóng 76; workspace đã `1.0.0-rc1`).
  KHÔNG đụng repo chính, KHÔNG merge/push/tag, KHÔNG mở/chuyển `ST-309` (giữ `BLOCKED`).
- Mục tiêu: đo A/B `1.0.0-rc1` vs `v0.6.0` với CPU pin + đan xen, ghi loadavg thật, kết luận
  trung thực; thêm mục CHANGELOG `v1.0.0-rc1` tóm tắt Sóng 75–76 mà vẫn giữ lịch sử.

## 1. Nền A / B — nguồn, sha, đối chiếu

| | binary | sha256 | `--version` | nguồn |
|---|---|---|---|---|
| **A** | `/home/ps/vislogs/st379b-vis-A` | `1d9e92887d2ea24775cd7da18bf0f53b560794ba3e64ffa4f159ec2699a92501` | `vis 0.6.0` | artifact có sẵn, sha khớp `ST-379b`/`ST-381a`/`ST-383b`. Là build `main ea850c59` — **trước mã Sóng 68** dù mang chuỗi version `0.6.0` (theo `ST-381a` §1). |
| **B** | `target/release/vis` | `476c1a7bc836f603ac895a4a166f33bcda115a956f42cbf45b0bfa8a1d9469ae` | `vis 1.0.0-rc1` | dựng tại HEAD `e5294ccdaca5ddd6968453c1f3297e329b37b206`. |

- Build B: `RUSTUP_TOOLCHAIN=1.100.0 /home/ps/scripture/bin/cargo build --release -p vis-cli --bin vis -j2`,
  `BUILD_RC=0`, 2m08s; log `/home/ps/vislogs/st387c-build-B.log` sha256
  `53d086a87671245a783e3468288523de1d324504938d483831721edcf6f746a3`.
- **Khác `ST-383b`**: sha B cũ `d104bb94…`; nay `476c1a7b…` — đúng vì Sóng 75–76 đổi mã + version.
- **Phạm vi A→B**: A ở trước Sóng 68, B sau Sóng 68+69+75+76 ⇒ Δ (nếu có) **không** quy cho riêng
  Sóng 75–76. Chỉ so sánh mức `bin/vis-bench`, không thay thế micro A/B tại điểm nóng.

## 2. Điều kiện đo — pin CPU, đan xen, loadavg THẬT

- `nproc=12`; pin **`taskset -c 6`** cho mọi lượt; `--runs 5` (5 mẫu/engine/chương trình, cộng
  1 warmup không tính); thứ tự **A1,B1,A2,B2,A3,B3,A4,B4,A5,B5** = 5 vòng đan xen,
  **10 lượt / 15 mẫu mỗi ô**.
- Mọi lượt `rc=0`; `vis-bench` tự assert stdout đồng nhất giữa các mẫu và `interp ≡ VM`.
- Loadavg `/proc/loadavg` đọc trực tiếp trước/sau từng lượt (1/5/15 phút, hàng đợi):
  - trước A1 `6.68 3.36 2.97 4/2090` → sau B5 `6.04 3.56 3.06 17/2175` → **sau cùng `10.56 4.88 3.51`**.
  - Đĩa: 16G → 15G (sau build B) → 13G → **9,4G** (sau gate); **không lúc nào < 5G** (ngưỡng dừng).
- **CAVEAT NHIỄU (bắt buộc đọc cùng số đo)**: spot-check `ps` trước lượt A1 không thấy job nặng
  (lúc đó `ST-387a/b` đang trong pha build/ramp-up), nhưng `ps` ngay sau bench cho thấy chúng
  **đang chạy đồng thời trong suốt cửa sổ đo**:
  `fuzz_mutate` (st387b) 98,4% CPU (bắt đầu ~01:17Z), 3× `lib_api_it` (st387a) 93–98%,
  `cargo-nextest` st387a, `st387a-ps-runner.sh gate --fast`, `st387d rules`. Loadavg 1 phút tăng
  `6.68 → 10.56` xác nhận tải cạnh tranh. Các lượt 4–5 có độ phân tán lớn ở **cả A lẫn B**
  (vd `B5 writebench/interp` samples `14/24/10/11/11 ms` so với `4–6 ms` ở B1..B4;
  `B5 mapbench/vm` 138 ms, `B5 listbench/interp` 133 ms).

## 3. Số đo trung thực (ms) — `A_comb`/`B_comb` = median của 5 vòng

`Δ = B − A`, `Δ% = Δ/A`; `runtime` = `vis run --time` (không gồm parse/tyck/codegen, đơn vị lẻ 1 ms);
`wall_med` = cả tiến trình (`--no-cache`).

| program | engine | A_comb | B_comb | Δ (ms) | Δ% | A (5 vòng) | B (5 vòng) |
|---|---|---:|---:|---:|---:|---|---|
| opt-bench | interp | 99.000 | 90.000 | −9.000 | −9.1% | 99/106/98/71/109 | 98/90/71/73/104 |
| opt-bench | vm | 79.000 | 57.000 | −22.000 | −27.8% | 78/79/93/56/87 | 89/56/57/56/77 |
| trim-matches | interp | 59.000 | 47.000 | −12.000 | −20.3% | 62/59/59/45/69 | 67/46/47/46/61 |
| trim-matches | vm | 50.000 | 40.000 | −10.000 | −20.0% | 50/52/50/39/56 | 56/40/39/40/53 |
| mapbench | interp | 94.000 | 70.000 | −24.000 | −25.5% | 94/95/90/70/97 | 101/70/70/70/91 |
| mapbench | vm | 92.000 | 69.000 | −23.000 | −25.0% | 92/94/68/67/92 | 93/69/68/69/138 |
| listbench | interp | 61.000 | 48.000 | −13.000 | −21.3% | 61/62/47/46/66 | 61/46/46/48/133 |
| listbench | vm | 35.000 | 33.000 | −2.000 | −5.7% | 35/36/25/26/35 | 36/25/26/33/73 |
| writebench | interp | 5.000 | 6.000 | **+1.000** | **+20.0%** | 6/6/4/4/5 | 6/4/4/6/**11** |
| writebench | vm | 4.000 | 4.000 | +0.000 | +0.0% | 4/4/3/3/4 | 4/3/3/4/10 |

`wall_med` (ms): opt-bench 103.477→94.301 (−8,9%) / 84.045→61.446 (−26,9%);
trim-matches 66.331→53.192 (−19,8%) / 57.131→46.076 (−19,4%);
mapbench 98.246→75.178 (−23,5%) / 96.224→73.658 (−23,5%);
listbench 67.175→52.058 (−22,5%) / 40.427→38.515 (−4,7%);
writebench 9.874→10.599 (+7,3%) / 8.109→8.348 (+2,9%).

## 4. Kết luận — trung thực, không bịa số, không chọn mẫu đẹp

1. **Nominal**: 1/10 ca `Δ% > +1%` (`writebench/interp`, **+1,000 ms = đúng 1 tick đồng hồ**,
   +20,0%). Ca này bị chi phối bởi outlier `B5` (11 ms) do tải cạnh tranh; 4 vòng B còn lại
   cho median **5 ms** bằng A. ⇒ **không có bằng chứng hồi quy có thật**.
2. **Không chứng nhận tiêu chí "0 ca > +1%"** từ một lượt bị nhiễu. Đây là phép đo có caveat,
   **không dùng làm bằng chứng Go/No-Go** cho `VD-289 §4.3`/`VD-437`; cần đo lại trên máy yên tĩnh
   (không `ST-387a/b`) trước khi A0 khẳng định "không hồi quy".
3. **KHÔNG tuyên bố cải thiện có nghĩa.** Dù 8/10 ca runtime âm (−5,7%..−27,8%), độ phân tán
   giữa các vòng 4–5 lớn và dấu wall_time trộn lẫn (+7,3% ở `writebench/interp`) ⇒ không quy được
   hiệu ứng nào cho riêng Sóng 75–76 (phạm vi A→B còn gộp cả Sóng 68+69).
4. Mọi JSON thô (10 tệp), log loadavg/`ps`, stderr và caveat đều được lưu; bảng §3 lấy median
   cả 5 vòng, kể cả vòng có outlier. Không xoá mẫu, không thay số.

## 5. CHANGELOG.md

Thêm mục **`## v1.0.0-rc1 — 2026-11-30 (Sóng 75–76 …)`** ngay sau phần mở đầu, **giữ nguyên toàn
bộ lịch sử** (các mục `v0.6.0`, `v0.5.5`, bảng R1..R31, "Mốc đáng chú ý" không đụng). Tóm tắt:
bump version + vô hiệu cache (`ST-386a`), fuzz VBC1 `Span.file_id` + diff `int`/`float`/`Shape`
(`ST-386b`), đồng bộ README/CHEAT/VS Code (`ST-386c`), hợp đồng ổn định `1.x` `docs/COMPATIBILITY-v1.md`
(`ST-386d`), kiểm chứng Sóng 76 `ST-387a..d` + `R41` (với caveat bench này), bất biến 3997 /
`SO-NO` 215 / R8 39/40 / `ST-309` `BLOCKED` + **không tự tag rc1**. Không đụng `docs/*.md`,
không đổi version (đã `1.0.0-rc1`).

## 6. Nghiệm thu / artifact / phạm vi

- `./vis-dev gate --fast`: **PASS** — `Summary [73.789s] 3997 tests run: 3997 passed, 4 skipped`
  (**khớp baseline 3997**), `--- fmt: OK`, `--- clippy: OK`, `--- rustdoc: OK`, `--- DAG 5 tầng: OK`,
  `--- build: OK`, `--- doc-examples: OK (31 khối)`, `report-check: PASS (38 báo cáo, 648 hàng QUEUE phủ đủ)`,
  `--- L0 test: OK`, `GATE_RC=0`. Log `/home/ps/vislogs/st387c-gate-fast.log` sha256
  `f17666f4b3b710b87a843c66bee7b826653b8edcc6ebbd7b7c9e073c7f2da44b`.
- `./vis-dev rules`: **OK** (`RULES_RC=0`), log `/home/ps/vislogs/st387c-rules.log` sha256
  `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96`.
- `python3 test/report/check_report.py --all`: **PASS (38 báo cáo / 648 hàng QUEUE)**, `CHECK_RC=0`.
- `git diff --check`: **OK**. Chỉ 2 tệp trong repo thay đổi: `CHANGELOG.md` + journal này.
- Log bench tổng hợp `/home/ps/vislogs/st387c-bench.log` sha256
  `79593e36b4fe788a7c4093f24b26935fe1923b8c009c9e0eafc4023cf0f68f50` (loadavg, `ps`, rc, 10 JSON,
  bảng số đo + caveat). JSON thô `st387c-bench-{A1,B1,A2,B2,A3,B3,A4,B4,A5,B5}.json` cùng thư mục
  (sha từng tệp ghi dòng đầu mỗi record trong log).
- **Không** chạy `vis-diff`/soak/fuzz (VD-289); **không** đụng `crates/`, `docs/`, `QUEUE.md`, `bin/`,
  sổ nợ, version; **không** tag `v1.0.0-rc1`, **không** đóng `ST-309`, **không** merge/push.
- Ai tiếp theo: `ST-387d` nộp `R41` + hồ sơ tag; A0 quyết chốt cuối. Nếu A0 cần bằng chứng
  "không hồi quy" sạch, phải yêu cầu đo lại bench ngoài khung `ST-387a/b`.
