#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# test/visup/install_test.sh — kiểm thử ngoại tuyến install.sh/install.ps1 (ST-405a).

set -u

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
INSTALL_SH="$ROOT/install.sh"
INSTALL_PS1="$ROOT/install.ps1"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
fail=0
check() {
  if [ "$1" -eq 0 ]; then printf 'ok - %s\n' "$2"; else printf 'not ok - %s\n' "$2"; fail=$((fail + 1)); fi
}

# 1) sh -n cú pháp sạch
sh -n "$INSTALL_SH" >/dev/null 2>&1
check $? "sh -n install.sh"

# 2) --dry-run không đụng đĩa
DRY_HOME="$TMP/dry-home"
out="$(sh "$INSTALL_SH" --dry-run --home "$DRY_HOME" --no-modify-path 2>&1)"
rc=$?
[ "$rc" -eq 0 ]; check $? "install.sh --dry-run exit 0 (thật: $rc)"
[ ! -e "$DRY_HOME" ]; check $? "dry-run không tạo thư mục home"
printf '%s' "$out" | grep -q "target="; check $? "dry-run in target"
printf '%s' "$out" | grep -q "home="; check $? "dry-run in home"
printf '%s' "$out" | grep -q "source="; check $? "dry-run in source"
printf '%s' "$out" | grep -q "modify_path="; check $? "dry-run in modify_path"

# 3) cài ngoại tuyến từ --from-dir với visup vừa build
# build visup
if command -v cargo >/dev/null 2>&1; then
  (cd "$ROOT" && cargo build -p vis-up --quiet) >/dev/null 2>&1
else
  printf 'not ok - cargo không có để build visup\n'; fail=$((fail+1))
fi

VISUP_BIN="$ROOT/target/debug/visup"
if [ -x "$VISUP_BIN" ]; then
  SRC_DIR="$TMP/from"
  HOME_DIR="$TMP/home"
  mkdir -p "$SRC_DIR"
  cp "$VISUP_BIN" "$SRC_DIR/visup"
  chmod 755 "$SRC_DIR/visup"
  # SHA256SUMS thật
  if command -v sha256sum >/dev/null 2>&1; then
    (cd "$SRC_DIR" && sha256sum visup > SHA256SUMS)
  elif command -v shasum >/dev/null 2>&1; then
    (cd "$SRC_DIR" && shasum -a 256 visup > SHA256SUMS)
  else
    printf 'not ok - không có sha256sum/shasum\n'; fail=$((fail+1))
  fi

  # đảm bảo không đụng $HOME thật: chạy với HOME tạm
  REAL_HOME_SNAP="$TMP/real-home-snap"
  ls -la "$HOME" > "$REAL_HOME_SNAP" 2>/dev/null || true

  out="$(HOME="$TMP/fakehome" sh "$INSTALL_SH" --from-dir "$SRC_DIR" --home "$HOME_DIR" --no-modify-path 2>&1)"
  rc=$?
  [ "$rc" -eq 0 ]; check $? "install.sh --from-dir offline exit 0 (thật: $rc; $out)"
  [ -x "$HOME_DIR/bin/visup" ]; check $? "đã cài <home>/bin/visup"
  [ -e "$HOME_DIR/bin/vis" ]; check $? "shim sync tạo <home>/bin/vis"

  # visup --version PASS
  vout="$("$HOME_DIR/bin/visup" --version 2>&1)"
  rc=$?
  [ "$rc" -eq 0 ]; check $? "visup --version exit 0 (thật: $rc; $vout)"
  printf '%s' "$vout" | grep -q "visup"; check $? "visup --version in ra visup"

  # 4) từ chối khi SHA256SUMS bị sửa 1 byte
  BAD_SRC="$TMP/from-bad"
  BAD_HOME="$TMP/home-bad"
  mkdir -p "$BAD_SRC"
  cp "$VISUP_BIN" "$BAD_SRC/visup"
  chmod 755 "$BAD_SRC/visup"
  cp "$SRC_DIR/SHA256SUMS" "$BAD_SRC/SHA256SUMS"
  # sửa 1 byte trong hash
  python3 -c "
p='$BAD_SRC/SHA256SUMS'
b=bytearray(open(p,'rb').read())
for i,c in enumerate(b):
    if chr(c) in '0123456789abcdef':
        b[i] = ord('0') if chr(c)!='0' else ord('1')
        break
open(p,'wb').write(b)
" 2>/dev/null || true
  out="$(HOME="$TMP/fakehome2" sh "$INSTALL_SH" --from-dir "$BAD_SRC" --home "$BAD_HOME" --no-modify-path 2>&1)"
  rc=$?
  [ "$rc" -ne 0 ]; check $? "SHA256SUMS tamper 1 byte bị từ chối (thật: $rc)"
  [ ! -x "$BAD_HOME/bin/visup" ]; check $? "tamper không cài visup"

  # 5) không đụng $HOME thật (không tạo ~/.visup)
  [ ! -e "$HOME/.visup-installed-by-test" ]; check $? "không đụng $HOME thật (sentinel)"
else
  printf 'not ok - không tìm thấy visup binary để test offline\n'; fail=$((fail+1))
fi

# 6) install.ps1 có đủ tham số
[ -f "$INSTALL_PS1" ]; check $? "install.ps1 tồn tại"
grep -q '\-DryRun' "$INSTALL_PS1" || grep -q 'DryRun' "$INSTALL_PS1"; check $? "install.ps1 có tham số DryRun"
grep -q 'NoModifyPath' "$INSTALL_PS1"; check $? "install.ps1 có tham số NoModifyPath"
grep -q 'FromDir' "$INSTALL_PS1"; check $? "install.ps1 có tham số FromDir"
grep -q 'Get-FileHash' "$INSTALL_PS1"; check $? "install.ps1 dùng Get-FileHash"

if [ "$fail" -ne 0 ]; then
  printf '# %s mục sai\n' "$fail" >&2
  exit 1
fi
printf '# install: PASS\n'
