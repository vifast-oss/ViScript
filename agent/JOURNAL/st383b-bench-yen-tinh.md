# ST-383b — bench A/B đo lại trên máy yên tĩnh (VD-428 §2)

- Ngày: 2026-11-29 · Builder Agent 2 · worktree `/home/ps/viswt/st383b`, nhánh `plan/st383b`
- Nền: `main` `47b22d5e` · HEAD đo: `d8c1895816e90120f909024d5033da43962f33ee` (`[ST-00] VD-427…`). KHÔNG đụng repo chính, KHÔNG merge/push/tag, KHÔNG mở `ST-309`.
- Mục tiêu: đo lại A/B với CPU pin + máy yên tĩnh, ghi loadavg thật; nếu vẫn nhiễu thì kết luận trung thực. **Không tự tuyên bố hồi quy/cải thiện, không bịa số.**

## 1. Nền A / B — nguồn gốc, sha, đối chiếu

| | binary | sha256 | nguồn |
|---|---|---|---|
| **A** (trước Sóng 68) | `/home/ps/vislogs/st379b-vis-A` | `1d9e92887d2ea24775cd7da18bf0f53b560794ba3e64ffa4f159ec2699a92501` | artifact có sẵn, sha khớp journal `ST-379b` §5 và `ST-381a` §1 (dựng từ `main ea850c59`). Không cần checkout lại. |
| **B** (hiện hành) | `/home/ps/viswt/st383b/target/release/vis` | `d104bb948e3759b259fac7f53dc851a390e3ef5c6a1dff01eb75bf7db6ca8d1c` | dựng tại HEAD `d8c18958` với toolchain ghim `1.100.0`. |

- Build: `RUSTUP_TOOLCHAIN=1.100.0 cargo build --release -p vis-cli --bin vis -j2`, `BUILD_RC=0`, 1m25s. Log `/home/ps/vislogs/st383b-build-B.log` sha256 `87b770dd16415dd07efb456d8faaa73fe3147b2e95b8b2ac23231fee74a7ee86`.
- **Điểm đáng chú ý**: sha B **trùng hẳn** sha B của `ST-381a` (`d104bb94…`). Các commit sau `ST-381a` (`ST-382a..d`) chỉ đụa `vis-host-linux`/journal, không đổi binary `vis`. Vì vậy đây là **cùng cặp A/B** với `ST-381a`, chỉ khác điều kiện đo (lần này yên + pin CPU).
- Cả hai `vis 0.6.0`. `vis-bench` tự assert stdout đồng nhất giữa các mẫu và interp≡VM; **6/6 lượt `rc=0`, không ca nào lệch kết quả**.
- Phạm vi A→B gộp toàn bộ Sóng 68+69 (`ST-379a..d`, `ST-380a..d`), **không cô lập riêng `ST-379b`**; Δ (nếu có) không quy cho một thay đổi đơn lẻ.

## 2. Điều kiện máy — loadavg THẬT, pin CPU

- `nproc=12`, Linux/x86_64, Python 3.14.4. Pin **`taskset -c 6`** cho mọi lượt (core 6 có idle tích lũy cao nhất trong `/proc/stat`); con kế thừa affinity.
- Lệnh mỗi lượt: `taskset -c 6 ./bin/vis-bench --bin <A|B> --runs 5 --json` → 5 mẫu/engine/chương trình (cộng 1 warmup không tính). Trật tự đan xen **A1,B1,A2,B2,A3,B3** = 3 vòng × 5 mẫu = **15 mẫu/engine/chương trình**.
- Loadavg `/proc/loadavg` (1/5/15 phút) đọc trực tiếp trước/sau từng lượt:

| thời điểm | loadavg | ghi chú |
|---|---|---|
| trước A1 | `1.42 2.24 3.48` | máy yên |
| sau A1 / sau B1 | `1.39 2.22 3.47` / `1.39 2.22 3.47` | phẳng |
| sau A2 / sau B2 | `1.51 2.23 3.47` / `1.47 2.21 3.45` | dao động ≤0,12 |
| sau A3 / sau B3 | `1.47 2.21 3.45` / `1.43 2.19 3.44` | phẳng |
| cuối | `1.43 2.19 3.44` | không có spike (khác hẳn lượt pin của `ST-381a` vọt `2.63 → 9.75`) |

- `ps` trước/sau: **không có** `cargo`/`nextest`/`rustc`/`vis-diff`/`vis-gate` đang chạy. Chỉ có `opencode` ~3,2% CPU, `tailscaled` 0,7%, `firefox` 0,5% (đều không nằm trên core 6) và một process `sleep 180` giám sát của luồng khác (CPU ~0%). Xem caveat §4.
- Đĩa: 17G → 14G sau build+gate; **không lúc nào < 5G** (ngưỡng dừng).

## 3. Số đo trung thực (ms)

`A_comb`/`B_comb` = median của 3 median vòng. `Δ = B − A`, `Δ% = Δ/A`. `runtime` = `vis run --time` (không gồm parse/tyck/codegen); `wall_med` = cả tiến trình (có `--no-cache`).

| program | engine | A_comb | B_comb | Δ (ms) | Δ% | A (3 vòng) | B (3 vòng) |
|---|---|---:|---:|---:|---:|---|---|
| opt-bench | interp | 70.000 | 70.000 | +0.000 | +0.0% | 69/70/70 | 71/70/70 |
| opt-bench | vm | 56.000 | 56.000 | +0.000 | +0.0% | 55/56/56 | 56/55/56 |
| trim-matches | interp | 43.000 | 42.000 | −1.000 | −2.3% | 43/45/42 | 43/42/42 |
| trim-matches | vm | 37.000 | 37.000 | +0.000 | +0.0% | 37/37/37 | 37/37/37 |
| mapbench | interp | 69.000 | 68.000 | −1.000 | −1.4% | 68/69/69 | 68/68/68 |
| mapbench | vm | 66.000 | 66.000 | +0.000 | +0.0% | 66/66/67 | 66/67/66 |
| listbench | interp | 46.000 | 46.000 | +0.000 | +0.0% | 47/46/46 | 47/46/46 |
| listbench | vm | 25.000 | 25.000 | +0.000 | +0.0% | 25/25/25 | 25/25/25 |
| writebench | interp | 4.000 | 4.000 | +0.000 | +0.0% | 4/4/4 | 4/4/4 |
| writebench | vm | 2.000 | 2.000 | +0.000 | +0.0% | 2/2/2 | 2/2/2 |

| program | engine | A wall_med | B wall_med | Δ (ms) | Δ% |
|---|---|---:|---:|---:|---:|
| opt-bench | interp | 73.321 | 74.191 | +0.870 | +1.2% |
| opt-bench | vm | 59.754 | 59.282 | −0.472 | −0.8% |
| trim-matches | interp | 48.349 | 48.352 | +0.003 | +0.0% |
| trim-matches | vm | 42.858 | 42.313 | −0.545 | −1.3% |
| mapbench | interp | 72.145 | 71.648 | −0.497 | −0.7% |
| mapbench | vm | 70.103 | 70.257 | +0.154 | +0.2% |
| listbench | interp | 49.986 | 50.557 | +0.571 | +1.1% |
| listbench | vm | 29.384 | 29.343 | −0.041 | −0.1% |
| writebench | interp | 7.305 | 7.267 | −0.038 | −0.5% |
| writebench | vm | 6.020 | 5.897 | −0.123 | −2.0% |

Tổng hợp 10 ca runtime: **0 ca Δ > +1%**, 2 ca `Δ < −1%` (`trim-matches/interp` −2,3%, `mapbench/interp` −1,4%), 8 ca `|Δ| ≤ 1%`. Khoảng Δ: **−2,3% .. +0,0%**.

## 4. Caveat (đọc cùng bảng)

1. **Độ phân giải**: `vis run --time` in số nguyên ms ⇒ 1 ms là đơn vị nhỏ nhất. Hai ca âm ở §3 đều đúng **1 ms** (một mẫu), nằm ngay tại ngưỡng phân giải; với `writebench` (2–4 ms) sai số tương đối còn lớn hơn. `wall_med` có sub-ms nhưng gồm codegen/parse, dấu Δ lẫn cả hai chiều (+1,2% .. −2,0%). Không coi 1 ms là tín hiệu có ý nghĩa.
2. **Spread giữa các vòng**: rất nhỏ (đa số 0–1 ms); riêng `trim-matches/interp` A có vòng 45 ms so với 42/43 ms — vẫn nằm trong cùng thang, không đảo dấu kết luận.
3. **Tiến trình nền**: còn một `sleep 180` giám sát của luồng khác và một phiên `tailscaled` ssh từ 17/11 (đều ~0% CPU, không trên core 6). Không có process nào >4% CPU; ghi lại để minh bạch, không giả định máy "hoàn toàn không tải".
4. **Phạm vi so sánh**: A/B cách nhau cả Sóng 68+69, không phải phép đo đơn biến; pin 1 core (bench vốn đơn luồng) nên không đại diện cho hành vi đa luồng. Kết quả này **chỉ nói về `bin/vis-bench`**, không thay thế micro A/B tại điểm nóng `CallBuiltin` của `ST-379b`.

## 5. Kết luận — trung thực

1. **Không có bằng chứng hồi quy.** Runtime của B không cao hơn A ở ca nào (Δ ≤ +0,0%); wall_time chênh ≤1,2% và dấu trộn lẫn. Đây là bằng chứng ủng hộ tiêu chí "(4) bench không hồi quy" của `VD-289` — nhưng A0 (`ST-383c/d`) mới là người quyết có đủ 4/4 hay không.
2. **Cũng không tuyên bố cải thiện có ý nghĩa.** Hai ca âm 1–1,4% nằm tại độ phân giải của đồng hồ, không đủ để khẳng định tăng tốc. Nói gọn: **trên bench tổng hợp này, không đo được khác biệt có ý nghĩa giữa A và B** — khác với `ST-381a` (nhiễu tải, dấu Δ trái ngược nhau), lần này phép đo sạch nhưng hiệu ứng vẫn dưới ngưỡng phát hiện.
3. **Không bịa số, không chọn mẫu đẹp**: 6 lượtJSON thô, log loadavg và stderr đều được lưu; bảng §3 lấy median của cả 3 vòng, kể cả vòng có outlier 45 ms.

## 6. Nghiệm thu / phạm vi / artifact

- `./vis-dev gate --fast`: **PASS** — `Summary [62.551s] 3989 tests run: 3989 passed, 4 skipped` (khớp baseline 3989), `--- fmt: OK`, `--- clippy: OK`, `--- rustdoc: OK`, `--- build: OK`, `--- L0 test: OK`, `GATE_RC=0`. Log `/home/ps/vislogs/st383b-gate-fast.log` sha256 `b1d58b5df8777eabd2565777c3cf4141f4761c08ece782b9181ea5ac3b3ce8b2`.
- Log bench tổng hợp `/home/ps/vislogs/st383b-bench.log` sha256 `f9c49d62b96b2ce83d46f59bf48c2167fbebdff009b957a3f83bf96f8b8a4de8` (loadavg, ps, rc, bảng số đo, caveat). JSON thô: `st383b-bench-{A1,B1,A2,B2,A3,B3}.json` sha lần lượt `ce64d69d`, `92c0e1ea`, `dc8692bb`, `9a74abfc`, `502c0953`, `842144ca`.
- **Không** chạy `vis-diff`/soak/fuzz (VD-289); **không** đụng `crates/`, `docs/`, sổ nợ, `QUEUE.md`, `bin/`; **không** tag, **không** mở/chuyển `ST-309`, **không** merge/push. Chỉ 1 tệp journal này trong repo.
- Ai tiếp theo: `ST-383c` cập nhật 4 tiêu chí thoát (không tự nâng Go nếu thiếu bằng chứng), `ST-383d` trình A0 hồ sơ Go/No-Go.
