<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết Sóng 83 Pha 2 (`ST-394c` + `ST-394d`, `VD-456`, 2026-12-01)

> **Áp dụng cho Builder (`Agent 2`)** trên `H_code 1.1.0` đóng băng tại **`f42c6c08`** (0 byte mã đổi sau `f42c6c08`).
> **Luật cứng tuyệt đối**:
> 1. **CẤM SỬA MÃ NGUỒN**: KHÔNG sửa bất kỳ tệp nào dưới `crates/`, `vis-host-linux/`, `vis-host-wasm/`, `bin/`, `test/`, `Cargo.toml`, `Cargo.lock`, `editors/`. (Nếu phát hiện lỗi thật ở bước nào → **DỪNG NGAY** và báo Agent 0 kèm log + exit code, không tự chế vá vòng vo.)
> 2. **KHÔNG CHẤM `DONE` KHI CHƯA ĐỦ BẰNG CHỨNG**: chỉ đánh dấu `ST-394c = DONE` khi đã có đủ **3/3 OS** (`ps` + `psvn` + `mps`) + WASI + bench + `st394c-prefreeze-v110.md`.
> 3. **KHÔNG RE-RUN ĐỂ CHE LỖI**: mỗi cổng OS chạy **1 lượt duy nhất**, đọc exit code thật từ tệp `.exit`, ghi `sha256sum` của từng log vào `/home/ps/vislogs/st394c-*.sha256`.
> 4. **CẤM TỰ CẮT TAG `v1.1.0`** và **CẤM VIẾT MÃ `v1.2.0`** (`ADR-004`/`ADR-005` đã được A0 ký `ACCEPTED` từ `VD-452`, nhưng chỉ mở mã SAU KHI A0 cắt tag `v1.1.0`).
> 5. **MỌI COMMIT MESSAGE BẮT BUỘC VIẾT TIẾNG VIỆT CÓ DẤU ĐẦY ĐỦ** (`AGENTS.md` §3).

---

## Đợt 2A — Chạy NGAY trên `ps` + `psvn` (KHÔNG cần chờ `mps`)

Chuẩn bị: tạo thư mục log `/home/ps/vislogs`, đồng bộ repo về `origin/main`, kiểm tra `git status --porcelain` rỗng và đĩa trống `> 5 GB` (nếu `< 10 GB` chạy `./bin/vis-gc-targets --apply` trước).

Chạy **TUẦN TỰ từng bước 1 → 9** (KHÔNG chạy song song bench với bất kỳ lệnh nào khác):

| Bước | Hạng mục | Lệnh chạy chính xác trên `ps` | Log & điều kiện ĐẠT |
|---|---|---|---|
| **1** | **Nền đo** | `git rev-parse HEAD && git status --porcelain && ./vis --version && df -h .` | `/home/ps/vislogs/st394c-baseline.log` — cây sạch (0 dòng), dòng cuối `./vis --version` là **`vis 1.1.0`**, xác nhận `git diff f42c6c08..HEAD -- crates/ bin/ test/ Cargo.toml Cargo.lock vis-host-wasm/` **rỗng**. |
| **2** | **`ps` Linux gate** | `./vis-dev gate --fast` | `/home/ps/vislogs/st394c-ps-gate-fast.log` (`.exit = 0`, `.sha256`) — `--- release: OK`, `--- rustdoc: OK`, `--- rules: OK`, `--- L0 test: OK`, ghi rõ số test pass/skip. |
| **3** | **`ps` targets + WASI** | `./bin/vis-targets` rồi `./bin/vis-targets --wasm` | `st394c-ps-targets.log` + `st394c-ps-wasm.log` (`.exit = 0`) — `FAIL=0`; WASI `sem 390/390`, `suite 28/28`, conformance **`400×2`** (`373 .out + 27 .trap`). |
| **4** | **`ps` differential** | `VIS_DIFF_N=100000 ./bin/vis-diff` | `st394c-ps-diff100k.log` (`.exit = 0`) — **`lech=0`**. |
| **5** | **`ps` staging thật** | `./bin/vis-release --out-dir /home/ps/vislogs/st394c-artifacts/vis-release --force` rồi `(cd /home/ps/vislogs/st394c-artifacts/vis-release && sha256sum -c SHA256SUMS && ./vis --version && ls -la)` | `st394c-ps-release.log` + `st394c-ps-release-verify.log` (`.exit = 0`) — `LICENSE-APACHE: OK`, `LICENSE-MIT: OK`, `vis: OK`, `./vis --version == vis 1.1.0`, **0 tệp `test-child`**. |
| **6** | **`ps` CSV E2E smoke** | `./test/csv-join-smoke.sh` | `st394c-ps-csv-smoke.log` (`.exit = 0`) — **`22/22 PASS`**. |
| **7** | **`ps` bảo mật & độ bền** | Chạy lần lượt 5 lệnh:<br>a) `cargo build -p vis-cli --bins` *(bắt buộc trước `security_it`)*<br>b) `VBC_FUZZ_CA=200000 cargo test -p vis-bytecode --test st309_fuzz_verify -- --nocapture`<br>c) `VS3_W5_MEASURE=1 cargo test -p vis-conformance --test worker_leak_it -- --nocapture`<br>d) `cargo test -p vis-host-linux --test landlock -- --nocapture`<br>e) `cargo test -p vis-host-native --test security_it -- --nocapture` | `st394c-ps-{fuzz-verify,worker-leak,landlock,security-it}.log` (mỗi lệnh `.exit = 0`) — `vi_pham=0`, `worker_leak_it 2/2`, `landlock 20/20`, `security_it 79/79`. |
| **8** | **`psvn` Windows lượt 1** | 1) Ghi HEAD hiện tại trên `psvn`, sync `psvn` về đúng commit `H_code` (`fetch origin --prune && checkout --detach <H> && reset --hard <H> && clean -fd`).<br>2) Chạy **1 lượt duy nhất**: `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st394c-psvn-gate.log -- ./vis-dev gate --fast`.<br>3) Đọc riêng tệp `.exit` trên `psvn` → `st394c-psvn-exit-read.log`.<br>4) Khôi phục `psvn` về HEAD trước khi đo (`st394c-psvn-restore.log`, `DIRTY=0`). | `st394c-psvn-gate.log` (`.exit = 0` lượt 1), `--- release: OK` **0 mục sai**, **0 flake `10053`**, `st289_version` PASS, ghi rõ số test pass/skip và `sha256` cả local lẫn máy đích. |
| **9** | **`ps` Bench yên tĩnh tuần tự** | **CHỈ CHẠY SAU KHI BƯỚC 1–8 XONG HẾT & `psvn` ĐÃ RESTORE.**<br>Kiểm `/proc/loadavg` 1-phút `< 2,0`. Chạy tuần tự 5 vòng đan xen **A1,B1,A2,B2,A3,B3,A4,B4,A5,B5** với `taskset -c 6 ./bin/vis-bench --runs 5 --json --bin <BIN>`:<br>• **A**: `/home/ps/vislogs/st390c-artifacts/vis-release/vis` (`vis 1.0.0`, nếu còn; nếu không có thì dùng `/home/ps/vislogs/st379b-vis-A` và ghi rõ).<br>• **B**: `/home/ps/vislogs/st394c-artifacts/vis-release/vis` (`vis 1.1.0` từ Bước 5).<br>Tổng hợp bảng 10 ô (`A_comb`, `B_comb`, `Δ ms`, `Δ%`, Q4 fail) ra `st394c-bench-aggregate.txt`. | `st394c-bench.log` + `st394c-bench-aggregate.txt` + JSON thô `st394c-bench-{A1..A5,B1..B5}.json` — mọi lượt `loadavg < 2,0`, `rc = 0`, **0/10 ca vi phạm Q4** (đồng thời `> +2,0%` và `> +2 ms`). |

> **Nếu sau Bước 9 mà `mps` VẪN BẬN**: ghi tóm tắt các số đo thật + sha256 vào `/home/ps/vislogs/st394c-part1-summary.md` (**KHÔNG** tạo commit sửa mã, **KHÔNG** chấm `ST-394c = DONE`), báo cáo kết quả Đợt 2A cho chủ dự án và **DỪNG SẠCH chờ `mps` rảnh**.

---

## Đợt 2B — Chạy NGAY KHI `mps` RẢNH (Hoàn tất `ST-394c` + `ST-394d`)

| Bước | Hạng mục | Lệnh / đầu ra bắt buộc | Điều kiện ĐẠT |
|---|---|---|---|
| **10** | **`mps` macOS lượt 1** | 1) Ghi HEAD hiện tại trên `mps`, sync `mps` về đúng commit `H_code` (`fetch origin --prune && checkout --detach <H> && reset --hard <H> && clean -fd`).<br>2) Chạy **1 lượt duy nhất**: `./bin/vis-remote mps --require-clean --log /home/ps/vislogs/st394c-mps-gate.log -- ./vis-dev gate --fast`.<br>3) Đọc riêng tệp `.exit` trên `mps` → `st394c-mps-exit-read.log`.<br>4) Khôi phục `mps` về HEAD ban đầu (`st394c-mps-restore.log`, `DIRTY=0`). | `st394c-mps-gate.log` (`.exit = 0` lượt 1), `--- release: OK`, `st289_version` PASS, ghi rõ số test pass/skip và `sha256` local + máy đích. |
| **11** | **Nộp nhật ký `ST-394c`** | Tạo `agent/JOURNAL/st394c-prefreeze-v110.md` theo đúng cấu trúc [`agent/JOURNAL/st390c-prefreeze-v100.md`](st390c-prefreeze-v100.md) (đủ bảng 3 OS, `.exit` thật, `sha256`, WASI, staging, bảo mật, bench 10 ô, caveat trung thực). Commit riêng bằng **tiếng Việt có dấu**: `[ST-394c] nhật ký Pre-Freeze 3-OS v1.1.0 lượt 1 và bench yên tĩnh`. | `git diff --check` sạch, `git diff f42c6c08..HEAD -- crates/ bin/ test/ Cargo.toml Cargo.lock vis-host-wasm/` **vẫn rỗng**. |
| **12** | **Nộp `R44` + `tag-v110.md` (`ST-394d`)** | 1) Tạo `agent/reports/R44-viscript.json` (theo khuôn `R43-viscript.json`: `round: 44`, `head` đầy đủ, phủ đủ 679 hàng QUEUE với `ST-394c`/`ST-394d = DONE`) và `agent/reports/R44-viscript.md`.<br>2) Tạo `agent/JOURNAL/tag-v110.md` theo khuôn [`agent/JOURNAL/tag-v100.md`](tag-v100.md) (điền số đo thật từ Bước 1–10; **giữ phiếu A0 Q1–Q6 TRỐNG `[ ]`**).<br>3) Cập nhật `agent/QUEUE.md` (`ST-394c` + `ST-394d` → `DONE`) trong commit `[ST-00]` riêng.<br>4) Xác minh máy: `python3 test/report/check_report.py --n 44` (PASS **42 báo cáo / 679 hàng QUEUE**), `./vis-dev rules` (`--- rules: OK`), `./bin/vis-dag-check` (`OK`), `git diff --check`.<br>5) Commit **tiếng Việt có dấu** (`[ST-394d]` và `[ST-00]` tách riêng) rồi `git push origin main`. | `check_report.py --n 44` PASS, `./vis-dev rules` OK, đẩy sạch lên `origin/main`. |
| **13** | **DỪNG CỨNG** | **DỪNG NGAY** và gửi báo cáo kèm commit hash, bảng 3-OS + bench + sha256 cho chủ dự án chuyển A0 kiểm chứng Q1–Q6 và **ký cắt tag annotated `v1.1.0`**. | **0** tag tự cắt, **0** dòng mã `v1.2.0`. |
