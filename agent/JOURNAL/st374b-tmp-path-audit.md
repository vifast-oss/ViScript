<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-374b — audit race đường dẫn tạm cố định trong `/tmp` (VD-410) — **CÓ 1 CA MỚI**

Agent 2 (Builder) · **2026-11-29** · Sóng 63 / `VD-410` · lane **journal-only**, disjoint với
`ST-374a/c/d` · worktree `/home/ps/viswt/st374b`, nhánh `plan/st374b`, HEAD `e3e29767`
(`[ST-00] QUEUE: them 4 hàng ST-374a..d (VD-410)`). Checkout ban đầu là `efce0433` — **1 commit
trước** nền đề bài; đã `git reset --hard e3e29767` (nhánh chưa có commit riêng, working tree sạch)
theo tiền lệ `ST-373d`. `e3e29767` **chỉ** đổi `agent/QUEUE.md` (4 hàng `ST-374a..d`). **Không** đụng
repo chính `/home/ps/ViScript`, **không** merge/push/tag, **không** đổi sổ (`QUEUE.md`,
`DECISIONS.md`, `SO-NO.md`), **không** đổi `docs/SPEC*`, **không** đổi mã sản phẩm, **không** đụng
`test/report/run_fixtures.sh` (lane `ST-374a` đang sửa).

## 1. Phạm vi & phương pháp

Câu hỏi: ngoài `/tmp/vrepfx.out` (do `ST-374a` sửa) còn script nào trong `test/**`, `bin/**` dùng
**đường cố định** trong `/tmp` có thể bị ghi đè khi 2 gate/worktree chạy song song?

| Lệnh | Kết quả |
|---|---|
| `grep -rn '/tmp/' test/ bin/` | **16 dòng / 10 tệp** |
| `grep -rn -E 'mktemp\|TMPDIR\|$$\|/var/tmp\|/dev/shm' test/ bin/` | liệt kê mẫu an toàn |
| `grep -rn -E '(LOG\|OUT\|...)=.*(\.log\|/tmp\|...)' bin/` | các biến output/log |
| `grep -rn -E '> */tmp\|>> */tmp\|cp .*/tmp' bin/ test/` | **2** phép ghi literal ra `/tmp` |

Bảng phân loại đầy đủ (từng tệp:dòng, tính duy nhất, lớp a/b/c):
`/home/ps/vislogs/st374b-tmp-path-audit.log` · sha256 xem §4.

## 2. Kết quả phân loại

| Lớp | Số | Tệp tiêu biểu |
|---|---|---|
| **(a) path cố định + ghi ra ⇒ race** | **2** | `test/report/run_fixtures.sh:16,18,21` → `/tmp/vrepfx.out`; `bin/vis-host-suite:33` → `vis-host-suite-last.log` |
| **(b) an toàn** (`mktemp`/`$$`/`TMPDIR`) | 13 | `bin/vis-remote:309+`, `bin/vis-dev:694`, `bin/vis-dag-check:31`, `test/fixtures/run_fixtures.sh:14`, `bin/vis-host-suite:15,16`, `bin/vis-targets:52`, `bin/vis-soak:97-116`, `test/vd241-152.sh:26-28` |
| **(c) chỉ đọc / comment / chuỗi literal** | 8 dòng + 2 ghi chú | `test/sem/sqlite/{attach,load-extension,vacuum-into}-bi-chan.vis` (đối số lệnh bị chặn `"...không-duoc..."`), `bin/vis-lock:32`, `bin/vis-remote:58`, `test/wasm/st300-sem-native-baseline.sh:4` |

### 2.1. Ca đã biết — `/tmp/vrepfx.out` (không đụng)

`test/report/run_fixtures.sh` ghi chung `>/tmp/vrepfx.out` ở 5 fixture rồi `grep`/`sed` lại tệp
đó. Đúng lớp race; **lane `ST-374a` đang sửa** (`mktemp` + `trap`). Builder **không đọc lại để sửa**,
không chạm tệp này.

### 2.2. Ca MỚI — `bin/vis-host-suite:33`

```bash
LOG="${TMPDIR:-/tmp}/vis-host-suite.$$.log"                       # dòng 15 — an toàn ($$)
LOG_POSIX="${TMPDIR:-/tmp}/vis-host-suite-posix.$$.log"            # dòng 16 — an toàn ($$)
trap 'rm -f "$LOG" "$LOG_POSIX"' EXIT                              # dòng 17
...
if ! "$CARGO" test ... host_conformance ... >"$LOG" 2>&1; then
  grep -E '^not ok' "$LOG" | sed 's/^/  /' >&2
  echo "vis-host-suite: HỎNG (log: $LOG)" >&2
  cp "$LOG" "${TMPDIR:-/tmp}/vis-host-suite-last.log" 2>/dev/null || true   # dòng 33 — CỐ ĐỊNH
  exit 1
fi
```

- **Lớp (a)**: `${TMPDIR:-/tmp}/vis-host-suite-last.log` là tên cố định, **không** có `$$`/`mktemp`;
  là một trong **chỉ 2** phép ghi literal ra `/tmp` trong toàn `bin/` + `test/`.
- **Điều kiện**: chỉ chạy khi `host_conformance` **hỏng**; mục đích là snapshot chẩn đoán "lần cuối",
  được bọc `2>/dev/null || true` và **không** nằm trong `trap` dọn ở dòng 17.
- **Tác động**: 2 gate/worktree chạy song song cùng fail ⇒ bên sau đè snapshot của bên trước. **Không**
  đổi exit code hay số ca của gate (là ảnh chẩn đoán, không phải đầu vào quyết định) — mức nghiêm
  trọng thấp hơn `/tmp/vrepfx.out` (tệp đó là đầu vào `grep` quyết định ok/not-ok).
- **Bounded**: sửa đúng **1 dòng** (thêm `$$` hoặc bỏ bản copy, đưa vào `trap`). Tuy đề bài cho phép
  tự sửa nếu bounded, nhưng đề bài cũng xác định đây là **lane journal-only** ⇒ Builder **giữ nguyên
  mã**, chỉ đề xuất A0 (§5).

### 2.3. Trường hợp biên — `bin/vis-gate-windows:36` (xếp (b), gần an toàn)

```bash
LOG="${VIS_GATE_WINDOWS_LOG:-/tmp/vis-gate-windows-${MODE#--}-$(date -u +%Y%m%dT%H%M%SZ).log}"
```
Có env override + timestamp UTC, nhưng **độ phân giải 1 giây và không có `$$`**. Hai lần cùng
`--quick` (hoặc cùng `--full`) trong cùng 1 giây sẽ trùng tên log. Xếp (b) vì có thành phần động;
A0 có thể chọn thêm `$$` để triệt tiêu hoàn toàn (§5). Các `bin/vis-remote:58` và `bin/vis-lock:32`
chỉ là **comment minh họa** — log thật do người dùng truyền qua `--log`, hoặc dùng `mktemp`.

## 3. Cổng & vệ sinh

- `./vis-dev gate --fast` = **PASS**, **3973 run / 3973 passed (4 skipped)** — khớp baseline
  `VD-409/410`; `GATE_RC=0`, **không retry**. `Summary [ 110.322s] 3973 tests run:
  3973 passed (1 slow), 4 skipped`. Log `/home/ps/vislogs/st374b-gate-fast.log` · sha256
  `52bc6682055bda420fbe1b90c1c382a75275cd06971a2f8d51fec2eadaf2626c`.
- Tự chọn cargo: `vis-dev: cargo trên PATH quá cũ (1.93.1)` → `/home/ps/.cargo/bin/cargo`
  **1.100.0**. UTC `02:20:05Z → 02:23:42Z` (~3m37s).
- Điều kiện: `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st374b-tmp` (riêng, ngoài repo),
  `CARGO_PROFILE_DEV_DEBUG=0`. **Không** chạy `vis-diff` (không chạm compiler/runtime/VM;
  audit journal-only), không soak/fuzz/3× full gate (VD-289).
- **R8: 39/40** tệp `.rs` cấp 1 (`crates/*/tests/` + `vis-host-linux/tests/`);
  `crates/vis-cli/tests` cấp 1 = **8/15** — không thêm tệp test binary nào.

## 4. Log & sha256

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st374b-tmp-path-audit.log` | `4b8f10b51fb90c6d3cd2dded87ccdb25029e9af31c11be483a9dacc1d4323615` |
| `/home/ps/vislogs/st374b-gate-fast.log` | `52bc6682055bda420fbe1b90c1c382a75275cd06971a2f8d51fec2eadaf2626c` |

Đĩa trước **12 GB** → sau gate **6,7 GB** (log), thời điểm ghi journal **6,2 GB** — vẫn
**> ngưỡng dừng 5 GB** (`df -h /home/ps`). Các điều kiện chạy và cổng không dùng xem §3.

## 5. Đề xuất Agent 0 (không tự sửa, không tự đổi sổ)

1. **Chấp nhận** `ST-374a` sửa `/tmp/vrepfx.out` bằng `mktemp` + `trap`; Builder không đụng.
2. **Mở việc bounded mới** (hoặc gộp vào `ST-374a` nếu A0 muốn gom lớp race): sửa
   `bin/vis-host-suite:33` — đổi `${TMPDIR:-/tmp}/vis-host-suite-last.log` thành tên có `$$`
   (ví dụ `.../vis-host-suite-last.$$.log`) **hoặc** bỏ hẳn bản copy "last" và chỉ tin vào
   `$LOG` (`$$`) vốn đã có; nếu giữ bản copy thì thêm nó vào `trap` dòng 17. Đúng **1 dòng**,
   0 API/SPEC, 0 `.rs` cấp 1; cần 1 lần verify 2 tiến trình song song + `gate --fast`.
3. **Tùy chọn (hardening)**: thêm `$$` vào `bin/vis-gate-windows:36` để khử va chạm trong cùng 1 giây.
   Không bắt buộc — đã có `VIS_GATE_WINDOWS_LOG` override và timestamp.
4. **Không** mở rộng audit sang nợ khác: các tệp `test/sem/sqlite/*.vis` chỉ là chuỗi literal trong
   ca âm; `test/wasm/st300-sem-native-baseline.sh` ghi ra `/home/ps/vislogs` (ngoài `/tmp`, có
   override). Đều xếp (c), không phải race.

## 6. Tệp đổi

`agent/JOURNAL/st374b-tmp-path-audit.md` (mới, journal-only) + commit
`[ST-374b] journal: audit tmp-path race`. **0** dòng mã sản phẩm, **0** test, **0** dep.
