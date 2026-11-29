# ST-381a — bench A/B toàn diện `bin/vis-bench` release (VD-424 §1)

- Ngày: 2026-11-29 · Builder Agent 2 · worktree `/home/ps/viswt/st381a`, nhánh `plan/st381a`
- Nền: `main` `166e55b8` (một bước trước HEAD nhánh `2b79b257` = `[ST-00]` chốt Sóng 69/mở Sóng 70). KHÔNG đụng repo chính, KHÔNG merge/push/tag.
- Mục tiêu: so nền **trước Sóng 68** với mã hiện hành (sau Sóng 68 + 69) bằng `bin/vis-bench` trên binary release; **ghi số đo trung thực**, không tự tuyên bố cải thiện/hồi quy.

## 1. Nền A / nền B — nguồn gốc và đối chiếu

| | binary | sha256 | nguồn |
|---|---|---|---|
| **A** (trước Sóng 68) | `/home/ps/vislogs/st379b-vis-A` | `1d9e92887d2ea24775cd7da18bf0f53b560794ba3e64ffa4f159ec2699a92501` | binary release dựng từ `main ea850c59` (nền mở Sóng 68, **trước** mọi mã Sóng 68). Sha khớp journal `ST-379b` (`Bench A … sha 1d9e9288…`) — có sẵn, không cần checkout lại. |
| **B** (hiện hành) | `target/release/vis` | `d104bb948e3759b259fac7f53dc851a390e3ef5c6a1dff01eb75bf7db6ca8d1c` | dựng tại HEAD `2b79b257fe98c7a9a8d3a8154afa9e9a2df50521`, gồm mã Sóng 68 (`ST-379a..d`) + Sóng 69 (`ST-380a..d`). |

- Toolchain ghim **1.100.0** (`RUSTUP_TOOLCHAIN=1.100.0`, wrapper `/home/ps/scripture/bin/cargo` → `~/.cargo/bin/cargo`), đúng `rust-toolchain.toml`/`rust-version`.
- Build: `cargo build --release -p vis-cli --bin vis -j2` (**jobs=2**), `BUILD_RC=0`, 1m42s. Log `/home/ps/vislogs/st381a-build-B.log` sha256 `f69fc1339416873178b236725323f71f842bfcaf660ed516ae9ddb0a74369e9d`.
- Cả A và B đều `vis 0.6.0`; `vis-bench` tự assert stdout đồng nhất interp≡VM và giữa các mẫu (mọi lần chạy đều `rc=0`, không ca nào lệch kết quả).
- **Phạm vi A/B**: A→B gộp *toàn bộ* Sóng 68 + 69, không cô lập một thay đổi đơn lẻ. Ngoài `ST-379b` (VM `CallBuiltin`) còn có automation rustdoc, worker (HOLD), `int`/`float`, pattern prefix, LSP — nên Δ nếu có cũng không quy cho riêng VM.

## 2. Điều kiện máy

- `nproc=12`, Linux/x86_64, Python 3.14.4, CPU **không pin** ở lượt chính.
- Loadavg `/proc/loadavg` (1/5/15 phút) quan sát quanh các lượt:
  - lượt chính A1/B1/A2/B2: `2.80 3.05 4.24` → `2.83 3.05 4.22` (ổn định nhưng có 2–6 tiến trình chạy).
  - lượt pin `taskset -c 2`: `2.63 2.98 4.17` → **9.75 4.82 4.72** (spike lớn giữa chừng), kết thúc `8.87 4.79 4.71`; sau đó vẫn `9.26 7.11 5.62`.
- Có các luồng agent khác (`ST-381b/c/d`) đang chạy đồng thời (gate/remote/build) — `ps` không thấy một process đơn nào >4% CPU ⇒ tải là nhiều process ngắn hạn, khó tách khỏi phép đo.
- Đĩa: 17G → 16G (sau build B) → 14G → **12G** (sau gate). **Không lúc nào < 5G** (ngưỡng dừng).

## 3. Số đo trung thực — lượt chính (không pin, đan xen A,B,A,B, `--runs 5`)

`A_comb`/`B_comb` = median của hai lượt đan xen (A1,A2 / B1,B2). `runtime` = `vis run --time` (không gồm parse/tyck/codegen); `wall_med` = cả tiến trình (có `--no-cache`).

| program | engine | A_comb (ms) | B_comb (ms) | Δ (ms) | Δ% |
|---|---|---:|---:|---:|---:|
| opt-bench | interp | 79.000 | 72.500 | −6.500 | −8.2% |
| opt-bench | vm | 53.500 | 63.500 | +10.000 | +18.7% |
| trim-matches | interp | 44.000 | 43.000 | −1.000 | −2.3% |
| trim-matches | vm | 42.500 | 37.000 | −5.500 | −12.9% |
| mapbench | interp | 58.000 | 64.000 | +6.000 | +10.3% |
| mapbench | vm | 61.000 | 78.500 | +17.500 | +28.7% |
| listbench | interp | 42.500 | 64.000 | +21.500 | +50.6% |
| listbench | vm | 25.000 | 34.500 | +9.500 | +38.0% |
| writebench | interp | 4.000 | 5.500 | +1.500 | +37.5% |
| writebench | vm | 3.000 | 4.000 | +1.000 | +33.3% |

| program | engine | A wall_med (ms) | B wall_med (ms) | Δ (ms) | Δ% |
|---|---|---:|---:|---:|---:|
| opt-bench | interp | 82.454 | 75.732 | −6.722 | −8.2% |
| opt-bench | vm | 56.749 | 66.733 | +9.984 | +17.6% |
| trim-matches | interp | 49.524 | 48.873 | −0.651 | −1.3% |
| trim-matches | vm | 48.395 | 43.030 | −5.365 | −11.1% |
| mapbench | interp | 61.225 | 67.934 | +6.710 | +11.0% |
| mapbench | vm | 64.428 | 82.267 | +17.839 | +27.7% |
| listbench | interp | 46.179 | 68.095 | +21.916 | +47.5% |
| listbench | vm | 29.059 | 39.272 | +10.212 | +35.1% |
| writebench | interp | 7.349 | 8.867 | +1.518 | +20.6% |
| writebench | vm | 6.304 | 7.184 | +0.880 | +14.0% |

Mẫu lẻ (ms, `median / p90 / min / max`) lưu đầy đủ trong log; ví dụ `opt-bench/vm`: A1 `52/63/50/63`, A2 `55/63/53/63`, B1 `51/56/50/56`, B2 `76/76/58/76`. **B2 cao đồng loạt ở mọi program/engine** — dấu hiệu nhiễu tải, không phải tín hiệu hồi quy riêng của B.

## 4. Lượt xác nhận có pin CPU — bị nhiễu, KHÔNG dùng để kết luận

`taskset -c 2`, `--runs 10`, đan xen A,B,A,B,A,B. Trong lượt này loadavg vọt `2.63 → 9.75`; median từng lần chạy dao động 2–4× (vd `opt-bench/interp` A = `67 / 211 / 142` ms, B = `207 / 238 / 74` ms). Bảng dưới chỉ để **minh chứng mức độ nhiễu**, không phải kết quả hiệu năng:

| program | engine | A_comb (ms) | B_comb (ms) | Δ% | spread A (ms) | spread B (ms) |
|---|---|---:|---:|---:|---|---|
| opt-bench | interp | 142.000 | 207.000 | +45.8% | 67 / 211 / 142 | 207 / 238 / 74 |
| opt-bench | vm | 79.000 | 172.000 | +117.7% | 79 / 163.5 / 58.5 | 172 / 199.5 / 60 |
| trim-matches | interp | 48.000 | 109.500 | +128.1% | 45 / 96 / 48 | 109.5 / 143 / 48 |
| trim-matches | vm | 41.000 | 86.500 | +111.0% | 37 / 84.5 / 41 | 86.5 / 110 / 35.5 |
| mapbench | interp | 66.000 | 175.500 | +165.9% | 58 / 192.5 / 66 | 175.5 / 200 / 56.5 |
| mapbench | vm | 176.000 | 166.000 | −5.7% | 176 / 204.5 / 68.5 | 166 / 252 / 62.5 |
| listbench | interp | 118.000 | 111.000 | −5.9% | 123.5 / 118 / 41 | 111 / 174 / 37 |
| listbench | vm | 73.000 | 37.000 | −49.3% | 73 / 79 / 26 | 43 / 37 / 22 |
| writebench | interp | 12.500 | 5.500 | −56.0% | 12.5 / 13 / 4 | 6.5 / 5.5 / 3 |
| writebench | vm | 13.000 | 4.000 | −69.2% | 13 / 13.5 / 3 | 5 / 4 / 2 |

## 5. Kết luận — trung thực, KHÔNG tự tuyên bố cải thiện

1. **Không có tín hiệu định lượng đáng tin cậy.** Dấu Δ ở lượt chính lẫn lộn (−8,2% đến +50,6%); hai lượt đan xen cho dấu **ngược nhau** ở nhiều ca (vd `writebench/interp` lượt chính B chậm hơn +37,5%, lượt pin B nhanh hơn −56%; `listbench/interp` +50,6% so −5,9%). Đây là đặc trưng của nhiễu tải, không phải hồi quy hay tăng tốc có thật.
2. **Không khẳng định cải thiện cũng không khẳng định hồi quy.** Dữ liệu này chỉ đủ để nói "không đo được khác biệt có ý nghĩa trên `bin/vis-bench` trong điều kiện máy hiện hành". Không bịa số, không chọn lọc mẫu đẹp.
3. **Đối chiếu lịch sử**: `ST-379b` đã ghi nhận chính công cụ này `nhiễu tải → không khẳng định cải thiện`; bằng chứng tăng tốc duy nhất từ Sóng 68 là **micro A/B đan xen tại điểm nóng** (`std.str.upper` 74→64 ms, `−13,5%`; `str(42)` 49→46 ms, `−6,1%`, log `st379b-micro-ab-fair.log`). Báo cáo này **không** dùng lại con số đó làm kết quả của riêng task ST-381a; nó chỉ là ngữ cảnh đã được A0 chốt ở VD-422.
4. **Khuyến nghị cho A0/ST-381c**: nếu cần tiêu chí "bench không hồi quy" (VD-419 §4.3), phải đo lại trong khung máy yên tĩnh (ngoài giờ các luồng khác, CPU pin, lặp ≥5 lần) hoặc dùng micro-benchmark nhắm đúng `CallBuiltin` như `ST-379b`; không dùng bảng nhiễu ở §3/§4 làm bằng chứng chốt.

## 6. Nghiệm thu / phạm vi

- `./vis-dev gate --fast`: **PASS** — `Summary 3989 tests run: 3989 passed, 4 skipped` (khớp baseline 3989), `--- rustdoc: OK`, clippy OK, R1..R9 OK, L0 OK, `GATE_RC=0`. Log `/home/ps/vislogs/st381a-gate-fast.log` sha256 `12dc687c51a77bd427262f79b5d0f76af9c21833eb87eed5c73f565e45debdb3`.
- Log bench tổng hợp `/home/ps/vislogs/st381a-bench.log` sha256 `176058ec599550e5923bd9e1db6bf9bfdb1ea2068e1551ac63d61dc8ef59ba92` (chứa cả lượt chính lẫn lượt pin + caveat). Các JSON thô `st381a-bench-{A1,B1,A2,B2,P-A1,P-B1,P-A2,P-B2,P-A3,P-B3}.json` lưu cùng thư mục.
- **Không** chạy `vis-diff` (không đổi mã), **không** soak/fuzz (VD-289), **không** đụng `crates/`, `docs/`, sổ nợ, `QUEUE.md`, `bin/`. **Không** tag, **không** mở/chuyển `ST-309`, **không** merge/push.
- Dọn: Binary B nằm trong `target/` (gitignore); baseline A là artifact ngoài repo. Không tạo worktree/nhánh mới.
