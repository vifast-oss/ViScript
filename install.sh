#!/usr/bin/env sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# install.sh — trình cài đặt 1 dòng cho visup (ADR-011 Pha 3, ST-405a).
# POSIX sh, chạy được trên Linux & macOS.

set -eu

usage() {
  cat <<'USAGE'
dùng: install.sh [tùy chọn]
  --version <ver>        Phiên bản/kênh (mặc định: stable)
  --dist-server <url>    Máy chủ phân phối (mặc định: VISUP_DIST_SERVER hoặc GitHub releases)
  --home <dir>           Thư mục cài (mặc định: ${VISUP_HOME:-$HOME/.visup})
  --key <64-hex>         Khoá Ed25519 hex (có thể lặp lại)
  --from-dir <dir>       Cài ngoại tuyến từ thư mục cục bộ (không tải mạng)
  --dry-run              In kế hoạch rồi thoát 0, không đụng đĩa
  --no-modify-path       Không sửa PATH trong profile shell
  -h, --help             Trợ giúp
USAGE
}

VERSION="stable"
DIST_SERVER="${VISUP_DIST_SERVER:-https://github.com/vifast-oss/ViScript/releases/download}"
HOME_DIR="${VISUP_HOME:-${HOME:-}/.visup}"
FROM_DIR=""
DRY_RUN=0
NO_MODIFY_PATH=0
KEYS=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --version)
      [ "$#" -ge 2 ] || { echo "install.sh: --version cần giá trị" >&2; exit 2; }
      VERSION="$2"; shift 2 ;;
    --dist-server)
      [ "$#" -ge 2 ] || { echo "install.sh: --dist-server cần URL" >&2; exit 2; }
      DIST_SERVER="$2"; shift 2 ;;
    --home)
      [ "$#" -ge 2 ] || { echo "install.sh: --home cần đường dẫn" >&2; exit 2; }
      HOME_DIR="$2"; shift 2 ;;
    --key)
      [ "$#" -ge 2 ] || { echo "install.sh: --key cần giá trị" >&2; exit 2; }
      KEYS="${KEYS} $2"; shift 2 ;;
    --from-dir)
      [ "$#" -ge 2 ] || { echo "install.sh: --from-dir cần đường dẫn" >&2; exit 2; }
      FROM_DIR="$2"; shift 2 ;;
    --dry-run)
      DRY_RUN=1; shift ;;
    --no-modify-path)
      NO_MODIFY_PATH=1; shift ;;
    -h|--help)
      usage; exit 0 ;;
    *)
      echo "install.sh: tham số không hỗ trợ: $1" >&2; usage >&2; exit 2 ;;
  esac
done

detect_target() {
  os="$(uname -s 2>/dev/null || echo unknown)"
  arch="$(uname -m 2>/dev/null || echo unknown)"
  case "$arch" in
    x86_64|amd64) arch="x86_64" ;;
    aarch64|arm64) arch="aarch64" ;;
    *) echo "install.sh: kiến trúc không hỗ trợ: $arch" >&2; exit 1 ;;
  esac
  case "$os" in
    Linux) echo "${arch}-unknown-linux-gnu" ;;
    Darwin) echo "${arch}-apple-darwin" ;;
    *) echo "install.sh: hệ điều hành không hỗ trợ: $os" >&2; exit 1 ;;
  esac
}

sha256_check() {
  file="$1"
  want="$2"
  got=""
  if command -v sha256sum >/dev/null 2>&1; then
    got="$(sha256sum "$file" | awk '{print $1}')"
  elif command -v shasum >/dev/null 2>&1; then
    got="$(shasum -a 256 "$file" | awk '{print $1}')"
  else
    echo "install.sh: không tìm thấy sha256sum/shasum để kiểm tra SHA-256" >&2
    exit 1
  fi
  got_l="$(printf '%s' "$got" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz')"
  want_l="$(printf '%s' "$want" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz')"
  if [ "$got_l" != "$want_l" ]; then
    echo "install.sh: SHA-256 không khớp cho $file (mong $want_l, có $got_l)" >&2
    exit 1
  fi
}

TARGET="$(detect_target)"
SOURCE="network"
[ -n "$FROM_DIR" ] && SOURCE="from-dir:$FROM_DIR"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "plan:"
  echo "  target=$TARGET"
  echo "  home=$HOME_DIR"
  echo "  source=$SOURCE"
  echo "  version=$VERSION"
  echo "  modify_path=$([ "$NO_MODIFY_PATH" -eq 1 ] && echo no || echo yes)"
  exit 0
fi

mkdir -p "$HOME_DIR/bin"

VISUP_SRC=""
VISUP_SHA=""
if [ -n "$FROM_DIR" ]; then
  # ngoại tuyến: tìm visup trong from-dir
  if [ -f "$FROM_DIR/visup" ]; then
    VISUP_SRC="$FROM_DIR/visup"
  elif [ -f "$FROM_DIR/visup.exe" ]; then
    VISUP_SRC="$FROM_DIR/visup.exe"
  else
    # thử tên có target
    for f in "$FROM_DIR"/visup-* "$FROM_DIR"/visup; do
      [ -f "$f" ] || continue
      VISUP_SRC="$f"
      break
    done
  fi
  [ -n "$VISUP_SRC" ] || { echo "install.sh: không tìm thấy visup trong $FROM_DIR" >&2; exit 1; }
  if [ -f "$FROM_DIR/SHA256SUMS" ]; then
    base="$(basename "$VISUP_SRC")"
    VISUP_SHA="$(awk -v b="$base" '{n=$2; sub(/^\*/, "", n); if(n==b || n=="bin/"b) print $1}' "$FROM_DIR/SHA256SUMS" | head -n 1)"
    [ -n "$VISUP_SHA" ] || VISUP_SHA="$(awk '{print $1; exit}' "$FROM_DIR/SHA256SUMS")"
    sha256_check "$VISUP_SRC" "$VISUP_SHA"
  fi
else
  echo "install.sh: chế độ mạng chưa được triển khai đầy đủ trong script POSIX tối giản; dùng --from-dir hoặc cài visup thủ công." >&2
  echo "install.sh: gợi ý: tải visup từ $DIST_SERVER và chạy lại với --from-dir" >&2
  exit 1
fi

DEST="$HOME_DIR/bin/visup"
cp "$VISUP_SRC" "$DEST"
chmod 755 "$DEST"

# shim sync
VISUP_HOME="$HOME_DIR" "$DEST" shim sync >/dev/null 2>&1 || VISUP_HOME="$HOME_DIR" "$DEST" shim sync || true

# thêm PATH vào profile nếu cần
if [ "$NO_MODIFY_PATH" -eq 0 ]; then
  export_line="export PATH=\"$HOME_DIR/bin:\$PATH\""
  for prof in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
    [ -f "$prof" ] || continue
    if grep -F "$HOME_DIR/bin" "$prof" >/dev/null 2>&1; then
      continue
    fi
    printf '\n# visup\n%s\n' "$export_line" >> "$prof"
    break
  done
fi

echo "visup đã được cài vào $DEST"
