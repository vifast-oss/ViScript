<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-339b — repro-first `#61`: `vis test` dùng `--no-cache` — **đúng thiết kế, không tái lập lỗi**

- **Nhánh** `plan/st339b`, worktree `/home/ps/viswt/st339b`, HEAD
  `243f52a658fc5366c52a87fe375c7caaf4c34844` (`[ST-00] VD-338: chot Song 27 (dong #22/#47,
  so 45/150) + VD-339 mo Song 28`). Nền theo lệnh: `main` `8b536174`; `main` hiện hành
  `deeb15fe` (`[REVIEW] merge ST-339d: docs HEAD 8b536174`) với `merge-base(HEAD, main) = HEAD`
  ⇒ worktree đứng ở cha của mốc nền (cùng mẫu các lát repro-first trước). **Không** đụng repo
  chính, **không** merge/push/tag, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` /
  `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — `gate` xác nhận 2 case âm “bị bắt”), `git status --porcelain` và
  `git diff --stat` rỗng trước khi commit.
- **Môi trường**: `PATH=/home/ps/.cargo/bin:$PATH` ⇒ `rustc 1.100.0 (0ef1bc386)` /
  `cargo 1.100.0 (3acc79c0c)` (khớp `rust-toolchain.toml`; `/usr/bin/cargo` là 1.93.1 nên
  **không** dùng). `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/st339b-tmp` (đĩa, riêng — `/tmp` là tmpfs 5,1 G), `LC_ALL=C.UTF-8`.
  Đĩa đầu **15 G** → cuối **12 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`), `BUILD_EXIT=0`
  (`/home/ps/vislogs/st339b-build.log`, sha256
  `aff29e143fed561798e2009fe191b11af24dc90e0c134a5460724568423cb45a`). Binary lúc repro:
  `/home/ps/viswt/st339b/target/debug/vis`, sha256
  `decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`.

## 1. Ca tối thiểu — `vis test` 2 lần cùng tệp (script `/home/ps/vislogs/st339b-repro-61.sh`)

Fixture ngoài repo `/home/ps/vislogs/st339b-tmp/repro61.vis`: `test fn tinh_tong(): assert 1 + 1 == 2`.
Cache cô lập bằng `XDG_CACHE_HOME=/home/ps/vislogs/st339b-tmp/xdg61` (xoá trước khi chạy).

| Ca | Lệnh | Exit | stdout | stderr |
|---|---|---|---|---|
| 1 | `vis test <tệp>` (mặc định, interp) | **0** | `TAP version 13` / `1..1` / `ok 1 - tinh_tong` | rỗng |
| 2 | `vis test <tệp>` (lần 2, cùng tệp) | **0** | y hệt ca 1 | rỗng |
| 3 | `vis test --vm <tệp>` (đường VM) | **0** | y hệt ca 1 | rỗng |
| 4 | `vis test --vm <tệp>` (lần 2, cùng tệp) | **0** | y hệt ca 1 | rỗng |

**Kiểm flag mặc định `--no-cache`**: sau 4 lần chạy, `find $XDG_CACHE_HOME -type f` ⇒
`SO_TEP_CACHE=0` — dù chạy VM 2 lần, **không một tệp bytecode cache nào được ghi** ⇒ `--no-cache`
có hiệu lực trên đường VM (không phải chỉ nằm tronghelp). Không có cache ấm để “nhiễu” ca test.

**Kiểm có cờ bật cache ấm không (`vis test --help`)**: usage in ra
`dùng: vis test [--vm] [--strict-caps] [--timeout …] [--json] [--json-out …] [--filter …]
[--fail-fast] [--list] [--repeat …] [--shuffle …] [--shard …] [--jobs …] [--slowest …]
[thư mục|tệp]` — **không có** `--cache`/`--warm`/`--no-cache`. Thử trực tiếp:
- `vis test --cache <tệp>` ⇒ `vis test: không hỗ trợ cờ \`--cache\``, exit **2**.
- `vis test --no-cache <tệp>` ⇒ `vis test: không hỗ trợ cờ \`--no-cache\``, exit **2**.

Log đầy đủ stdout/exit + sha binary: `/home/ps/vislogs/st339b-repro-61.log` (sha256
`e676d6cbf984420b18c37dfcc644d4d02cf56604bf01516396dfff3c5cced8d9`).

**Kết luận repro — không tái lập lỗi**: `#61` mô tả đúng hành vi hiện tại và đó là **thiết kế có
chủ đích**, không phải lệch/cần vá:
1. `vis test` mặc định chạy **interp** (`vis run`, không liên quan cache bytecode — VD-56); chỉ
   khi truyền `--vm` thì runner **bắt buộc** thêm `--no-cache`. Đây là cơ chế có ghi chú rõ ở
   `crates/vis-cli/src/vistest.rs:9` (“`--vm` chạy đường VM (`--no-cache`)”) và được cắm ở
   **cả hai** nhánh ca: `vistest/ca.rs:64-73` (`test fn` → bản sao tạm, `vis run [--vm --no-cache]`)
   và `vistest/tien_trinh.rs:63-73` (fixture `.out/.err`, `vis run --tap [--vm --no-cache]`).
2. Mục đích “để tránh cache ảnh hưởng” (R14 §5 / `agent/SO-NO.md:148`) được **chứng minh bằng
   quan sát** `SO_TEP_CACHE=0`: cache bị tắt thật, nên kết quả test không phụ thuộc artefact cũ.
3. “Chưa có chế độ test cache ấm” là **giới hạn có chủ đích**, không phải hỏng: `vistest/run.rs:11`
   (usage) và `:53-271` (bảng cờ) không định nghĩa cờ bật cache; mọi cờ lạ đều bị từ chối
   (`run.rs:266-268` ⇒ exit 2). Thêm chế độ cache ấm là **tính năng mới** cần A0 duyệt, không phải
   sửa lỗi runner.

Blast radius = **0** (0 dòng mã đổi) ⇒ **không HOLD**, không mở lane/sửa runner theo lệnh VD-289.

## 2. Đọc mã giải thích (không sửa)

- `crates/vis-cli/src/vistest.rs:2-9` — mô tả `vis test`: TAP, `--vm` ⇒ đường VM với `--no-cache`.
- `crates/vis-cli/src/vistest/ca.rs:45-90` `chay_mot_lan` — ghi bản sao `vis-test-{pid}-{đơn_vị}/t.vis`,
  lắp `run` → `strict` → `if vm { "--vm" "--no-cache" }` → tệp; exit 0 ⇒ ok, ngược lại lấy chẩn đoán.
- `crates/vis-cli/src/vistest/tien_trinh.rs:57-74` `chay` — cùng cờ cho fixture (có `--tap`).
- `crates/vis-cli/src/vistest/run.rs:24-51,53-271` — parse cờ; không có cờ cache ấm; `-h/--help`
  trả `usage()`, cờ lạ ⇒ “không hỗ trợ” + exit 2.
- `crates/vis-cli/src/cli/run_cmd.rs:85-86` — `vis run` bật cache **mặc định**, `--no-cache` là cờ tắt;
  `vistest` chủ động truyền cờ này cho đường VM để tách test khỏi cache.
- `agent/reports/R14-viscript.md:96-97` + `agent/SO-NO.md:148` — nợ `#61` ghi dạng mô tả thiết kế
  (“để tránh cache ảnh hưởng; chưa có chế độ test cache ấm”), trạng thái `mở`. Không có VD nào
  trong `agent/DECISIONS.md` đảo ngược thiết kế này (`grep 'SO-NO\|no-cache'` chỉ ra các VD liên
  quan tới cache `run`, không đổi runner `test`).

## 3. Cổng xác nhận (log `/home/ps/vislogs/st339b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0` | `aff29e143…cb45a` (`st339b-build.log`) |
| Repro 4 ca + help + thử cờ + đếm tệp cache | 4/4 exit 0, `SO_TEP_CACHE=0`, `--cache`/`--no-cache` exit 2 | `e676d6cb…ed8d9` (`st339b-repro-61.log`) |
| `./vis-dev gate --fast` — **lần 1** | `GATE_EXIT=1`: flake `vd270_test_jobs::timeout_giet_cay_chau_giu_ong` (`cháu … vẫn sống sau 500 ms`, `crates/vis-cli/tests/cli_it/vd270_test_jobs.rs:520`); dừng ở 571/3956 | `dde82a5e…8555e` (`st339b-gate.log`) |
| `./vis-dev gate --fast` — **lần 2** (cùng env) | **PASS exit 0** — `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, self-test case âm OK (2 case R8 bị bắt), `build: OK`, `doc-examples: OK`, nextest **3956 passed / 4 skipped**, `--- L0 test: OK`, `vis-dev gate --fast: PASS` | `8aaa4cd0…f50a` (`st339b-gate2.log`) |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A (VD-289) | — |

Flake lần 1 là transient đo thời gian dọn cây tiến trình (`kill -0` cháu sau 500 ms) khi nextest
chạy song song 3956 ca; chạy riêng ca đó **3/3 xanh** (1,24 s/ca), không đổi mã, không mở nợ từ
flake này. Lần 2 xanh Same-Env. Clippy nằm trong `gate --fast` — không chạy riêng. Không soak /
fuzz / diff 100k (VD-289 chế độ Phát triển Kiến trúc). R8 **39/40** (39 tệp `.rs` cấp 1 trong
`crates/*/tests/` + `vis-host-linux/tests/`, 0 tệp mới).

## 4. Đề xuất Agent 0 (không tự áp)

**Đóng nợ `#61` dạng “đúng thiết kế”** trong `agent/SO-NO.md:148`
(`| 61 | \`vis test\` dùng \`--no-cache\` (ST-89) … | R14 §5 | mở |`). Căn cứ:
- `vis test` mặc định chạy interp; khi `--vm` thì runner luôn thêm `--no-cache` — có chú thích
  thiết kế tại `vistest.rs:9` và cắm ở `ca.rs:71` + `tien_trinh.rs:70`.
- Quan sát `SO_TEP_CACHE=0` sau 4 lần chạy chứng minh cache bị tắt thật ⇒ test không bị artefact
  caching nhiễu, đúng mục đích dòng nợ ghi.
- `vis test --help` không có cờ cache ấm; `--cache`/`--no-cache` đều bị từ chối exit 2 — “chưa có
  chế độ test cache ấm” là giới hạn có chủ đích, không phải lỗi. Nếu A0 muốn chế độ cache ấm cho
  test, đó là **tính năng mới** (cờ CLI + test + cập nhật tài liệu), cần mở nợ/task riêng; không
  gộp vào lát repro này.

Gợi ý dòng sổ: *“đóng ở ST-339b (`VD-…`): đúng thiết kế — `vis test` dùng interp mặc định, `--vm`
luôn kèm `--no-cache` (`vistest.rs:9`, `ca.rs:71`, `tien_trinh.rs:70`) để test không dính bytecode
cache (quan sát 0 tệp cache sau 4 lần chạy); chưa có chế độ test cache ấm là giới hạn có chủ đích,
không phải lỗi; journal + gate 3956/3956 (4 skip), 0 đổi mã, R8 39/40”*.

**Lưu ý trung thực cho A0**: lát này **không** thêm cờ cache ấm, **không** sửa runner, **không**
tự sửa `SO-NO.md`/`DECISIONS.md`/`QUEUE.md`; chỉ chứng minh trạng thái hiện tại khớp thiết kế.
Builder không merge/push/tag.
