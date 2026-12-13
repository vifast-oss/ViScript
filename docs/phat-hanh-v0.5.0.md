<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Runbook phát hành `v0.5.0` (ngày tag)

> **Trạng thái hiện tại: `v0.5.0` đã đóng băng, chờ tag** — chưa tạo tag, chưa phải Latest;
> `v0.4.0` vẫn là bản công khai hiện hành cho tới khi Bước 7 tạo Release và Bước 9 lật nhãn.

> **Tiền đề bắt buộc**: Agent 0 đã ký `[ST-00]` mở khoá CÓ ĐIỀU KIỆN đóng băng (`VD-862`)
> và chốt đủ các mục trong `agent/reports/R160-viscript.md` §5–6 (VD-850..862, SPEC,
> SPEC-lex, WASI oracle, MsgId, preflight…). Chưa có `[ST-00]` thì **dừng trước Bước 1**.
> Mọi lệnh dưới đây chạy trên checkout **đã đóng băng**; đổi mã sau bước 2 = quay lại Bước 2 (ghi lại `FROZEN_SHA`) rồi Bước 3.
>
> Thuật ngữ: `H_code` = `0f5bd4f2` (mốc mã đã gate 3-OS); `H_release` = HEAD đóng băng cuối (sau commit nhãn) ghi trong `FROZEN_SHA`.

## 1. Xác minh `main` đã chứa nhánh pre-release (trên `ps`: `cd /home/ps/ViScript`, một phiên shell)

Nhánh `plan/v050-pre-release` đã được cherry-pick vào `main` tại chặng đóng băng
(16 commit của nhánh — ba commit lõi được gắn lại nhãn `ST-827` khi cherry-pick) —
**không** còn merge/ff nào ở đây nữa:

```sh
set -e
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
cd /home/ps/ViScript
git fetch --prune origin
git checkout main
git pull --ff-only origin main
s=$(git status --porcelain) || exit 1; test -z "$s"
# Kiểm marker (đừng grep chuỗi trần — comment trong code_action.rs vẫn nhắc tên hàm cũ):
test -f crates/vis-lsp/src/features/code_action.rs
test -r crates/vis-lsp/src/features/code_action.rs
if grep -q "fn quickfix_match" crates/vis-lsp/src/features/code_action.rs; then
  echo "ST-827 chưa vào main"; exit 1
fi
grep -q "7f3960be9f2669b5d4163b4882fee09789eab931648f7fde0331ff945e61a738" bin/vis-wasm-sem  # ST-828
grep -q 'doc.get("date") == "1970-01-01"' bin/vis-release  # date fix đã vào main
git diff --stat origin/main origin/plan/v050-pre-release -- crates bin test editors infra install.sh install.ps1
test "$(git diff --name-only origin/main origin/plan/v050-pre-release -- crates bin test editors infra install.sh install.ps1 | LC_ALL=C sort)" = "$(printf '%s\n' bin/vis-targets bin/vis-wasm-sem crates/vis-lsp/src/analysis/phan_tich.rs crates/vis-lsp/src/features/code_action.rs crates/vis-lsp/tests/lsp_it/lsp_code_action.rs editors/vscode/README.md install.ps1 install.sh | LC_ALL=C sort)" \
  || { echo "diff lệch danh sách 8 file kỳ vọng — dừng, xin A0 xử lý"; exit 1; }
# Kỳ vọng đúng 8 file phía main đã tiến hoá sau cherry-pick: bin/vis-wasm-sem (ST-828),
# crates/vis-lsp/tests/lsp_it/lsp_code_action.rs (test 5 ca), editors/vscode/README.md (nhãn),
# comment/chuỗi-mốc-only: code_action.rs + phan_tich.rs (ST-829/VD-859), install.sh/install.ps1
# (điều kiện default) và bin/vis-targets (chuỗi mốc hiển thị 30/30, 404×2).
# File mã nào khác ngoài danh sách này ⇒ dừng, xin A0 xử lý; cấm force-push.
```

Thấy diff mã nguồn thật chưa vào `main` (hoặc `pull --ff-only` không được) ⇒
**dừng**, xin A0 xử lý; cấm force-push. CHƯA chốt FROZEN ở đây — commit nhãn ở
bước 2 nằm sau; FROZEN chốt ở cuối bước 2.

## 2. Đổi nhãn đóng băng `0.4.0` → `v0.5.0` (đã đóng băng, chờ tag) (commit `[ST-00]`) — trên `ps`, từ `/home/ps/ViScript`, một phiên shell

Bước này **chỉ** đưa các tệp dưới đây sang trạng thái đóng băng chờ tag (như commit nhãn
đã làm trên `main`): ghi `v0.5.0` là ứng viên đã đóng băng, **không** tuyên bố hiện hành
`v0.5.0` là bản phát hành công khai, **không** đổi link `tag/v0.4.0` và **không** đổi tên
`viscript-0.4.0.vsix` — phần lật "hiện hành" thuộc Bước 9 (pha T) sau khi Release có thật.

Các tệp: `README.md`, `web/index.html` (gồm hero), `web/guide/tra-cuu.html`,
`editors/vscode/README.md`, `docs/getting-started.md`, `docs/cli.md`,
`docs/COMPATIBILITY.md`, `CHEAT-SHEET-ViScript.md`, `docs/VISUP.md`,
`CHANGELOG.md`, `docs/README.md`, `docs/go-loi-viscript.md`,
`docs/han-che-ngon-ngu.md`, `docs/thu-vien-chuan.md`, `docs/SPEC.md`, `agent/ACTIVE.md`, `agent/ROADMAP.md`,
`agent/STATE.md` (danh sách 18 tệp này là hàng rào phạm vi; vị trí `file:line` cụ thể
tự grep lại `0.4.0`/`v0.4.0` + `PAUSED`/"chờ tag" trong các tệp đó — `R160` §6 mục 10
chỉ còn giá trị khoanh lịch sử tham khảo, các tệp checklist nó trỏ tới không tồn tại).

- (Từ `/home/ps/ViScript`; gỡ `GIT_*` kế thừa trước: `unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES`.) Commit nhãn bằng `[ST-00]` rồi `git push origin main` (nếu nhãn đóng băng đã có sẵn trên `main` như hiện tại thì phần đổi nhãn là no-op — không commit rỗng, đi thẳng xuống chốt `FROZEN`; riêng heading CHANGELOG vẫn sửa ở mục dưới **trước khi** chốt); **sau đó** chốt ứng viên đóng băng:
  `FROZEN=$(git rev-parse HEAD) && test -n "$FROZEN" && mkdir -p /home/ps/vislogs/release-v0.5.0 && echo "$FROZEN" > /home/ps/vislogs/release-v0.5.0/FROZEN_SHA && test -s /home/ps/vislogs/release-v0.5.0/FROZEN_SHA && test "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)" = "$FROZEN"` (một chuỗi `&&` duy nhất — dán từng mảnh rời sẽ mất cổng `test -n`)
  (biến shell không sống qua các máy/phiên khác). Ba tên cùng một SHA: `$FROZEN`
  (biến tạm lúc ghi), `FROZEN_SHA` (file bền), `$FROZEN_EXPECTED` (biến Bước 7 dán tay
  đối chiếu file). Mọi build/gate/tag từ đây dùng đúng SHA trong file đó
  (thiếu bước này, tag có thể thiếu commit nhãn hoặc lệch HEAD đã gate).
- **Không** bump lại version: workspace/`package.json` đã là `0.5.0`.
- Cập nhật heading `CHANGELOG.md` mục v0.5.0 trong **chính commit nhãn này** (trước khi chốt `FROZEN` ở mục trên): đổi ngày thành ngày tag thật theo UTC (`date -u +%F` lúc chạy Bước 2; chạy sát nửa đêm UTC mà tag dự kiến sau 0h thì đặt thẳng ngày tag dự kiến đó) và bỏ ngoặc "(đã đóng băng, chờ tag; …)" — nếu không, `notes.md` sinh ở Bước 7 sẽ mang nguyên nhãn chờ-tag vào Release. Nếu ngày tag thật vẫn đúng ngày heading hiện tại thì chỉ bỏ ngoặc. Tag trễ sang ngày UTC khác ngày heading ⇒ assert ngày ở Bước 7 chặn (heading phải bằng hôm nay UTC): quay lại Bước 2 sửa heading cho khớp ngày tag mới (theo `date -u +%F` lúc chạy lại) **và** chốt lại `FROZEN`, rồi chạy lại Bước 3→7 — lệch heading−channel ≥2 ngày thì phải làm **cả hai** (sửa heading và pack lại cùng ngày tag ở Bước 4), một mình pack lại không gỡ diff âm/dương sai chiều.
- Giữ nguyên mọi link `releases/latest/download/…` (tự đúng khi Release thành Latest)
  và toàn bộ lịch sử `0.4.0`.

## 3. Gate tại HEAD đóng băng

```sh
cd /home/ps/ViScript
set -eo pipefail
unset VIS_GATE_WINDOWS_ALLOW_HEAD_MISMATCH VIS_GATE_WINDOWS_REMOTE VIS_GATE_WINDOWS_REPO VIS_GATE_WINDOWS_TMPDIR VIS_GATE_WINDOWS_LOG VIS_GATE_MACOS_REMOTE VIS_GATE_MACOS_TARGET VIS_GATE_MACOS_LOCK_TIMEOUT VIS_GATE_MACOS_REPO VIS_GATE_MACOS_LOG VIS_RELEASE_CLI_MANIFEST VIS_TARGETS GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES CARGO_TARGET_DIR CARGO_BUILD_TARGET RUSTFLAGS CARGO_ENCODED_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTUP_TOOLCHAIN RUSTC
test "$(git rev-parse HEAD)" = "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)" \
  || { echo "HEAD lệch FROZEN_SHA — dừng"; exit 1; }
s=$(git status --porcelain) || exit 1; test -z "$s" || { echo "cây bẩn tại HEAD đóng băng — dừng"; exit 1; }
./vis-dev gate --fast </dev/null
~/.cargo/bin/cargo clippy -p vis-up --features net-sig --all-targets -- -D warnings   # shim rustup ghim 1.100.1; cargo trần đầu PATH trên ps là 1.93.1 < rust-version
VIS_DIFF_N=100000 ./bin/vis-diff </dev/null   # lech=0
./bin/vis-targets --wasm </dev/null   # cổng wasm: kỳ vọng WASI sem 390/390 như mốc H_code (rc≠0 nếu lệch; VIS_TARGETS đã unset ở đầu fence để không hẹp ma trận thầm)
./bin/vis-vscode-check
./bin/vis-release --dry-run
```

Bằng chứng 3-OS cũ không phủ HEAD đóng băng ⇒ chạy lại macOS `--full` và
Windows `--full` tại đúng SHA này trước khi tag. Trước hai cổng remote đó, đồng bộ
checkout trên `mps`/`psvn` về đúng SHA trong `FROZEN_SHA` bằng khối lệnh đầu Bước 4
(`bin/vis-gate-macos`/`bin/vis-gate-windows` từ chối chạy khi lệch HEAD), rồi
chạy nguyên văn trên `ps`:

```sh
cd /home/ps/ViScript
set -eo pipefail
unset VIS_GATE_WINDOWS_ALLOW_HEAD_MISMATCH VIS_GATE_WINDOWS_LOG VIS_GATE_MACOS_LOG VIS_REMOTE_MPS_SSH VIS_REMOTE_PSVN_SSH VIS_REMOTE_PSVN_BASH VIS_REMOTE_MPS_REPO VIS_REMOTE_PSVN_REPO VIS_REMOTE_LOCAL_REPO VIS_REMOTE_MPS_HOME VIS_REMOTE_PSVN_HOME VIS_REMOTE_LOCAL_HOME VIS_REMOTE_MPS_CARGO VIS_REMOTE_PSVN_CARGO VIS_REMOTE_LOCAL_CARGO VIS_REMOTE_PS_SSH VIS_REMOTE_PS_REPO VIS_REMOTE_PS_HOME VIS_REMOTE_PS_CARGO VIS_REMOTE_TAG VIS_GATE_WINDOWS_REMOTE VIS_GATE_WINDOWS_REPO VIS_GATE_WINDOWS_TMPDIR VIS_GATE_MACOS_REMOTE VIS_GATE_MACOS_TARGET VIS_GATE_MACOS_LOCK_TIMEOUT VIS_GATE_MACOS_REPO VIS_REMOTE_MPS_SSH VIS_REMOTE_PSVN_SSH VIS_REMOTE_PSVN_BASH VIS_REMOTE_MPS_REPO VIS_REMOTE_PSVN_REPO VIS_REMOTE_LOCAL_REPO GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
test -s /home/ps/vislogs/release-v0.5.0/FROZEN_SHA
test "$(git -C /home/ps/ViScript rev-parse HEAD)" = "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)" \
  || { echo "ps lệch FROZEN_SHA — cổng này phải chạy tại SHA đóng băng"; exit 1; }
rm -f /home/ps/vislogs/release-v0.5.0/gate-macos-full.log /home/ps/vislogs/release-v0.5.0/gate-windows-full.log   # log macOS bị append qua các lần chạy — bắt đầu từ rỗng (Windows qua tee cũng xoá trước cho sạch)
VIS_GATE_MACOS_LOG=/home/ps/vislogs/release-v0.5.0/gate-macos-full.log ./bin/vis-gate-macos --full
./bin/vis-gate-windows --full 2>&1 | tee /home/ps/vislogs/release-v0.5.0/gate-windows-full.log
```

(Hai file trên là log tại `ps` để Bước 7 đối chiếu — macOS qua `VIS_GATE_MACOS_LOG`
chỉ định tường minh, Windows qua `tee`; script cổng còn ghi log phụ theo mặc định riêng
(`/tmp/vis-gate-windows-…` phía `ps` với cổng Windows) không dùng ở Bước 7.)

## 4. Build từng host (cùng ngày UTC)

Mỗi máy (`ps`/`mps`/`psvn`) trước khi build, đồng bộ SHA rồi checkout đúng HEAD đã gate
(`bin/vis-gate-macos`/`bin/vis-gate-windows` từ chối chạy khi lệch HEAD).
Tiền-điều-kiện của fence dưới: `ps` đã ở đúng SHA trong `FROZEN_SHA` — assert đầu fence
dừng **trước khi** `scp` ghi đè `FROZEN_SHA` lên máy đích; nếu `ps` lệch HEAD, checkout
tay về SHA đó rồi chạy lại fence từ đầu.

```sh
cd /home/ps/ViScript
set -e
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
unset VIS_REMOTE_MPS_SSH VIS_REMOTE_PSVN_SSH VIS_REMOTE_MPS_REPO VIS_REMOTE_PSVN_REPO VIS_REMOTE_LOCAL_REPO VIS_REMOTE_MPS_HOME VIS_REMOTE_PSVN_HOME VIS_REMOTE_LOCAL_HOME VIS_REMOTE_MPS_CARGO VIS_REMOTE_PSVN_CARGO VIS_REMOTE_LOCAL_CARGO VIS_REMOTE_PS_SSH VIS_REMOTE_PS_REPO VIS_REMOTE_PS_HOME VIS_REMOTE_PS_CARGO VIS_REMOTE_TAG VIS_REMOTE_PSVN_BASH
test -s /home/ps/vislogs/release-v0.5.0/FROZEN_SHA
bin/vis-remote mps -- bash -lc 'mkdir -p ~/vislogs/release-v0.5.0'
bin/vis-remote psvn -- bash -lc 'mkdir -p ~/vislogs/release-v0.5.0'
test "$(git -C /home/ps/ViScript rev-parse HEAD)" = "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)" \
  || { echo "ps lệch FROZEN_SHA — checkout tay về SHA trong FROZEN_SHA rồi chạy lại fence"; exit 1; }
scp /home/ps/vislogs/release-v0.5.0/FROZEN_SHA mps@mps:~/vislogs/release-v0.5.0/FROZEN_SHA
scp /home/ps/vislogs/release-v0.5.0/FROZEN_SHA psvn:~/vislogs/release-v0.5.0/FROZEN_SHA
# checkout trên từng máy (dòng git fetch/checkout chạy trên ps chỉ đồng bộ ps):
cd /home/ps/ViScript
git fetch origin
git checkout "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)"
test "$(git rev-parse HEAD)" = "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)"
bin/vis-remote mps -- bash -lc 'unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES; cd ~/dvchd/ViScript && git fetch origin && git checkout "$(cat ~/vislogs/release-v0.5.0/FROZEN_SHA)" && test "$(git rev-parse HEAD)" = "$(cat ~/vislogs/release-v0.5.0/FROZEN_SHA)"'
bin/vis-remote psvn -- bash -lc 'unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES; cd /c/Users/ps/viscript-moi && git fetch origin && git checkout "$(cat ~/vislogs/release-v0.5.0/FROZEN_SHA)" && test "$(git rev-parse HEAD)" = "$(cat ~/vislogs/release-v0.5.0/FROZEN_SHA)"'
# Cây sạch đúng HEAD trên từng máy trước khi build (HEAD khớp chưa đủ — cây bẩn vẫn build ra 0.5.0):
s=$(git -C /home/ps/ViScript status --porcelain) || exit 1; test -z "$s"
bin/vis-remote mps -- bash -lc 'unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES; s=$(git -C ~/dvchd/ViScript status --porcelain) || exit 1; test -z "$s"'
bin/vis-remote psvn -- bash -lc 'unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES; s=$(git -C /c/Users/ps/viscript-moi status --porcelain) || exit 1; test -z "$s"'
```

Chạy các lệnh build từ thư mục repo của từng máy: `ps` → `/home/ps/ViScript`,
`mps` → `/Users/mps/dvchd/ViScript`, `psvn` → `/c/Users/ps/viscript-moi`
(Git Bash qua `bin/vis-remote psvn -- bash -lc 'cd … && …'`).

Tạo stage trước:

```sh
set -e
mkdir -p ~/vislogs/release-v0.5.0/stage/linux-x64 ~/vislogs/release-v0.5.0/stage/macos-arm ~/vislogs/release-v0.5.0/stage/macos-x64 ~/vislogs/release-v0.5.0/stage/windows-x64  # trên từng máy build; trên ps là /home/ps/vislogs/release-v0.5.0/stage/
```

Mỗi host (thay `<host>`/`<triple>`/`<ext>`/`<exe-suffix>` bằng giá trị cụ thể trong bảng ở dưới):
`vis-release` đóng archive + channel từng host, rồi build `visup` riêng
(**buộc** `--features net-sig`; thiếu ⇒ HTTPS fail-closed, chỉ lộ ở smoke bước 8):

```sh
set -e
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
export PATH="$HOME/.cargo/bin:$PATH"   # shim rustup ghim 1.100.1 lên đầu PATH (cargo trần đầu PATH trên ps là 1.93.1 < rust-version)
cd "$(git rev-parse --show-toplevel)"
test -s ~/vislogs/release-v0.5.0/FROZEN_SHA
test "$(git rev-parse HEAD)" = "$(cat ~/vislogs/release-v0.5.0/FROZEN_SHA)"
s=$(git status --porcelain) || exit 1; test -z "$s"
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET RUSTFLAGS CARGO_ENCODED_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER RUSTUP_TOOLCHAIN RUSTC VIS_RELEASE_CLI_MANIFEST
export CARGO_TARGET_DIR="$PWD/target"   # ghim tường minh: đè cả build.target-dir trong ~/.cargo/config.toml
test "${CARGO_TARGET_DIR##*/}" = "target"
test "$(cd "$(dirname "$CARGO_TARGET_DIR")" && pwd -P)" = "$(pwd -P)"
test -z "${CARGO_BUILD_TARGET:-}"
test -z "${RUSTFLAGS:-}"
test -z "${CARGO_ENCODED_RUSTFLAGS:-}"
test -z "${RUSTC_WRAPPER:-}"
test -z "${RUSTC_WORKSPACE_WRAPPER:-}"
test -z "${RUSTC:-}"
test -z "${VIS_RELEASE_CLI_MANIFEST:-}"
test -z "${RUSTUP_TOOLCHAIN:-}"
cargo --version | grep -q "^cargo 1.100.1 " || { echo "cargo không đúng toolchain ghim 1.100.1 — dừng"; exit 1; }
unset S
test -n "$HOME"
S=$HOME/vislogs/release-v0.5.0/stage/<host>   # linux-x64 | macos-arm | macos-x64 | windows-x64 (trên ps: /home/ps/vislogs/…)
case "$S" in "$HOME"/vislogs/release-v0.5.0/stage/linux-x64|"$HOME"/vislogs/release-v0.5.0/stage/macos-arm|"$HOME"/vislogs/release-v0.5.0/stage/macos-x64|"$HOME"/vislogs/release-v0.5.0/stage/windows-x64) ;; *) echo "S sai mẫu — dừng"; exit 1;; esac
test "$(cd "$S" && pwd -P)" = "$S"
test "${CARGO_TARGET_DIR##*/}" = "target"
test "$(cd "$(dirname "$CARGO_TARGET_DIR")" && pwd -P)" = "$(pwd -P)"
./bin/vis-release [--target <triple>] --out-dir "$S/out" --pack-dir "$S/pack" --channel stable \
  --url-base https://github.com/vifast-oss/ViScript/releases/download/v0.5.0 --force   # --force CHỈ áp --out-dir (xoá out cũ đúng allowlist); pack-dir không đọc cờ này
cargo build --release -p vis-up --bin visup --features net-sig [--target <triple>]
cp "$S"/pack/vis-0.5.0-<triple>.<ext> "$S"/pack/channel-stable.json "$S/"
cp <đường visup theo host bên dưới> "$S/visup-0.5.0-<triple><exe-suffix>"
chmod +x "$S/visup-0.5.0-<triple>"   # chỉ host Unix (linux-x64/macos-arm/macos-x64); trên windows-x64 XOÁ dòng này (để nguyên sẽ lỗi + set -e dừng fence)
```

Placeholder trong fence (`<host>`, `<triple>`, `<ext>`, `<exe-suffix>` (`.exe` cho
`windows-x64`, rỗng cho 3 host Unix còn lại), `<đường visup theo host bên dưới>`,
`[--target <triple>]`) phải thay đủ theo các chỉ dẫn
kề bên/bảng host bên dưới trước khi chạy — dán nguyên văn hỏng cú pháp tại dòng chứa
`<host>` (shell dừng tại dòng đó — trước đó không có lệnh ghi file nào trong fence;
sót placeholder ở các dòng `cp` cuối fence thì các lệnh build trước đó đã chạy rồi).

Trước lệnh build của host `macos-x64` trên `mps`, chạy thêm
`rustup target add x86_64-apple-darwin`.

Đường dẫn visup/archive theo host (mẫu `cp` chung ở trên chỉ đúng native Unix).
`macos-x64` là cross: thêm `--target x86_64-apple-darwin` vào **cả** `vis-release`
(host native `linux-x64`/`macos-arm`/`windows-x64` thì **gỡ hẳn** `[--target <triple>]`
khỏi cả hai lệnh — dán nguyên placeholder sẽ lỗi hoặc lệch bảng đường visup bên dưới)
lẫn `cargo build` (trước đó `rustup target add x86_64-apple-darwin`); gỡ
`CARGO_TARGET_DIR` kế thừa (fence build tự `unset` rồi `export CARGO_TARGET_DIR="$PWD/target"` ghim tường minh trước mọi lệnh build ở bước này)
để đường `target/…` trong bảng dưới đây đúng là mặc định của cây
(đã đo trên `psvn`: Git Bash chuyển `CARGO_TARGET_DIR` POSIX thành
`C:/Users/ps/viscript-moi/target` cho `cargo.exe`):

| Host | Archive | visup copy từ |
|---|---|---|
| `linux-x64` | `vis-0.5.0-x86_64-unknown-linux-gnu.tar.gz` | `target/release/visup` |
| `macos-arm` | `vis-0.5.0-aarch64-apple-darwin.tar.gz` | `target/release/visup` |
| `macos-x64` | `vis-0.5.0-x86_64-apple-darwin.tar.gz` | `target/x86_64-apple-darwin/release/visup` |
| `windows-x64` | `vis-0.5.0-x86_64-pc-windows-msvc.zip` | `target/release/visup.exe` → `visup-0.5.0-x86_64-pc-windows-msvc.exe` |

- `ps` → `linux-x64` (`x86_64-unknown-linux-gnu`); `mps` native → `macos-arm`
  (`aarch64-apple-darwin`); `mps` cross (`rustup target add x86_64-apple-darwin`,
  thêm `--target` cho cả hai lệnh) → `macos-x64` (smoke Rosetta, không tuyên bố Intel native);
  `psvn` → `windows-x64` (`x86_64-pc-windows-msvc.zip`, `visup-….exe`, bỏ `chmod`).
- Kiểm từng host: `vis --version` in `vis 0.5.0` và `visup --version` in `visup 0.5.0`;
  `channel-stable.json` có version `0.5.0`, `date` = hôm nay UTC (không `1970-01-01`).
- **Bẫy**: channel version khác sẽ bị reset `targets` khi pack lại — luôn pack vào
  thư mục mới, không chép channel cũ vào stage. Sang ngày UTC mới phải xoá
  pack/channel cũ của cả 4 host trước khi pack (xem phục hồi lệch ngày) —
  pack-dir tái dùng sẽ giữ `date` hôm qua dù version không đổi (cơ chế giữ-date khi
  merge channel, độc lập với cờ `--force` vốn chỉ xoá `$S/out` cũ). Date 4 host được lắp vào cuối ngày
  phải thống nhất một ngày UTC; lệch ngày ⇒ assembler dừng. Phục hồi tường minh
  (chạy trên máy của host lệch, tự chứa guard `$S` — đừng dán riêng dòng `rm`):
  ```sh
  set -e
  unset S
  test -n "$HOME"
  S=$HOME/vislogs/release-v0.5.0/stage/<host-lệch>   # THAY placeholder bằng host lệch cụ thể trước khi chạy
  case "$S" in "$HOME"/vislogs/release-v0.5.0/stage/linux-x64|"$HOME"/vislogs/release-v0.5.0/stage/macos-arm|"$HOME"/vislogs/release-v0.5.0/stage/macos-x64|"$HOME"/vislogs/release-v0.5.0/stage/windows-x64) ;; *) echo "S sai mẫu — dừng"; exit 1;; esac
  test "$(cd "$S" && pwd -P)" = "$S"
  rm -rf "$S/pack" "$S/channel-stable.json"
  ```
  Lặp lại ở **từng host lệch** (xoá cả bản
  trong pack lẫn bản đã chép lên stage root — chỉ xoá một bản thì assembler vẫn
  đọc bản cũ), rồi pack lại **cùng ngày UTC** với các host còn lại (gồm cả bước
  `cp` channel về `$S/`). Nếu hôm nay đã khác ngày chung của các host còn lại
  thì pack lại **cả 4 host** trong cùng ngày UTC mới. `vis-release` giữ nguyên
  `date` thật của channel cùng version nên không xoá file cũ thì pack lại
  không đổi được ngày. Không bao giờ sửa `date` bằng tay. Host `windows-x64`
  phục hồi trên `psvn` (xoá trong Git Bash) rồi chép lại channel mới về `ps`
  như Bước 6.

## 5. Pack VSIX (trên `mps` — máy có npm; bắt buộc `npm install` trước)

```sh
set -e
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
test "$(git -C ~/dvchd/ViScript rev-parse HEAD)" = "$(cat ~/vislogs/release-v0.5.0/FROZEN_SHA)"
# trên mps:
(cd ~/dvchd/ViScript/editors/vscode && npm install)
s=$(git -C ~/dvchd/ViScript status --porcelain --untracked-files=no) || exit 1; test -z "$s"
cd ~/dvchd/ViScript && ./bin/vis-vscode-pack --out ~/vislogs/release-v0.5.0/viscript-0.5.0.vsix --verify
```

Trên `ps`: `scp mps@mps:~/vislogs/release-v0.5.0/viscript-0.5.0.vsix /home/ps/vislogs/release-v0.5.0/viscript-0.5.0.vsix`.

Thiếu `node_modules/vscode-languageclient` ⇒ pack dừng exit 2 (fail-closed).
`git status` tracked phải sạch (`node_modules/` + `package-lock.json` là untracked sau
`npm install` — không commit chúng).

## 6. Đồng bộ stage + lắp 13 asset

```sh
cd /home/ps/ViScript
set -e
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
test "$(git -C /home/ps/ViScript rev-parse HEAD)" = "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)"
rsync -a --delete mps@mps:~/vislogs/release-v0.5.0/stage/macos-arm/    /home/ps/vislogs/release-v0.5.0/stage/macos-arm/
rsync -a --delete mps@mps:~/vislogs/release-v0.5.0/stage/macos-x64/    /home/ps/vislogs/release-v0.5.0/stage/macos-x64/
scp psvn:~/vislogs/release-v0.5.0/stage/windows-x64/vis-0.5.0-x86_64-pc-windows-msvc.zip psvn:~/vislogs/release-v0.5.0/stage/windows-x64/visup-0.5.0-x86_64-pc-windows-msvc.exe psvn:~/vislogs/release-v0.5.0/stage/windows-x64/channel-stable.json /home/ps/vislogs/release-v0.5.0/stage/windows-x64/  # Git Bash không bảo đảm có rsync server
./bin/vis-release-assets --stage /home/ps/vislogs/release-v0.5.0/stage \
  --vsix /home/ps/vislogs/release-v0.5.0/viscript-0.5.0.vsix --out /home/ps/vislogs/release-v0.5.0/assets --force \
  --url-base https://github.com/vifast-oss/ViScript/releases/download/v0.5.0
git rev-parse HEAD > /home/ps/vislogs/release-v0.5.0/assets-origin.sha   # marker HEAD-lúc-lắp trên ps (Bước 7 đối chiếu FROZEN_EXPECTED); KHÔNG chứng minh stage xuất xứ — Bước 4→5→6 phải chạy trọn, cấm chạy riêng fence này hậu đổi FROZEN_SHA
(cd /home/ps/vislogs/release-v0.5.0/assets && sha256sum -c SHA256SUMS) && test "$(ls -1 /home/ps/vislogs/release-v0.5.0/assets | wc -l)" = 13  # 12/12 OK, đúng 13 file
```

Chạy lắp lại lên `--out` đã tồn tại cần xoá thư mục cũ hoặc thêm `--force` — lưu ý
`--force` vẫn **từ chối** khi `--out` chứa thư mục con bên trong hoặc tệp lạ ngoài tập
12 asset + `SHA256SUMS` (= 13 mục): khi đó `rm -rf` thư mục `--out` cũ bằng tay rồi
lắp lại (thư mục tạm anh em `assets.tmp.<pid>` sót cạnh `--out` không chặn lắp mới,
chỉ cần dọn vệ sinh).
Assembler kiểm sha/size khớp channel, ruột archive, Identity + closure của
`.vsix`, date; người chạy **không** sửa `date` tay, không tự sinh/sửa
`SHA256SUMS` (assembler tự sinh file này rồi `sha256sum -c` ở trên tự đối chiếu).

## 7. Tag + GitHub Release (đủ 13, thành Latest)

Chỉ tag khi đã đi trọn Bước 2→6 tại chính HEAD đích (ghi `FROZEN_SHA` → gate đủ
cổng → build/lắp xong) và **không commit xen giữa Bước 2→7**; asset lắp ở Bước 6 phải dựng từ
chính `$FROZEN_EXPECTED` (stage build ở Bước 4 từ checkout đó — guard dưới chỉ
bắt lệch file/HEAD/SHA, không chứng minh xuất xứ asset). Nếu vào giữa chừng
hoặc HEAD đã tiến bằng commit mã sau Bước 4: quay lại Bước 2 ghi lại
`FROZEN_SHA`, Bước 3 gate lại, Bước 4 build lại, Bước 5 pack lại VSIX và
Bước 6 lắp lại cả bộ 13 asset từ stage của SHA đích (đừng chỉ gate+build rồi
tag trên asset cũ — guard SHA/log không chứng minh xuất xứ asset, xem trên).
Nếu tag/release đã tạo dở giữa chừng (không chạy lại nguyên fence — `git tag` trùng sẽ
dừng): tag đã tạo cục bộ nhưng chưa push → kiểm peel cục bộ
(`git rev-parse 'v0.5.0^{}'` phải bằng `$FROZEN_EXPECTED`, sai thì gỡ cục bộ
`git tag -d v0.5.0` rồi quay chuỗi Bước 2→7) kèm `git cat-file -t v0.5.0` phải bằng `tag`
(annotated; sai thì gỡ cục bộ rồi quay chuỗi như trên) rồi mới push tag + assert peel `ls-remote`
và chạy riêng `gh release create` ở Bước 7 (vẫn `--verify-tag`); tag đã push → kiểm
assert peel `ls-remote` == `$FROZEN_EXPECTED` trước rồi mới chạy riêng `gh release create`
(`--verify-tag` chỉ chứng minh tag tồn tại trên remote, không chứng minh đúng SHA);
create đã xong nhưng hậu-kiểm đỏ → chạy lại riêng 4 dòng hậu-kiểm cuối fence, không tạo lại.
Các fragment gh-only/push-only trên chỉ áp dụng **cùng ngày UTC** với lúc tạo tag — sang
ngày UTC mới, heading/`notes.md` sinh lại từ `CHANGELOG.md` tại `$FROZEN_EXPECTED` vẫn
mang ngày cũ nên assert ngày sẽ chặn: phải quay Bước 2 sửa heading cho khớp ngày tag mới,
gỡ tag cũ bắt buộc trước khi chốt — remote `git push origin :refs/tags/v0.5.0` + cục bộ
`git tag -d v0.5.0`, chỉ thực hiện khi chưa có Release như cổng ở mục dưới; hậu-kiểm xoá
sạch bằng hai mẫu chính xác + exit 0 và `git tag -l v0.5.0` rỗng như mục dưới — trước khi chốt
`FROZEN` mới rồi chạy lại chuỗi Bước 3→7 từ đầu (không bắt đầu từ assert peel giữa chừng;
tag cũ còn sót sẽ làm `git tag -a` của vòng mới dừng vì trùng tên).
Release đã tồn tại nhưng sai/thiếu asset thì xoá bằng `gh release delete v0.5.0 -R vifast-oss/ViScript --yes`
rồi tạo lại từ đầu, **chỉ khi chưa thành Latest** và chưa ai tiêu thụ bản đó (trước khi xoá,
chờ ~30 giây rồi kiểm `gh api repos/vifast-oss/ViScript/releases/latest --jq .tag_name`
hai lần liên tiếp cách nhau vài giây — endpoint `latest` có thể trễ nhất quán vài giây
ngay sau khi tạo; nếu một lần in `v0.5.0` thì Release đã là Latest, **không xoá**: bổ sung/thay asset bằng
`gh release upload v0.5.0 /home/ps/vislogs/release-v0.5.0/assets/<tên-file-thật> --clobber -R vifast-oss/ViScript` (thay `<tên-file-thật>` bằng tên asset cụ thể trong thư mục assets trước khi chạy — dán nguyên sẽ thành redirect tạo file rác và làm mất cờ `--clobber`)
(sau khi `sha256sum -c` trong thư mục assets đạt 12/12) sau khi assert peel
khớp `$FROZEN_EXPECTED`; asset **thừa** ngoài tập 13 thì xoá bằng
`gh release delete-asset v0.5.0 <tên-asset-thừa-thật> -R vifast-oss/ViScript --yes` (thay `<tên-asset-thừa-thật>` bằng tên ngoài tập 13 trong danh sách asset của Release trước khi chạy — dán nguyên sẽ thành redirect tạo file rác và làm mất cờ `-R`);
rồi chạy lại 4 dòng hậu-kiểm; nếu không rõ thì dừng, báo A0 xử lý tay).
Release đã tồn tại đúng asset nhưng notes mang heading ngày cũ (tạo dở qua ngày): dừng,
báo A0 xử lý tay — không tự sửa notes của Release đã tạo.
Tag đã push nhưng peel ≠ `$FROZEN_EXPECTED` (tag sai đích): chỉ khi **chưa có Release**
(`gh release view v0.5.0 -R vifast-oss/ViScript` báo không tồn tại) mới xoá tag remote bằng
`git push origin :refs/tags/v0.5.0` và cục bộ `git tag -d v0.5.0`, hậu-kiểm
`git ls-remote origin 'refs/tags/v0.5.0' 'refs/tags/v0.5.0^{}'` rỗng **và** lệnh thoát 0 (lỗi mạng/đăng nhập
thì stdout rỗng giả — dừng, không coi là đã xoá sạch) cùng `git tag -l v0.5.0` rỗng, rồi quay lại
Bước 2 chốt lại `FROZEN` và chạy chuỗi Bước 3→7 từ đầu — tuyệt đối không sửa nội dung
tag đã push; đã có Release gắn với tag sai thì dừng, báo A0 xử lý tay.

```bash
cd /home/ps/ViScript
set -euo pipefail
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES
# Chốt SHA đích bằng TAY: dán đầy đủ SHA của HEAD đã đóng băng vào FROZEN_EXPECTED
# (đối chiếu với FROZEN_SHA + log cổng tại $FROZEN_EXPECTED ở Bước 3; ghi file-không-đọc-lại như trước
# chỉ tự tham chiếu, không chống tag nhầm HEAD):
FROZEN_EXPECTED='<DÁN SHA ĐẦY ĐỦ CỦA HEAD ĐÃ ĐÓNG BĂNG>'
test -n "$FROZEN_EXPECTED"
test "$(cat /home/ps/vislogs/release-v0.5.0/FROZEN_SHA)" = "$FROZEN_EXPECTED" \
  || { echo "FROZEN_SHA lệch SHA dán — dừng"; exit 1; }
test "$(git rev-parse HEAD)" = "$FROZEN_EXPECTED" \
  || { echo "HEAD lệch SHA dán — dừng"; exit 1; }
git merge-base --is-ancestor 0f5bd4f2 "$FROZEN_EXPECTED" \
  || { echo "SHA đích không chứa H_code đã gate — dừng"; exit 1; }
test -s /home/ps/vislogs/release-v0.5.0/assets-origin.sha
test "$(cat /home/ps/vislogs/release-v0.5.0/assets-origin.sha)" = "$FROZEN_EXPECTED" \
  || { echo "assets lắp từ SHA khác SHA đích — quay lại chuỗi Bước 2→7 (gate/build/pack/lắp lại từ SHA đích)"; exit 1; }
test "$(ls /home/ps/vislogs/release-v0.5.0/assets | wc -l)" = "13"
test -z "$(find /home/ps/vislogs/release-v0.5.0/assets -mindepth 1 -type d -print -quit)"
mkdir -p /home/ps/vislogs/release-v0.5.0
git show "$FROZEN_EXPECTED:CHANGELOG.md" | sed -n '/^## v0.5.0/,/^## v0.4.0/p' | sed '$d' > /home/ps/vislogs/release-v0.5.0/notes.md
test -s /home/ps/vislogs/release-v0.5.0/notes.md
test "$(grep -c '^## v0.5.0' /home/ps/vislogs/release-v0.5.0/notes.md)" = 1
test "$(grep -c '^## ' /home/ps/vislogs/release-v0.5.0/notes.md)" = 1
test "$(grep -c '^- ' /home/ps/vislogs/release-v0.5.0/notes.md)" -ge 1
test -s /home/ps/vislogs/release-v0.5.0/gate-macos-full.log
tail -40 /home/ps/vislogs/release-v0.5.0/gate-macos-full.log | grep -q "\[exit=0\]" 
test -s /home/ps/vislogs/release-v0.5.0/gate-windows-full.log
tail -40 /home/ps/vislogs/release-v0.5.0/gate-windows-full.log | grep -q "vis-remote-exit=0"
grep -q "^# head_full: $FROZEN_EXPECTED\$" /home/ps/vislogs/release-v0.5.0/gate-macos-full.log
grep -q "^vis-gate-windows: HEAD khớp $(printf %s "$FROZEN_EXPECTED" | cut -c1-12)\$" /home/ps/vislogs/release-v0.5.0/gate-windows-full.log
python3 -c "import json,datetime;d=json.load(open('/home/ps/vislogs/release-v0.5.0/assets/channel-stable.json'));assert d['version']=='0.5.0' and d['date']!='1970-01-01' and d['date']<=datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%d'), d"
# Heading notes = ngày tag UTC hôm nay (T); channel theo ngày UTC pack: heading−channel đúng 0 hoặc +1 ngày.
# Heading đi trước hôm nay UTC (đặt dự kiến sát nửa đêm rồi tag chưa tới ngày) ⇒ chờ qua 0h UTC rồi chạy lại riêng từ đầu Bước 7.
# Chạy sát nửa đêm UTC: Bước 2 đặt heading = ngày tag DỰ KIẾN (có thể là ngày mai UTC) để qua assert này;
# bị chặn vì trễ ngày ⇒ quay Bước 2 sửa heading cho khớp ngày tag mới + chốt lại FROZEN rồi chạy lại Bước 3→7
# (lệch ≥2 ngày phải làm cả sửa heading lẫn pack lại cùng ngày tag ở Bước 4)
python3 -c "import json,re,datetime;m=re.search(r'^## v0\.5\.0 — (\d{4}-\d{2}-\d{2})\s*$',open('/home/ps/vislogs/release-v0.5.0/notes.md').read(),re.M);assert m,'heading sai định dạng (cần dạng ## v0.5.0 — YYYY-MM-DD không ngoặc)';h=datetime.date.fromisoformat(m.group(1));d=datetime.date.fromisoformat(json.load(open('/home/ps/vislogs/release-v0.5.0/assets/channel-stable.json'))['date']);t=datetime.datetime.now(datetime.timezone.utc).date();assert (h-d).days in (0,1) and h==t,(str(h),str(d),str(t))"
if LC_ALL=C.UTF-8 grep -qiE "chờ tag|chưa (tạo )?tag" /home/ps/vislogs/release-v0.5.0/notes.md; then echo "notes còn chữ 'chờ tag'/'chưa tạo tag' — quay Bước 2 bỏ ngoặc heading"; exit 1; fi
(cd /home/ps/vislogs/release-v0.5.0/assets && sha256sum -c SHA256SUMS >/dev/null)
grep -q "^## v0.5.0 — $(date -u +%F)$" /home/ps/vislogs/release-v0.5.0/notes.md || { echo "heading lệch hôm nay UTC tại thời điểm tag — quay Bước 2 sửa heading + chốt lại FROZEN rồi chạy lại Bước 3→7"; exit 1; }
git tag -a v0.5.0 -m "ViScript v0.5.0" "$FROZEN_EXPECTED"
test "$(git cat-file -t v0.5.0)" = "tag" || { echo "tag không phải annotated — git tag -d v0.5.0 rồi tạo lại bằng -a (nếu đã push sai: xem đoạn phục hồi đầu Bước 7)"; exit 1; }
git push origin v0.5.0
test "$(git ls-remote origin 'refs/tags/v0.5.0^{}' | awk '{print $1}')" = "$FROZEN_EXPECTED"
# Preflight trước ngày tag (máy phát hành): gh release view v0.4.0 -R vifast-oss/ViScript --json isDraft,isPrerelease,tagName
gh release create v0.5.0 /home/ps/vislogs/release-v0.5.0/assets/* \
  --verify-tag --latest -R vifast-oss/ViScript \
  --title "ViScript v0.5.0" --notes-file /home/ps/vislogs/release-v0.5.0/notes.md
# Các dòng hậu-kiểm qua releases/latest có thể đỏ giả trong vài giây đầu (con trỏ Latest
# chưa hội tụ): đỏ thì chờ ~30 giây rồi chạy lại riêng các dòng hậu-kiểm (tối đa 3 lần) trước khi kết luận lỗi thật.
test "$(gh api repos/vifast-oss/ViScript/releases/latest --jq .tag_name)" = "v0.5.0"
test "$(gh api repos/vifast-oss/ViScript/releases/latest --jq '[.draft,.prerelease]|@csv')" = "false,false"
test "$(gh api repos/vifast-oss/ViScript/releases/latest --jq '.assets|length')" = 13
test "$(gh release view v0.5.0 -R vifast-oss/ViScript --json isDraft,isPrerelease --jq '[.isDraft,.isPrerelease]|@csv')" = "false,false"
```

Thiếu 1 asset ⇒ Latest trỏ bản hỏng cho install one-line. Cấm `--draft`/`--prerelease`.

## 8. Smoke sống trên 3 máy

Download qua `releases/latest/download/...` có thể trễ quán tính vài giây ngay sau Bước 7:
smoke đỏ ở bước tải/`update` trong ~30 giây đầu thì chờ ~30 giây rồi chạy lại **nguyên
khối smoke trên đúng máy/arch đó, từ dòng tạo nhà (mktemp/GUID)** (mỗi lần chạy lại tự tạo nhà mới —
bỏ `$T`/`$T64`/`$DL` cũ, dọn chúng sau khi xong; nếu buộc tái dùng nhà cũ thì phải bắt đầu lại từ
`visup update stable`, đừng chạy riêng `default`/assert trên nhà dở) tối đa 3 lần chạy lại trước
khi kết luận lỗi thật. Riêng fence Rosetta: chạy lại từ dòng `set -eo pipefail` (kèm
`T64=$(mktemp -d)`) và giữ nguyên bọc `arch -x86_64 env VISUP_HOME="$T64"` cho mọi lệnh
gọi `visup`/`vis` trong fence (kể cả installer qua `arch -x86_64 bash -c ...`).

- `ps` (Linux) — chạy **cả khối trong một phiên shell** (`$T`/biến không bền qua phiên khác);
  shim chỉ xác định nhà bằng `VISUP_HOME` rồi mới tới `~/.visup`, và toolchain còn bị
  `VIS_TOOLCHAIN`/file pin theo cwd chi phối, nên: `cd "$T"`, gỡ pin kế thừa, rồi
  **update + default trước**, assert bằng `test` cứng sau:
  ```bash
  set -eo pipefail
  T=$(mktemp -d); cd "$T"
  unset VIS_TOOLCHAIN VISUP_DIST_SERVER VISUP_CA_CERT VISUP_DIST_KEY VISUP_RECURSION_DEPTH
  curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh -s -- --home "$T" --no-modify-path --no-toolchain
  VISUP_HOME="$T" "$T/bin/visup" update stable
  VISUP_HOME="$T" "$T/bin/visup" default stable
  out=$(VISUP_HOME="$T" "$T/bin/vis" --version) || exit 1; test "$out" = "vis 0.5.0" || exit 1
  out=$(VISUP_HOME="$T" "$T/bin/vis" run -e 'print(1)') || exit 1; test "$out" = "1" || exit 1
  out=$(VISUP_HOME="$T" "$T/bin/vis" run --vm -e 'print(2)') || exit 1; test "$out" = "2" || exit 1
  out=$(VISUP_HOME="$T" "$T/bin/visup" --version) || exit 1; test "$out" = "visup 0.5.0" || exit 1
  ```
  (gọi `visup update` trần ở nhà đã đặt default dạng số, hoặc `update 0.5.0` tường minh, đều 404 — xem `docs/VISUP.md`).
- `psvn` (Windows, một phiên PowerShell — chạy nguyên khối):
  ```powershell
  $ErrorActionPreference = 'Stop'
  $T = Join-Path $env:TEMP ('vis-smoke-' + [guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Force $T | Out-Null
  Set-Location $T
  Remove-Item Env:VISUP_HOME -ErrorAction SilentlyContinue
  Remove-Item Env:VIS_TOOLCHAIN -ErrorAction SilentlyContinue
  Remove-Item Env:VISUP_DIST_SERVER -ErrorAction SilentlyContinue
  Remove-Item Env:VISUP_CA_CERT -ErrorAction SilentlyContinue
  Remove-Item Env:VISUP_DIST_KEY -ErrorAction SilentlyContinue
  Remove-Item Env:VISUP_RECURSION_DEPTH -ErrorAction SilentlyContinue
  irm https://github.com/vifast-oss/ViScript/releases/latest/download/install.ps1 -OutFile install.ps1
  powershell -NoProfile -ExecutionPolicy Bypass -File .\install.ps1 -HomeDir "$T" -NoModifyPath -NoToolchain; if ($LASTEXITCODE -ne 0) { throw 'installer' }
  $env:VISUP_HOME = $T
  & "$T\bin\visup.exe" update stable; if ($LASTEXITCODE -ne 0) { throw 'smoke update' }
  & "$T\bin\visup.exe" default stable; if ($LASTEXITCODE -ne 0) { throw 'smoke default' }
  if ((& "$T\bin\vis.exe" --version) -ne 'vis 0.5.0') { throw 'smoke vis' }; if ($LASTEXITCODE -ne 0) { throw 'smoke vis exit' }
  if ((& "$T\bin\vis.exe" run -e 'print(1)') -ne '1') { throw 'smoke run' }; if ($LASTEXITCODE -ne 0) { throw 'smoke run exit' }
  if ((& "$T\bin\vis.exe" run --vm -e 'print(2)') -ne '2') { throw 'smoke run vm' }; if ($LASTEXITCODE -ne 0) { throw 'smoke run vm exit' }
  if ((& "$T\bin\visup.exe" --version) -ne 'visup 0.5.0') { throw 'smoke visup' }; if ($LASTEXITCODE -ne 0) { throw 'smoke visup exit' }
  ```
- `mps` (macOS) native (arm64 — chạy nguyên khối trong một phiên shell, y hệt khối `ps`):
  ```sh
  set -eo pipefail
  test "$(uname -m)" = "arm64"
  T=$(mktemp -d); cd "$T"
  unset VIS_TOOLCHAIN VISUP_DIST_SERVER VISUP_CA_CERT VISUP_DIST_KEY VISUP_RECURSION_DEPTH
  curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh -s -- --home "$T" --no-modify-path --no-toolchain
  VISUP_HOME="$T" "$T/bin/visup" update stable
  VISUP_HOME="$T" "$T/bin/visup" default stable
  out=$(VISUP_HOME="$T" "$T/bin/vis" --version) || exit 1; test "$out" = "vis 0.5.0" || exit 1
  out=$(VISUP_HOME="$T" "$T/bin/vis" run -e 'print(1)') || exit 1; test "$out" = "1" || exit 1
  out=$(VISUP_HOME="$T" "$T/bin/vis" run --vm -e 'print(2)') || exit 1; test "$out" = "2" || exit 1
  out=$(VISUP_HOME="$T" "$T/bin/visup" --version) || exit 1; test "$out" = "visup 0.5.0" || exit 1
  ```
  Bản `x86_64` phải có **nhà riêng** tạo+cài ngay trong fence dưới đây (dùng chung
  nhà arm64 sẽ trỏ nhầm toolchain theo tiến trình Rosetta; `update`/`default` cũng
  qua `arch` để không tạo toolchain aarch64 trong nhà x86_64):
  ```sh
  set -eo pipefail
  T64=$(mktemp -d)
  test -n "$T64"
  test -d "$T64"
  unset VIS_TOOLCHAIN VISUP_DIST_SERVER VISUP_CA_CERT VISUP_DIST_KEY VISUP_RECURSION_DEPTH
  arch -x86_64 bash -c 'curl -fsSL https://github.com/vifast-oss/ViScript/releases/latest/download/install.sh | sh -s -- --home "$1" --no-modify-path --no-toolchain' _ "$T64"
  test -x "$T64/bin/visup"
  cd "$T64"
  arch -x86_64 env VISUP_HOME="$T64" "$T64/bin/visup" update stable
  arch -x86_64 env VISUP_HOME="$T64" "$T64/bin/visup" default stable
  out=$(arch -x86_64 env VISUP_HOME="$T64" "$T64/bin/vis" --version) || exit 1; test "$out" = "vis 0.5.0" || exit 1
  out=$(arch -x86_64 env VISUP_HOME="$T64" "$T64/bin/vis" run -e 'print(1)') || exit 1; test "$out" = "1" || exit 1
  out=$(arch -x86_64 env VISUP_HOME="$T64" "$T64/bin/vis" run --vm -e 'print(2)') || exit 1; test "$out" = "2" || exit 1
  out=$(arch -x86_64 env VISUP_HOME="$T64" "$T64/bin/visup" --version) || exit 1; test "$out" = "visup 0.5.0" || exit 1
  ```
  Cả hai nhà đều là `mktemp` trống nên cache tải của visup rỗng — `update stable`
  qua HTTPS thật sự tải archive mới (bằng chứng `net-sig`).
- Tải lại từ Release và tự kiểm (thư mục tải độc lập, tự tạo ngay trong fence,
  không phụ thuộc `$T` ở trên). Trên Linux/macOS Unix:
  ```sh
  set -euo pipefail
  DL=$(mktemp -d)
  gh release download v0.5.0 -R vifast-oss/ViScript -D "$DL"
  test "$(ls -A "$DL" | wc -l)" = 13   # -A: kể cả dotfile/thư mục con lạ (gh download không tạo chúng)
  test "$(grep -cE '^[0-9a-f]{64} [ *]' "$DL/SHA256SUMS")" = 12
  (cd "$DL" && sha256sum -c SHA256SUMS)   # trên macOS thay bằng: shasum -a 256 -c SHA256SUMS
  ```
  Trên Windows (`psvn`, một phiên PowerShell):
  ```powershell
  $ErrorActionPreference = 'Stop'
  $DL = Join-Path $env:TEMP ('vis-dl-' + [guid]::NewGuid().ToString('N')); New-Item -ItemType Directory -Force $DL | Out-Null
  gh release download v0.5.0 -R vifast-oss/ViScript -D $DL; if ($LASTEXITCODE -ne 0) { throw 'gh download' }
  if (!(Test-Path "$DL\SHA256SUMS")) { throw 'thiếu SHA256SUMS trong thư mục tải' }
  $lines = @(Get-Content "$DL\SHA256SUMS" | Where-Object { $_ -match '\S' }); if ($lines.Count -ne 12) { throw 'SHA256SUMS không đủ 12 dòng' }
  foreach ($l in $lines) { $h, $f = $l -split '\s+', 2; $f = $f.Trim() -replace '^\*', ''; if ((Get-FileHash "$DL\$f").Hash.ToLower() -ne $h.Trim().ToLower()) { throw "lệch: $f" } }
  ```
  `update stable` qua HTTPS thành công là bằng chứng `net-sig` thật.

Chỉ tuyên bố phát hành xong sau khi smoke 3 máy đều đạt. Dừng ngay nếu:
gate đỏ mới, date 4 host lệch nhau, assembler fail bất kỳ kiểm nào, hoặc
release thiếu asset.

## 9. Hậu-Latest: commit nhãn pha T `[ST-00]` (sau khi Release có thật)

Trước hết quay về nhánh chính từ HEAD tách rời của bước tag (**chưa push** — push chỉ
sau khi qua cổng Latest ở dưới):
`unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR GIT_OBJECT_DIRECTORY GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_NAMESPACE GIT_CEILING_DIRECTORIES; cd /home/ps/ViScript && git checkout main && git pull --ff-only origin main && s=$(git status --porcelain --untracked-files=no) && test -z "$s" && ./bin/vis-docs-check`
(nơi làm việc là `main`, không phải `$FROZEN`; cây tracked phải sạch trước khi sửa nhãn pha T).
Chỉ khi `gh api repos/vifast-oss/ViScript/releases/latest --jq .tag_name` in
`v0.5.0` và tải lại từ Release đạt 12/12: đổi nốt các nhãn đang giữ ở pha đóng
băng — README/web/COMPATIBILITY/editor-README và các câu còn ghi `v0.4.0` là bản công
khai hiện hành/latest (CHEAT/SPEC/getting-started/cli/go-loi/VISUP/STATE/ROADMAP...) sang
"hiện hành `v0.5.0`"; link `tag/v0.4.0` → `tag/v0.5.0`; tên
`viscript-0.4.0.vsix` → `viscript-0.5.0.vsix`; output mẫu `vis 0.4.0` →
`vis 0.5.0`; nhãn version trong đúng 4 SVG marketing
(`fb-viscript-1080x1350.svg`, `fb-viscript-cai-dat-1080x1350.svg` ở cả
`resources/brand/` và `web/brand/`) **và** 4 PNG cùng tên — sửa SVG xong xuất lại
PNG bằng `rsvg-convert -w 2160 -h 2700 <file-thật>.svg -o <file-thật>.png` (thay `<file-thật>` bằng từng
cặp tên thật trong hai thư mục brand trước khi chạy, đủ 4 lần cho 4 cặp SVG — dán nguyên sẽ thành redirect tạo file rác; kích thước PNG
hiện tại) rồi soát thị giác; chữ trong artwork hai nơi đã lệch (resources ghi
318 hàm/26 module, web ghi 419/27) nên sửa trực tiếp từng bản, cấm copy chéo mù.
Riêng các ví dụ cơ chế trong `docs/VISUP.md` điền `0.4.0` vào chỗ `<version/spec>`
minh hoạ cú pháp (ghim bản, `+spec`, CI offline…) thì **giữ nguyên** — chỉ đoạn
khẳng định bản hiện hành mới lật; bảng nền tảng ở `README.md` cũng lật theo Latest.
Danh sách file:line đầy đủ không nằm ở tệp
checklist riêng — tự grep lại toàn repo `0.4.0`/`v0.4.0`, cụm "chờ tag"/"chưa tag"
và nhãn `Conditional GO` lúc chạy pha T,
giữ nguyên mốc lịch sử (CHANGELOG, sổ/báo cáo/archive, comment lịch sử trong
code, `Cargo.lock`); riêng `SPEC.md` chỉ sửa qua Agent 0.
Giữ nguyên mốc lịch sử "đóng băng 318" và mọi link `releases/latest/download`.
Commit docs-only này **không** retag; chạy lại `./bin/vis-docs-check` rồi push.
