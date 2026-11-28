<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-338a — Repro-first `#22`: server **đã phục vụ song song** ⇒ **không tái lập lỗi**

- **Nhánh** `plan/st338a`, worktree `/home/ps/viswt/st338a`, nền `main` `11daa587`
  (`[ST-00] QUEUE: them 4 hang ST-338a..d (VD-337)`). Checkout ban đầu tại `421a4d3a`
  (`[ST-00] VD-336: chot Song 26 …`); đã `merge --ff-only main` tới `c4ad9174` — chỉ **docs-only**
  (2 commit `ST-338d`: `ACTIVE/ROADMAP/STATE` cập nhật HEAD + journal), **0 tệp mã đổi**
  (`git diff --name-only 11daa587..HEAD | grep -E '\.(rs|vis|vish)$'` → rỗng) ⇒ binary repro build
  tại `421a4d3a` vẫn đúng mã. Cây sạch trước/sau. **Không** đụng repo chính, **không** merge vào
  `main`, **không** push.
- **Lane**: journal này + `/home/ps/vislogs/st338a-*.log` (ngoài repo, R7).
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ
  (`agent/SO-NO.md` giữ `#22` nguyên trạng để A0 đóng), **không** cập nhật QUEUE.
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`,
  `cargo 1.100.0 (3acc79c0c)`) qua `PATH="$HOME/.cargo/bin:$PATH"`; `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st338a-tmp` (**đĩa**, không phải tmpfs
  `/tmp`), `CARGO_TARGET_DIR=/home/ps/vislogs/st338a-target`. Đĩa đầu/cuối **19 G → 12 G**
  (> ngưỡng dừng 5 G).

## 1. Repro (binary debug trong worktree)

Build: `cargo build -p vis-cli --bin vis -j2 --offline` → `BUILD_EXIT=0`
(log `/home/ps/vislogs/st338a-build.log`). Binary
`/home/ps/vislogs/st338a-target/debug/vis`, sha256
**`bb99844fa85f6ee3f068b2891c4acf8bd9e31551b951619a1fe4dea102385b4c`**.

**Ca tối thiểu** — script project ngoài repo `/home/ps/vislogs/st338a-work/` (R7):

- `server.vis`: `net.listen("127.0.0.1:0")` → ghi addr ra tệp → **`spawn` hai async task**
  (`phuc_vu(l, "A", …)` và `phuc_vu(l, "B", …)`) **cùng `accept_timeout` trên MỘT listener**;
  mỗi task `net.read` rồi `fs.write` một **tệp mốc** ngay khi xong (stdout của CLI được đệm tới
  lúc exit nên mtime tệp là phép đo tin cậy).
- `drive.py`: client **A nối trước nhưng giữ im lặng** (task A block trong `net.read(c,64,2000)`);
  sau **100 ms** client **B nối + gửi `BBB`**. Đo mtime 2 tệp mốc.
  - Nếu **tuần tự**: B chỉ được phục vụ **sau** A hết timeout 2000 ms ⇒ mtime B ≈ 2000 ms.
  - Nếu **song song**: B được phục vụ ≈ 100 ms, A ở ≈ 2000 ms.
- Chạy **cả hai đường**: `vis run` (interp) + `vis run --vm --no-cache` (VM).

| Đường | Log | exit | mốc A (`mtime`) | mốc B (`mtime`) | Kết luận |
|---|---|---|---|---|---|
| interp | `/home/ps/vislogs/st338a-repro-interp.log` | **0** | `A: Err(quá thời gian chờ dữ liệu từ \`C1\` sau 2000 ms)` @ **2014 ms** | `B: Ok(BBB)` @ **112 ms** | **CONCURRENT** |
| VM | `/home/ps/vislogs/st338a-repro-vm.log` | **0** | `A: Err(quá thời gian chờ dữ liệu từ \`C1\` sau 2000 ms)` @ **2014 ms** | `B: Ok(BBB)` @ **112 ms** | **CONCURRENT** |

stdout (đệm lúc exit, cả hai đường byte-bằng): `SRV B: Ok(BBB)` / `SRV A: Err(quá thời gian … 2000 ms)`;
**stderr rỗng**. Tổng hợp (sha binary + stdout/stderr/exit + phương pháp):
`/home/ps/vislogs/st338a-repro-final.log`.

**B được phục vụ lúc 112 ms — trước khi A hết timeout 2000 ms ~1,9 s.** Đây là bằng chứng trực
tiếp server ViScript **không còn phục vụ tuần tự một client**: trong lúc task A treo trong `read`,
reactor vẫn nhận kết nối B và chạy task B.

## 2. Kết luận: **đúng thiết kế / hết hạn — KHÔNG tái lập lỗi**

`#22` (`SO-NO.md:109`, nguồn `R11 §5 + R12 §5`, còn `mở`) là **nợ từ thế hệ net cũ** (thời ST-63/65),
đã bị thay thế bởi kiến trúc frame/reactor + `spawn` hiện hành. Năm nguồn độc lập khớp phép đo:

1. **`crates/vis-cli/src/cli/run_cmd.rs:419-435`**: `vis run` cài `AsyncNet` thật làm
   `FrameReactorBackend` (`async_backend = Some(async_rc)`) cho **cả hai** đường interp/VM —
   không phải reactor giả.
2. **`crates/vis-host-native/src/async_net/mod.rs:4,51`**: dùng **`mio` (epoll trên Unix,
   IOCP/AFD trên Windows)** — `Poll`/`Interest`/`Waker`/`Token`, đăng ký theo handle.
   **`crates/vis-core/src/reactor/mod.rs:79-80`**: trait selector tách khỏi crate selector; `unsafe`
   FFI nằm hoàn toàn trong dependency. ⇒ vế "không `select`/epoll" của `#22` **đã sai**.
3. **`crates/vis-runtime/src/rt/select.rs`**: bốn hàm `select_recv`/`select_recv_timeout`/
   `select_send`/`select_send_timeout` có kiểu tĩnh, quét xoay vòng; sổ `agent/SO-NO.md:107`
   (`#17`) **đã đóng ở ST-293** (VD-282, 25/25 interp↔VM).
4. **`crates/vis-conformance/tests/async_api_it/lat3_real.rs::t6_multiple_simultaneous_accepts`**
   (2 `accept_timeout` đồng thời, 2 engine, `Ok(C…)` × 2) **đã nằm trong gate**; repro ở §1 mở rộng
   sang **một listener thật + hai client process ngoài** cho cùng kết luận.
5. **`#21`** (TLS/keep-alive/HTTP-2) đã đóng ở ST-294 (VD-282); phần "handle per-process" của `#22`
   là **đúng thiết kế** — handle là khoá cục bộ của `AsyncNet` trong một tiến trình; các frame
   trong cùng tiến trình dùng chung một nhóm handle (chính là điều repro §1 dùng).

**Blast radius = 0** (không đổi mã, không đụng sổ nợ) ⇒ **không** vào diện DỪNG HOLD, **không** có
gap kiến trúc mạng cần A0 vá. **Đề xuất A0**: đóng `#22` dạng **"hết hạn / đúng thiết kế"** — căn cứ
repro log §1 + năm nguồn trên; gợi ý sửa dòng `SO-NO.md:109` thành: *"…đúng thiết kế/hết hạn —
frame/reactor `mio` (epoll/IOCP-AFD) + `spawn` phục vụ nhiều client đồng thời trên cùng listener;
`select_*` đã có (ST-293); handle là khoá per-process có chủ đích (ST-338a repro 112 ms vs 2014 ms)"*.
Lệnh giao yêu cầu **đề xuất A0** nên giữ nợ nguyên trạng (dù QUEUE ST-338a cho phép docs-only đóng).

## 3. Không làm (đúng phạm vi)

- **Không sửa mã**, **không** đổi kiến trúc mạng, **không** đụng `agent/SO-NO.md`,
  **không** cập nhật QUEUE, **không** merge/push.
- **Không diff `vis-diff`** (không đổi mã — `VD-289` chế độ phát triển kiến trúc), không soak/fuzz
  dài, không lặp 3× full gate.

## 4. Cổng — PASS

| Kiểm | Kết quả | log / ghi chú |
|---|---|---|
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` (2026-11-28T16:44:33Z) | `/home/ps/vislogs/st338a-gate-20261128T164125Z.log`, sha256 `bbaf6c9aa824f2098e8daf6d2330ac80ad19cb66ac451ea4ebdce3da5bfb71f6` |
| `vis-dev check` (fmt / clippy / R1..R10 / DAG 5 tầng + self-test / toolchain / release / self-test case âm / explain / báo cáo / build / doc-examples / readme) | mọi bước **OK** | report-check **37 báo cáo / 452 hàng QUEUE** phủ đủ; doc-examples **31 khối: 26 xanh + 5 ngoại lệ đỏ đúng**, 12 fixture QD |
| L0 nextest | **3956/3956 passed, 4 skipped** (63,7 s, 0 failed) | dòng `Summary` của log gate |
| R8 | **39/40** (0 binary cấp 1 mới; `vis-cli/tests` cấp 1 = **8** ≤ 15) | `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs' \| wc -l` = 39 |
| `vis-diff` | **không chạy** (không đổi mã) | `VD-289` chế độ phát triển kiến trúc |

Môi trường cổng: `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
`TMPDIR=/home/ps/vislogs/st338a-tmp` (đĩa). Đĩa đầu/cuối **19 G → 12 G** (> ngưỡng dừng 5 G).
