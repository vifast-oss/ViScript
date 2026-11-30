#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# test/release/run.sh — canh đóng gói phát hành (VD-259, mở rộng ST-388b/VD-440).
#
# Mục tiêu: `cargo build --release` / `cargo install` của package vẫn build `test-child`
# (hợp đồng `CARGO_BIN_EXE_test-child` của test), nhưng **artifact phát hành** chỉ có `vis`.
# Phép kiểm này chứng minh:
#   1. metadata `release-bins` đúng một nguồn và bằng ["vis"];
#   2. `[[bin]] test-child` vẫn còn (không phá test);
#   3. `bin/vis-release --dry-run` sinh lệnh có `--bin vis`, không có `--bins`/`test-child`;
#   4. metadata chứa `test-child` bị từ chối;
#   5. staging thật (cargo giả tạo cả test-child trong target) **không** chép test-child;
#   6. ST-388b: sinh `SHA256SUMS` thật cho mọi artifact + tự verify exit 0; sửa 1 byte ⇒ đỏ;
#   7. ST-388b: `--target *-windows-*` ⇒ stage `vis.exe`, SHA256SUMS dùng tên tương đối;
#   8. ST-388b: host MINGW (`uname -s`) ⇒ stage `vis.exe`; allowlist vẫn cấm `test-child.exe`.
set -u

# ST-390a (VD-444 §3 W1): `vis-release` đặt EXE_EXT=".exe" khi `uname -s` khớp
# MINGW*/MSYS*/CYGWIN* — kể cả khi KHÔNG truyền `--target` (Cargo trên host Windows
# sinh `vis.exe`). Phép kiểm phải dùng **cùng** hậu tố cho bước staging "thường"
# (5/6), nếu không sẽ so nhầm `vis` với `vis.exe` (3 mục sai trên psvn, ST-389b).
HOST_EXE=""
case "$(uname -s 2>/dev/null || true)" in
    MINGW* | MSYS* | CYGWIN*) HOST_EXE=".exe" ;;
esac
HOST_BIN="vis${HOST_EXE}"
# `sha256sum` của Git Bash in `<hash> *<tên>` (binary mode), Linux in `<hash>  <tên>`.
# Regex dưới chấp nhận cả hai separator: một dấu cách + [dấu cách | dấu sao].
case "$HOST_BIN" in
    *.exe) HOST_BIN_RE='vis\.exe' ;;
    *) HOST_BIN_RE='vis' ;;
esac

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
REL="$ROOT/bin/vis-release"
CLI="$ROOT/crates/vis-cli/Cargo.toml"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fail=0
check() {
    if [ "$1" -eq 0 ]; then printf 'ok - %s\n' "$2"; else printf 'not ok - %s\n' "$2"; fail=$((fail + 1)); fi
}

# 1) `[package.metadata.vis] release-bins` phải đúng ["vis"].
meta="$(awk '
    /^[[:space:]]*\[/ { in_meta = ($0 ~ /^[[:space:]]*\[package\.metadata\.vis\][[:space:]]*$/); next }
    in_meta && /^[[:space:]]*release-bins[[:space:]]*=/ {
        s = $0
        sub(/^[^=]*=[[:space:]]*\[/, "", s)
        sub(/\][[:space:]]*$/, "", s)
        n = split(s, a, ",")
        for (i = 1; i <= n; i++) { gsub(/["[:space:]]/, "", a[i]); if (a[i] != "") print a[i] }
    }
' "$CLI" | paste -sd, -)"
[ "$meta" = "vis" ]; check $? "Cargo.toml: release-bins = [\"vis\"] (thật: [$meta])"

# 2) test-child vẫn khai báo làm bin của package (nếu bỏ sẽ gãy CARGO_BIN_EXE_test-child).
grep -Eq '^[[:space:]]*name[[:space:]]*=[[:space:]]*"test-child"' "$CLI"
check $? 'Cargo.toml: [[bin]] test-child vẫn còn cho test'

# Cargo giả: trả version hợp lệ; khi build thì tạo CẢ vis lẫn test-child trong target.
# ST-388b: cũng tạo vis.exe/test-child.exe và tôn trọng tầng `--target TRIPLE/release`.
mkdir -p "$TMP/bin"
cat >"$TMP/bin/cargo" <<'EOF'
#!/usr/bin/env bash
if [ "${1:-}" = "build" ]; then
    td="${CARGO_TARGET_DIR:?fake cargo cần CARGO_TARGET_DIR}"
    target=""
    prev=""
    for a in "$@"; do
        if [ "$prev" = "--target" ]; then target="$a"; fi
        prev="$a"
    done
    dir="$td/release"
    [ -n "$target" ] && dir="$td/$target/release"
    mkdir -p "$dir"
    printf '#!/bin/sh\nexit 0\n' >"$dir/vis"
    chmod +x "$dir/vis"
    printf 'MZ fake vis.exe\n' >"$dir/vis.exe"
    chmod +x "$dir/vis.exe"
    printf 'stale test-child — phải bị loại khỏi artifact\n' >"$dir/test-child"
    printf 'stale test-child.exe — phải bị loại khỏi artifact\n' >"$dir/test-child.exe"
    exit 0
fi
echo "cargo 1.100.0 (fake test/release)"
EOF
chmod +x "$TMP/bin/cargo"
FAKE_PATH="$TMP/bin:$PATH"

# 3) Lệnh build phải chỉ định `--bin vis`, không dùng `--bins` và không nhắc test-child.
out="$(PATH="$FAKE_PATH" "$REL" --dry-run 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? "vis-release --dry-run exit 0 (thật: $rc)"
printf '%s' "$out" | grep -q -- '--bin vis'; check $? 'dry-run: có `--bin vis`'
printf '%s' "$out" | grep -q -- '--bins'; [ $? -ne 0 ]; check $? 'dry-run: KHÔNG dùng `--bins`'
printf '%s' "$out" | grep -q -- '--bin test-child'; [ $? -ne 0 ]; check $? 'dry-run: không có `--bin test-child`'

# 3b) ST-388b: --target windows được nhận diện hậu tố .exe ngay cả trên host Linux.
out="$(PATH="$FAKE_PATH" "$REL" --target x86_64-pc-windows-msvc --dry-run 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? 'dry-run --target windows exit 0'
printf '%s' "$out" | grep -q "EXE_EXT='.exe'"; check $? "dry-run --target windows: EXE_EXT='.exe'"

# 3c) **ST-314a**: `--out-dir` vào gốc repo / tổ tiên / $HOME phải bị từ chối **trước** `rm -rf`.
out="$(PATH="$FAKE_PATH" "$REL" --out-dir "$ROOT" --dry-run 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? '--out-dir gốc repo ⇒ bị từ chối (thật: '"$rc"')'
printf '%s' "$out" | grep -q 'gốc repo hoặc tổ tiên'; check $? 'thông báo nêu gốc repo/tổ tiên'
out="$(PATH="$FAKE_PATH" "$REL" --out-dir "$ROOT/.." --dry-run 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? '--out-dir tổ tiên repo ⇒ bị từ chối (thật: '"$rc"')'
out="$(PATH="$FAKE_PATH" "$REL" --out-dir "$HOME" --dry-run 2>&1)"
rc=$?
home_real="$(cd "$HOME" && pwd -P)"
repo_real="$(cd "$ROOT" && pwd -P)"
case "$repo_real/" in
    "$home_real/"*) [ "$rc" -ne 0 ]; check $? '--out-dir $HOME ⇒ bị từ chối khi repo nằm trong HOME' ;;
    *) check 0 "--out-dir \$HOME: repo ngoài HOME — bỏ qua (HOME=$home_real)" ;;
esac
out="$(PATH="$FAKE_PATH" "$REL" --out-dir "$TMP/out-safe" --dry-run 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? '--out-dir ngoài repo ⇒ dry-run 0 (thật: '"$rc"')'

# 3d) **ST-314a (W4 F1)**: guard chặt — trong repo chỉ cho `target/`; `--force` chỉ xoá release cũ.
FAKE="$TMP/fake-repo"
mkdir -p "$FAKE/bin" "$FAKE/crates/vis-cli" "$FAKE/crates/vis-core/src" "$TMP/reltarget"
cp "$REL" "$FAKE/bin/vis-release"
cp "$ROOT/bin/_vis-toolchain.sh" "$FAKE/bin/_vis-toolchain.sh"
cp "$ROOT/Cargo.toml" "$FAKE/Cargo.toml"
cp "$CLI" "$FAKE/crates/vis-cli/Cargo.toml"
echo 'sentinel-source' >"$FAKE/crates/vis-core/src/lib.rs"
out="$(PATH="$FAKE_PATH" "$FAKE/bin/vis-release" --out-dir "$FAKE/crates" --force 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? '--out-dir <repo>/crates --force ⇒ bị từ chối (thật: '"$rc"')'
[ -e "$FAKE/crates/vis-core/src/lib.rs" ]; check $? 'source trong repo còn nguyên (guard trước rm -rf)'
printf '%s' "$out" | grep -q 'ngoài'; check $? 'thông báo nêu ngoài target/'
mkdir -p "$TMP/foreign"
echo 'du-lieu-khac' >"$TMP/foreign/ghi-chu.txt"
out="$(CARGO_TARGET_DIR="$TMP/reltarget" PATH="$FAKE_PATH" "$FAKE/bin/vis-release" --out-dir "$TMP/foreign" --force 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? '--force trên thư mục không phải release cũ ⇒ bị từ chối'
[ -e "$TMP/foreign/ghi-chu.txt" ]; check $? 'tệp lạ trong --out-dir còn nguyên'
printf '%s' "$out" | grep -q 'không phải thư mục release'; check $? 'thông báo nêu lý do'

# 4) Metadata có test-child ⇒ từ chối trước khi build.
sed 's/release-bins = \["vis"\]/release-bins = ["vis", "test-child"]/' "$CLI" >"$TMP/Cargo.toml"
out="$(VIS_RELEASE_CLI_MANIFEST="$TMP/Cargo.toml" PATH="$FAKE_PATH" "$REL" --dry-run 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? 'metadata có test-child ⇒ bị từ chối'
printf '%s' "$out" | grep -q 'test-child'; check $? 'thông báo từ chối nêu test-child'

# 5) Staging thật: target có test-child nhưng artifact phát hành chỉ có vis (+ giấy phép + SHA256SUMS).
out="$(CARGO_TARGET_DIR="$TMP/target" PATH="$FAKE_PATH" "$REL" --out-dir "$TMP/out" --force 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? "staging exit 0 (thật: $rc; $out)"
[ -x "$TMP/out/$HOST_BIN" ]; check $? "artifact có $HOST_BIN"
[ ! -e "$TMP/out/test-child" ]; check $? 'artifact KHÔNG có test-child'
[ ! -e "$TMP/out/test-child.exe" ]; check $? 'artifact KHÔNG có test-child.exe'
[ -e "$TMP/target/release/test-child" ]; check $? 'cargo giả đã tạo test-child trong target (phép kiểm có răng)'
la="$(ls -A "$TMP/out" 2>/dev/null | sort | paste -sd, -)"
[ "$la" = "LICENSE-APACHE,LICENSE-MIT,SHA256SUMS,$HOST_BIN" ]; check $? "artifact chỉ có $HOST_BIN + giấy phép + SHA256SUMS (thật: $la)"

# 6) SHA256SUMS thật + tự verify; ca âm sửa 1 byte ⇒ verify phải đỏ.
[ -f "$TMP/out/SHA256SUMS" ]; check $? 'artifact có SHA256SUMS'
grep -qE " [ *]${HOST_BIN_RE}\$" "$TMP/out/SHA256SUMS"; check $? "SHA256SUMS chứa dòng cho $HOST_BIN (tên tương đối)"
sha="$(cd "$TMP/out" && sha256sum -c SHA256SUMS 2>&1)"; rc=$?
[ "$rc" -eq 0 ]; check $? "sha256sum -c SHA256SUMS exit 0 (thật: $rc; $sha)"
printf '%s' "$sha" | grep -q "${HOST_BIN}: OK"; check $? "verify báo $HOST_BIN: OK"
printf '# van-ban-bi-sua-1-byte\n' >>"$TMP/out/$HOST_BIN"
(cd "$TMP/out" && sha256sum -c SHA256SUMS >/dev/null 2>&1); rc=$?
[ "$rc" -ne 0 ]; check $? "ca âm: sửa 1 byte ⇒ verify đỏ (thật: $rc)"

# 6b) Re-run --force trên chính artifact cũ (đã có SHA256SUMS) vẫn được, checksum sạch lại.
out="$(CARGO_TARGET_DIR="$TMP/target" PATH="$FAKE_PATH" "$REL" --out-dir "$TMP/out" --force 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? "--force re-run trên artifact đã có SHA256SUMS exit 0 (thật: $rc)"
(cd "$TMP/out" && sha256sum -c SHA256SUMS >/dev/null 2>&1); check $? 're-run: SHA256SUMS verify OK'

# 7) Đường .exe #1: --target x86_64-pc-windows-msvc (host Linux vẫn nhận diện).
out="$(CARGO_TARGET_DIR="$TMP/target-win" PATH="$FAKE_PATH" "$REL" --target x86_64-pc-windows-msvc --out-dir "$TMP/out-win" --force 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? "staging --target windows exit 0 (thật: $rc; $out)"
[ -x "$TMP/out-win/vis.exe" ]; check $? 'artifact windows có vis.exe'
# ST-390a: MSYS `stat("vis")` tự resolve sang `vis.exe` ⇒ `-e` nói dối. So tên thật bằng ls.
! ls -A "$TMP/out-win" 2>/dev/null | grep -qx 'vis'; check $? 'artifact windows KHÔNG có vis thường'
[ ! -e "$TMP/out-win/test-child.exe" ]; check $? 'artifact windows KHÔNG có test-child.exe'
la="$(ls -A "$TMP/out-win" 2>/dev/null | sort | paste -sd, -)"
[ "$la" = "LICENSE-APACHE,LICENSE-MIT,SHA256SUMS,vis.exe" ]; check $? "artifact windows đúng danh sách (thật: $la)"
grep -qE ' [ *]vis\.exe$' "$TMP/out-win/SHA256SUMS"; check $? 'SHA256SUMS windows chứa vis.exe (tên tương đối)'
(cd "$TMP/out-win" && sha256sum -c SHA256SUMS >/dev/null 2>&1); check $? 'SHA256SUMS windows tự verify exit 0'

# 8) Đường .exe #2: host MINGW (uname giả) — không cần --target.
mkdir -p "$TMP/mingw"
cat >"$TMP/mingw/uname" <<'EOF'
#!/usr/bin/env bash
echo MINGW64_NT-10.0-19045
EOF
chmod +x "$TMP/mingw/uname"
out="$(CARGO_TARGET_DIR="$TMP/target-mingw" PATH="$TMP/mingw:$FAKE_PATH" "$REL" --out-dir "$TMP/out-mingw" --force 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? "staging host MINGW exit 0 (thật: $rc; $out)"
[ -x "$TMP/out-mingw/vis.exe" ]; check $? 'artifact MINGW có vis.exe'
# ST-390a: cùng lý do — `stat("vis")` trên MSYS resolve sang `vis.exe`.
! ls -A "$TMP/out-mingw" 2>/dev/null | grep -qx 'vis'; check $? 'artifact MINGW KHÔNG có vis thường'
(cd "$TMP/out-mingw" && sha256sum -c SHA256SUMS >/dev/null 2>&1); check $? 'SHA256SUMS MINGW tự verify exit 0'

# 9) Ca âm: --force với test-child.exe trong out-dir phải bị từ chối (không xoá).
mkdir -p "$TMP/foreign-exe"
printf 'duplicate\n' >"$TMP/foreign-exe/test-child.exe"
out="$(CARGO_TARGET_DIR="$TMP/reltarget" PATH="$FAKE_PATH" "$REL" --out-dir "$TMP/foreign-exe" --force 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? '--force với test-child.exe ⇒ bị từ chối'
[ -e "$TMP/foreign-exe/test-child.exe" ]; check $? 'test-child.exe trong out-dir còn nguyên'

if [ "$fail" -ne 0 ]; then
    printf '# %s mục sai\n' "$fail" >&2
    exit 1
fi
printf '# release: PASS\n'
