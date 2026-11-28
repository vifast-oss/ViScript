<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-350a — Repro-first `#37`: Net không nằm trong suite host / suite phụ thuộc lệnh macOS — **đúng thiết kế / hết hạn**, đề xuất A0 đóng

- **Nhánh** `plan/st350a`, worktree `/home/ps/viswt/st350a`, HEAD
  `62f72906e5aa6cfe91256d3158433b45f2d96f26` (`[ST-00] VD-360: chot Song 38 (dong #67/#82, so
  26/169) + VD-361 mo Song 39`). Nền giao trong brief `main`
  `58977522bd3f2bf366bdcbbd8dd5c880d9f42fc6` (`[ST-00] QUEUE: them 4 hang ST-350a..d (VD-361)`)
  là **hậu duệ cách 1 commit** của HEAD (`git merge-base HEAD <nền>` = HEAD) ⇒ **0 dòng mã đổi**
  giữa nền và HEAD; brief ghi "nền 58977522" nhưng worktree thực sự đứng ở `62f72906` — ghi
  caveat, **không** fetch/reset same. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane (R7 — log ngoài repo)**: repro + static evidence
  `/home/ps/vislogs/st350a-repro-37.log` (sha256
  `10dec88bd41afdedc0844495704935fcacaaf33a3e99f21b33dfb1338cb026cb`); gate
  `/home/ps/vislogs/st350a-gate-fast.log` (sha256
  `656d6dc6efa49676f3d6063ef17bd05462fb94f1001184c6d3ae63918a2661f0`).
  `TMPDIR=/tmp/st350a-tmp` (tmpfs riêng, **ngoài** repo — filesystem khác đĩa `target/`),
  `CARGO_BUILD_JOBS=2`. **0 dòng mã sản phẩm**, **0 fixture/suite/test đổi**, **không** đụng
  `agent/SO-NO.md` (`#37` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `DECISIONS.md`/`QUEUE.md`/SPEC, **không** diff, **không** ssh sang macOS.
- **Toolchain**: rustc `1.100.0 (0ef1bc386)` (ghim bởi `rust-toolchain.toml`), cargo `1.100.0
  (3acc79c0c)` từ `~/.cargo/bin` (`/usr/bin/cargo` 1.93.1 **không** dùng). Đĩa `/` **15 G → 8,6 G**
  sau repro + gate (**> ngưỡng dừng 5 G**; dừng mọi việc nặng từ đây).
- **R8**: `crates/vis-cli/tests/*.rs` cấp 1 = **8** (≤ 15); tổng `.rs` cấp 1 trong
  `crates/*/tests/` (**38**) + `vis-host-linux/tests/` (**1**) = **39/40** — `vis-dev rules` OK.

## 1. Cấu trúc kiểm chứng (static)

| Kiểm | Kết quả |
|---|---|
| `test/host/suite.txt` — số ca | **54** (dòng 16–69; fs 18 + ngoai 13 + ls 7 + shell 4 + cap 5 + det 3 = 54) |
| Ca tên/chứa `net` trong suite | **0** — `grep -in net test/host/suite.txt` rỗng |
| `/bin/…`, `/usr/bin/…`, `/sbin/…` trong `test/host` + `test/sem/vish/ngoai-*` | **0** — không còn đường dẫn tuyệt đối macOS |
| Lệnh ngoại trong 5 fixture `ngoai-*.vish` | **`test-child echo/printf/false/true`** (fixture executable do workspace build — portable) |
| Net được phủ ở đâu | binary riêng: `vis-cli::net_pkg_it` (`net.rs` 9 `#[test]`, `net_server.rs` 6, cộng `http.rs`/`pkg*`/`vs3_*`), `vis-host-native::net_it` (8 `#[test]`), `vis-conformance` (`host_parity/net_http.rs`, `lat256_net.rs`) |
| Bằng chứng POSIX thật | `crates/vis-host-native/tests/host_posix_real.rs` — `#![cfg(unix)]`, dùng `/bin/echo`, `/usr/bin/grep`, `/bin/sh -c`, `/usr/bin/printf` **ở test riêng**, không phải dependency của suite host |

**Kết luận static**: vế (a) "Net không nằm trong suite host" là **đúng và có chủ ý** (phân tầng:
host conformance = fs/shell/cap/ngoai; net = miền riêng, chạy trong `cargo test --workspace`).
Vế (b) "suite phụ thuộc lệnh macOS" **đã hết hạn**: VD-258/VD-259 đổi suite + 4 fixture sang
`test-child` để chạy Windows; phần lệnh thật được tách sang `host_posix_real` (`cfg(unix)`).

## 2. Repro chạy thật trên Linux (không ssh)

`TMPDIR=/tmp/st350a-tmp CARGO_BUILD_JOBS=2 bin/vis-host-suite`:

```
ca                           ket-qua
fs_read_thuong ... det_for        54 dòng, TẤT CẢ PASS
vis-host-suite: 54/54 ca xanh (nền: Linux x86_64; các nền khác chưa đo)
vis-host-suite: host_posix_real PASS (lệnh POSIX thật; nền: Linux x86_64)
```

- Suite host chạy **54/54 PASS trên Linux** với `test-child` — **không cần lệnh macOS**.
- `host_posix_real` (lệnh POSIX thật) cũng PASS riêng — bằng chứng thật không bị mất, chỉ bị
  tách ra (VD-258/259).
- Theo ST-141/VD-147(5): **không ghi cứng "macOS"** — repro này đo trên `Linux x86_64`; nền
  macOS không được tuyên bố tại lát này.

## 3. Gate

`TMPDIR=/tmp/st350a-tmp CARGO_BUILD_JOBS=2 ./vis-dev gate --fast` ⇒ **exit 0**:

```
Summary [  77.386s] 3965 tests run: 3965 passed, 4 skipped
--- L0 test: OK
vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)
```

- Net **có chạy và PASS trong gate**: `vis-cli::net_pkg_it http::http_404` tại `(1497/3965)` …
  `http_tu_choi` `(1516/3965)`, cộng **8** dòng `vis-host-native::net_it` — chứng minh net được
  phủ đầy đủ dù không nằm trong suite host.
- `git status --short` **rỗng** trước và sau gate ⇒ **0 đổi mã**, không có diff.

## 4. Kết luận & đề xuất A0

**Đúng thiết kế / hết hạn.** Đề xuất Agent 0 đóng `#37` (`mở → đóng`) dạng kèm caveat:

1. Net không nằm trong `test/host/suite.txt` (54 ca) là phân tầng test có chủ ý; net được test ở
   binary riêng và **đã chạy/xanh trong gate** (3965/3965). **Không** tuyên bố con số "24 ca" từ
   R11/R12 — số ca net hiện đã khác; chỉ khẳng định net có coverage riêng, không nằm trong suite
   host.
2. Suite **không còn phụ thuộc** `/bin/echo`, `/bin/cat`, `/usr/bin/grep`: sau VD-258/259 mọi ca
   ngoại dùng `test-child`; bằng chứng POSIX thật nằm ở `host_posix_real` (`cfg(unix)`, test riêng).
   Repro trên Linux 54/54 + posix-real PASS ⇒ hết hạn.
3. Caveat bắt buộc: repro/gate lát này chạy trên **Linux ps**, **không** tuyên bố macOS; net test
   dùng server/listener cục bộ trong suite, không cần máy Darwin.

**Không** tự sửa suite/test/fixture, **không** tự đổi `SO-NO.md`, **không** diff — chỉ journal này.
