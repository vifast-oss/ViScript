<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-389c — bench yên tĩnh GA + smoke + CHANGELOG (VD-442 §3 / Sóng 78)

- Ngày: 2026-11-30 · Builder Agent 2 · worktree `/home/ps/viswt/st389c`, nhánh `plan/st389c`
- Nền: `main` `d0ea3dbc1e211057e89659e66a48422d75ea211b` (`[ST-00] VD-441`, d=0).
  **GHI RÕ NỀN**: `ST-389a` (bump `1.0.0-rc1 → 1.0.0`) **CHƯA landed** trên nhánh này —
  workspace vẫn `version = "1.0.0-rc1"`, `./vis --version = vis 1.0.0-rc1`. Mọi số bench/gate
  dưới đây là của nền `d0ea3dbc`; **không** thay thế mốc `H_code 1.0.0` cuối. Không đụng repo
  chính, KHÔNG merge/push/tag GA. Không còn process nền của task này lúc ghi journal.
- Mục tiêu: bench A/B tuần tự trên máy yên (`loadavg < 2.0`), pin CPU, ≥5 vòng đan xen, ghi
  loadavg thật; smoke `fuzz_mutate` 5 phút + `security_it`; thêm mục `CHANGELOG v1.0.0`.

## 1. Nền A / B — nguồn, sha, đối chiếu

| | binary | sha256 | `--version` | nguồn |
|---|---|---|---|---|
| **A** | `/home/ps/vislogs/st379b-vis-A` | `1d9e92887d2ea24775cd7da18bf0f53b560794ba3e64ffa4f159ec2699a92501` | `vis 0.6.0` | artifact có sẵn, sha khớp `ST-379b`/`ST-381a`/`ST-383b`/`ST-387c`. Build `main ea850c59` — trước mã Sóng 68. |
| **B** | `target/release/vis` | `476c1a7bc836f603ac895a4a166f33bcda115a956f42cbf45b0bfa8a1d9469ae` | `vis 1.0.0-rc1` | dựng tại HEAD `d0ea3dbc` với toolchain ghim `1.100.0`, `BUILD_RC=0`, 84,07 s. Log `st389c-build-B.log` sha `c6d468bd4ae6dd84d2ef38a7c5a11587b9df0ff70c99c518dab8ab177cf9f5c7`. |

- **Caveat nền bắt buộc**: B là `1.0.0-rc1`, **không phải `1.0.0`** vì `ST-389a` chưa landed.
  `ST-389a` chỉ đổi version/cache key + test/README/package.json (**0 dòng mã engine**) ⇒ B hiện
  tại đại diện cho hiệu năng GA, nhưng A0 phải đo lại trên `H_code 1.0.0` nếu cần chứng nhận cuối.
- Sha B **trùng hẳn** B của `ST-387c` (`476c1a7b…`) — cùng cặp A/B, khác điều kiện đo (lần này
  yên tĩnh). Phạm vi A→B gộp Sóng 68+69+75+76+77; Δ (nếu có) **không** quy cho riêng Sóng 77–78.
- `vis-bench` tự assert stdout đồng nhất giữa các mẫu và `interp ≡ VM`; **20/20 lượt `rc=0`**,
  stderr rỗng, không ca nào lệch kết quả.

## 2. Điều kiện đo — pin CPU, đan xen, loadavg THẬT

- `nproc=12`, Linux/x86_64, Python 3.14.4. Pin **`taskset -c 6`** mọi lượt (core 6 idle tích lũy
  cao nhất; nhất quán với `ST-383b`/`ST-387c`). Lệnh: `taskset -c 6 ./bin/vis-bench --bin <A|B>
  --runs 5 --json` → 5 mẫu/engine/chương trình/lượt (+1 warmup không tính).
- Trật tự **A1,B1,…,A5,B5** (5 lượt) rồi **A6,B6,…,A10,B10** (5 lượt xác nhận, cùng điều kiện).
  Tổng **10 lượt đan xen / 50 mẫu mỗi ô** (A và B mỗi bên 250 mẫu runtime). Không xoá mẫu nào.
- Loadavg `/proc/loadavg` đọc trực tiếp trước/sau **từng** lượt (ghi đầy trong
  `st389c-bench.log` sha `ec85dc15009a1c74bfc560d7d9efcba2cc9a88aad286eb5397071999ec054d1e`):
  - Set 1: trước A1 `1.56 1.57 2.65 1/2001` → sau B5 `1.64 1.58 2.62 1/1997` (1p dao động
    `1,43–1,64`; 5p `1,54–1,58`; 15p `2,65→2,62` — đuôi của hoạt động trước, **đang giảm**).
  - Set 2 (yên hơn): trước A6 `0.48 1.04 1.98` → sau B10 `0.66 1.03 1.96` (1p `0,48→0,66`;
    5p `1,04→1,03`; 15p `1,98→1,96`). **Cả cửa sổ đo 1p và 5p đều < 2,0**.
- `ps` spot-check trước A1 và sau B5: **không có** `cargo`/`nextest`/`rustc`/`vis-diff`/`vis-gate`/
  `fuzz` đang chạy. Chỉ `opencode` 3,0%, `tailscaled` 0,7%, `firefox` 0,5%, `postgres` idle,
  `meilisearch`/`gnome-shell`/`thermald` < 0,5% — **không** nằm trên core 6. ⇒ **không có caveat
  nhiễu tải đồng thời** (khác `ST-387c` load `6,68→10,56`). Một phiên ssh `tailscaled` cũ từ
  `ST-165` còn treo nhưng ~0% CPU; ghi để minh bạch.
- Đĩa: 8,3G → 15G (sau build/fuzz, tiến trình khác nhả) → **13G** lúc kết thúc; **không lúc nào
  < 5G** (ngưỡng dừng).

## 3. Số đo trung thực (ms) — bảng từ 10 lượt gộp

`A_comb`/`B_comb` = median của 10 median lượt. `Δ = B − A`, `Δ% = Δ/A`. `runtime` = `vis run --time`
(đơn vị lẻ **1 ms**); `wall` = cả tiến trình (sub-ms, gồm codegen/parse, `--no-cache`).

| program | engine | A_comb | B_comb | Δ (ms) | Δ% | A (10 lượt) | B (10 lượt) |
|---|---|---:|---:|---:|---:|---|---|
| opt-bench | interp | 70.000 | 70.000 | +0.000 | +0.0% | 70/69/69/70/70/71/70/70/69/70 | 70/70/70/70/70/71/70/70/70/70 |
| opt-bench | vm | 55.000 | 55.000 | +0.000 | +0.0% | 55/55/56/55/55/55/56/55/55/56 | 55/55/55/55/55/55/55/55/55/55 |
| trim-matches | interp | 42.000 | 42.000 | +0.000 | +0.0% | 42/42/42/42/43/42/42/42/43/42 | 42/43/42/42/42/42/43/42/43/42 |
| trim-matches | vm | 37.000 | 37.000 | +0.000 | +0.0% | 37×10 | 36/37/36/37/36/37/37/37/37/37 |
| mapbench | interp | 68.000 | 69.000 | **+1.000** | **+1.5%** | 68/67/68/67/68/68/68/68/69/68 | 69/68/70/69/69/69/69/69/69/68 |
| mapbench | vm | 67.000 | 65.000 | −2.000 | −3.0% | 67/67/67/66/67/66/66/66/67/67 | 65/65/65/65/66/65/65/65/66/66 |
| listbench | interp | 46.000 | 46.000 | +0.000 | +0.0% | 46×9 + 47 | 46/46/47/46/46/46/46/46/46/46 |
| listbench | vm | 25.000 | 25.000 | +0.000 | +0.0% | 25×9 + 26 | 25×9 + 26 |
| writebench | interp | 4.000 | 4.000 | +0.000 | +0.0% | 4×10 | 4×10 |
| writebench | vm | 2.000 | 2.000 | +0.000 | +0.0% | 2×10 | 2×10 |

`wall_med` (ms, 10 lượt): opt-bench `73.351→73.734 (+0,5%)` / `58.992→58.821 (−0,3%)`;
trim-matches `48.022→48.281 (+0,5%)` / `42.599→42.362 (−0,6%)`; mapbench
`71.585→72.639 (+1,5%)` / `70.368→69.077 (−1,8%)`; listbench `50.043→50.145 (+0,2%)` /
`29.166→29.270 (+0,4%)`; writebench `7.066→7.277 (+3,0%)` / `5.964→5.968 (+0,1%)`.

Tách riêng 2 set 5 lượt (**cùng kết luận, không chọn mẫu đẹp**): set 1 `A1..B5` → **1/10 ca
>+1%** (`mapbench/interp` +1 ms/+1,5%); set 2 `A6..B10` → **1/10 ca >+1%** (cùng ca, +1 ms).
Bảng đầy đủ: `st389c-bench-aggregate-all.txt` sha `ee3ef5fbd2c5eb440189ca314ebe1ed1a5880e5b27a34ee05a6f66fc76e9c8b7`
(và bản set 1 `st389c-bench-aggregate.txt` sha `fa3efaff70917f5a5bfa0360e710e5b3dd835fa3f2ea48f3d5a43ba6e3fd98b7`).

## 4. Kết luận — trung thực, không bịa số, không tuyên bố cải thiện

1. **Có 1/10 ca runtime `Δ > +1%`**: `mapbench/interp` `+1,000 ms = +1,5%` (68→69 ms). Ca này
   **lặp lại ở cả 2 set 5 lượt** — không phải outlier đơn lẻ; 25-sample pool: A median 67 /
   B median 69 ms; wall cùng chiều `+1,5%`. **⇒ KHÔNG chứng nhận được tiêu chí "0 ca >+1%"**
   của `VD-442 §3` / `tag-v100.md §2` tiêu chí 4. Builder **không tự nâng** thành "không hồi quy".
2. **Nhưng cũng không kết luận hồi quy có nghĩa**: +1 ms đúng bằng **độ phân giải đồng hồ**
   (`vis run --time` in số nguyên ms); tỷ lệ +1,5% chỉ là 1 tick/68 ms. `mapbench/vm` âm
   `−2 ms/−3,0%` (cùng thang 1–2 tick, chiều ngược) và `writebench` wall tăng `+3,0%/+0,1%`
   ở benchmark 2–7 ms ⇒ nhiễu sub-ms chi phối. Nói gọn: **trên bench tổng hợp này, không đo được
   khác biệt có nghĩa ngoài một tín hiệu +1 tick lặp lại ở `mapbench/interp`; A0 phải quyết**
   chấp nhận caveat hay yêu cầu đo lại trên `H_code 1.0.0`.
3. **KHÔNG tuyên bố cải thiện có nghĩa.** Dù 2/10 ca âm (`mapbench/vm −3,0%`, và set 1 có
   `trim-matches/interp −2,7%`), đây là 1–2 tick đồng hồ, không đủ khẳng định tăng tốc.
4. Phạm vi: A/B cách nhau Sóng 68+69+75+76+77, pin 1 core (bench vốn đơn luồng) — chỉ nói về
   `bin/vis-bench`, không thay thế micro A/B tại `CallBuiltin` (`ST-379b`). B là `rc1`, không phải
   GA (§1). Không có job nặng đồng thời ⇒ **không có caveat nhiễu** (§2).

## 5. Smoke — exit code thật + sha log (ngoài repo, R7)

| # | Lệnh | Exit thật | Kết quả | Log · sha256 |
|---|---|---|---|---|
| 1 | `VBC_FUZZ_PHUT=5 cargo test -p vis-vm --test fuzz_mutate -- --nocapture` | **0** | `tong=1256990 decode_tu_choi=772063 verify_tu_choi=35217 chay_duoc=449710 vi_pham=0 max_case_ms=17921 giay=300.9` — **0 vi phạm**, đúng ~5 phút, **không** chạy 8h | `st389c-fuzz-mutate.log` · `98c5f77acee5e0dcef678b9c425c4e84ccee58fdbcfd14587d52f40134019e63` |
| 2 | `cargo build -p vis-cli --bins` **rồi** `cargo test -p vis-host-native --test security_it -- --nocapture` | build **0** / test **0** | **79 passed / 0 failed** — pre-build trước để tránh exit 101 như `ST-387b` | `st389c-security-it.log` · `228f8726823b43a9bcbb664cdedf73c6146663f9b7a0b5a3b0af641131d8db42` |

Mọi exit là giá trị thật ghi dòng `# EXIT_CODE=<n>` trong chính log (không suy từ `test result`).

## 6. CHANGELOG.md

Thêm mục **`## v1.0.0 — 2026-11-30 (GA — Sóng 77–78, CHƯA TAG — chờ A0 ký…)`** ngay trước mục
`v1.0.0-rc1`, **giữ nguyên toàn bộ lịch sử**. Tóm tắt: Sóng 77 (`ST-388a` fix 10053
`set_nonblocking(false)`, `ST-388b` `vis-release` `.exe`/`SHA256SUMS`, `ST-388c` dogfooding E2E,
`ST-388d` MIGRATION/COMPATIBILITY; gate 4002); Sóng 78 (`ST-389a` bump GA, `ST-389b` Pre-Freeze
3-OS với caveat `psvn` lượt 1 FAIL 6 mục, `ST-389c` bench + smoke + CHANGELOG này, `ST-389d` `R42`
+ hồ sơ tag); bất biến feature-freeze (`SO-NO` 215, `ST-309 DONE`, 0 unsafe, DAG 23/5, R8 39/40,
check_report 39/656). **Không đụng `docs/*.md`**, không đổi version, **không tự tag GA**.

## 7. Nghiệm thu / artifact / phạm vi

- `./vis-dev gate --fast`: **PASS**, exit 0 — `Summary [45.860s] 4002 tests run: 4002 passed,
  4 skipped` (**khớp baseline 4002**, nền `d0ea3dbc` = `1.0.0-rc1`), `--- fmt: OK`,
  `--- clippy: OK`, `--- rustdoc: OK`, `--- luật R1..R10: OK`, `--- DAG 5 tầng: OK`,
  `--- build: OK`, `--- doc-examples: OK (31 khối)`, `report-check: PASS (39 báo cáo, 656 hàng
  QUEUE phủ đủ)`, `--- L0 test: OK`. Log `st389c-gate-fast.log` sha
  `c5d8eae670ba4f8066d9e41140f29e8f75d53029233bab940e1a36e71b36b5b7`.
- `./vis-dev rules`: **OK** (exit 0), `st389c-rules.log` sha
  `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96`.
- `python3 test/report/check_report.py --all`: **PASS (39 báo cáo / 656 hàng QUEUE)**, exit 0,
  `st389c-report-check.log` sha `c211298c7f625991d05f08d7df45c6d7fd35de391fc17ef49e46f0cb335874ab`.
- `git diff --check`: sạch. Chỉ 2 tệp trong repo đổi: `CHANGELOG.md` + journal này.
- JSON thô 20 tệp `st389c-bench-{A1..A10,B1..B10}.json` + `.err` (rỗng) trong `/home/ps/vislogs/`;
  sha từng tệp ghi dòng đầu mỗi record trong `st389c-bench.log`.
- **Không** chạy `vis-diff`/soak/fuzz 8h (VD-289); **không** đụng `crates/`, `docs/`, `QUEUE.md`,
  `bin/`, sổ nợ, version; **không** tag `v1.0.0` GA, **không** merge/push, **không** đụng repo chính.
- Ai tiếp theo: `ST-389d` nộp `R42`; **A0** ký quyết định cuối (trong đó có cách xử lý ca
  `mapbench/interp +1,5%` và việc đo lại bench trên `H_code 1.0.0` sau `ST-389a` landed).
