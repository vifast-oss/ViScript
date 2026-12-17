#!/usr/bin/env sh
# SPDX-License-Identifier: MIT OR Apache-2.0
# install.sh — trình cài đặt 1 dòng cho visup (ADR-011 Pha 3, ST-405a/ST-406a).
# POSIX sh, chạy được trên Linux & macOS.

set -eu

usage() {
  cat <<'USAGE'
dùng: install.sh [tùy chọn]
  --version <ver>        Phiên bản/kênh (mặc định: stable)
  --dist-server <url>    Máy chủ phân phối (mặc định: VISUP_DIST_SERVER hoặc GitHub releases)
  --home <dir>           Thư mục cài (mặc định: ${VIS_HOME:-$HOME/.vis})
  --key <64-hex>         Khoá Ed25519 hex (có thể lặp lại)
  --from-dir <dir>       Cài ngoại tuyến từ thư mục cục bộ (không tải mạng)
  --url <url>            Tải trực tiếp binary visup từ URL
  --sha256 <64-hex>      SHA-256 bắt buộc khi dùng --url
  --dry-run              In kế hoạch rồi thoát 0, không đụng đĩa
  --no-modify-path       Không sửa PATH trong profile shell
  --no-toolchain         Không tự tải toolchain sau khi cài visup
  -h, --help             Trợ giúp
USAGE
}

VERSION="stable"
DIST_SERVER="${VISUP_DIST_SERVER:-https://github.com/vifast-oss/ViScript/releases/download}"
HOME_DIR="${VIS_HOME:-${HOME:-}/.vis}"
FROM_DIR=""
URL_DL=""
SHA256_EXPECT=""
DRY_RUN=0
NO_MODIFY_PATH=0
NO_TOOLCHAIN=0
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
    --url)
      [ "$#" -ge 2 ] || { echo "install.sh: --url cần giá trị" >&2; exit 2; }
      URL_DL="$2"; shift 2 ;;
    --sha256)
      [ "$#" -ge 2 ] || { echo "install.sh: --sha256 cần giá trị" >&2; exit 2; }
      SHA256_EXPECT="$2"; shift 2 ;;
    --dry-run)
      DRY_RUN=1; shift ;;
    --no-modify-path)
      NO_MODIFY_PATH=1; shift ;;
    --no-toolchain)
      NO_TOOLCHAIN=1; shift ;;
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

sha256_file() {
  file="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$file" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$file" | awk '{print $1}'
  else
    echo "install.sh: không tìm thấy sha256sum/shasum để kiểm tra SHA-256" >&2
    exit 1
  fi
}

is_hex64() {
  case "$1" in
    *[!0-9a-fA-F]*) return 1 ;;
  esac
  [ "${#1}" -eq 64 ]
}

sha256_check() {
  file="$1"
  want="$2"
  if ! is_hex64 "$want"; then
    echo "install.sh: SHA-256 mong đợi không phải 64 ký tự hex: $want" >&2
    exit 1
  fi
  got="$(sha256_file "$file")"
  got_l="$(printf '%s' "$got" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz')"
  want_l="$(printf '%s' "$want" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz')"
  if ! is_hex64 "$got_l"; then
    echo "install.sh: SHA-256 tính được không hợp lệ cho $file: $got_l" >&2
    exit 1
  fi
  if [ "$got_l" != "$want_l" ]; then
    echo "install.sh: SHA-256 không khớp cho $file (mong $want_l, có $got_l)" >&2
    exit 1
  fi
}

download_file() {
  url="$1"
  out="$2"
  case "$url" in
    https://*) ;;
    http://127.0.0.1[:/]*|http://localhost[:/]*|http://\[::1\][:/]*) ;;
    *) echo "install.sh: từ chối URL không an toàn (chỉ HTTPS hoặc HTTP loopback): $url" >&2; exit 1 ;;
  esac
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL -o "$out" "$url"
  elif command -v wget >/dev/null 2>&1; then
    wget -qO "$out" "$url"
  else
    echo "install.sh: cần curl hoặc wget để tải mạng" >&2
    exit 1
  fi
}

sha256_from_sums() {
  sums_file="$1"
  name="$2"
  awk -v b="$name" '{
    n=$2; sub(/^\*/, "", n);
    if (n==b || n=="bin/"b) { print $1; exit }
  }' "$sums_file"
}

is_channel() {
  case "$1" in
    stable|beta|nightly) return 0 ;;
    *) return 1 ;;
  esac
}

validate_version() {
  v="$1"
  [ -n "$v" ] || { echo "install.sh: phiên bản rỗng không hợp lệ" >&2; exit 1; }
  case "$v" in
    *..*|*/*|*\\*) echo "install.sh: phiên bản chứa ký tự cấm: $v" >&2; exit 1 ;;
  esac
  # chỉ cho phép [0-9A-Za-z._-]
  bad="$(printf '%s' "$v" | tr -d '0-9A-Za-z._-')"
  if [ -n "$bad" ]; then
    echo "install.sh: phiên bản chứa ký tự không hợp lệ: $v" >&2
    exit 1
  fi
}

parse_channel_version() {
  json_file="$1"
  # trích "version":"..." bằng sed/awk thuần POSIX, không dùng jq
  sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$json_file" | head -n 1
}

TARGET="$(detect_target)"
SOURCE="network"
[ -n "$FROM_DIR" ] && SOURCE="from-dir:$FROM_DIR"
[ -n "$URL_DL" ] && SOURCE="url:$URL_DL"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "plan:"
  echo "  target=$TARGET"
  echo "  home=$HOME_DIR"
  echo "  source=$SOURCE"
  echo "  version=$VERSION"
  if [ -n "$FROM_DIR" ]; then
    echo "  url="
  elif [ -n "$URL_DL" ]; then
    echo "  url=$URL_DL"
  else
    base="${DIST_SERVER%/}"
    dl_base="$base"
    case "$base" in
      */releases/latest/download) dl_base="${base%/latest/download}/download" ;;
    esac
    if is_channel "$VERSION"; then
      case "$base" in
        */releases/download) ch_url="${base%/releases/download}/releases/latest/download/channel-${VERSION}.json" ;;
        *) ch_url="${base}/channel-${VERSION}.json" ;;
      esac
      echo "  url=${ch_url} (fallback releases/latest/download/SHA256SUMS) -> ${dl_base}/v<ver>/visup-<ver>-${TARGET}"
    else
      ver="${VERSION#v}"
      echo "  url=${dl_base}/v${ver}/visup-${ver}-${TARGET}"
    fi
  fi
  echo "  modify_path=$([ "$NO_MODIFY_PATH" -eq 1 ] && echo no || echo yes)"
  if [ "$NO_TOOLCHAIN" -eq 1 ] || [ -n "$FROM_DIR" ] || [ -n "$URL_DL" ]; then
    echo "  toolchain=skip"
  elif is_channel "$VERSION"; then
    echo "  toolchain=auto ($VERSION)"
  else
    echo "  toolchain=auto (${VERSION#v})"
  fi
  exit 0
fi

TMP_DL=""
TMP_DEST=""
cleanup_tmp() {
  if [ -n "${TMP_DEST:-}" ] && [ -f "$TMP_DEST" ]; then
    rm -f "$TMP_DEST"
  fi
  if [ -n "$TMP_DL" ] && [ -d "$TMP_DL" ]; then
    rm -rf "$TMP_DL"
  fi
}
trap cleanup_tmp EXIT INT TERM

if [ -n "${KEYS# }" ] || [ -n "${VISUP_DIST_KEY:-}" ]; then
  echo "install.sh: từ chối --key/VISUP_DIST_KEY vì bootstrap chưa xác minh được chữ ký Ed25519 của binary visup (chỉ có SHA256SUMS qua HTTPS) — bỏ --key, hoặc cài visup sẵn có rồi dùng 'visup install/update --key'" >&2
  exit 2
fi

mkdir -p "$HOME_DIR/bin"

VISUP_SRC=""
if [ -n "$FROM_DIR" ]; then
  # **ST-1266**: ngoại tuyến: ưu tiên visup-*-$TARGET đúng OS/arch; tránh lấy nhầm target khác.
  VISUP_SRC=""
  for f in "$FROM_DIR"/visup-*-"$TARGET" "$FROM_DIR"/visup-*-"$TARGET".exe; do
    [ -f "$f" ] || continue
    if [ -n "$VISUP_SRC" ] && [ "$VISUP_SRC" != "$f" ]; then
      echo "install.sh: có nhiều visup khớp target $TARGET trong $FROM_DIR — chỉ giữ một bản" >&2
      exit 2
    fi
    VISUP_SRC="$f"
  done
  if [ -z "$VISUP_SRC" ]; then
    if [ -f "$FROM_DIR/visup" ]; then
      VISUP_SRC="$FROM_DIR/visup"
    elif [ -f "$FROM_DIR/visup.exe" ]; then
      VISUP_SRC="$FROM_DIR/visup.exe"
    fi
  fi
  if [ -z "$VISUP_SRC" ]; then
    for f in "$FROM_DIR"/visup-*; do
      [ -f "$f" ] || continue
      echo "install.sh: không tìm thấy visup cho target $TARGET trong $FROM_DIR (thấy $(basename "$f"))" >&2
      exit 1
    done
    echo "install.sh: không tìm thấy visup trong $FROM_DIR" >&2
    exit 1
  fi
  if [ -f "$FROM_DIR/SHA256SUMS" ]; then
    base="$(basename "$VISUP_SRC")"
    VISUP_SHA="$(sha256_from_sums "$FROM_DIR/SHA256SUMS" "$base")"
    [ -n "$VISUP_SHA" ] || { echo "install.sh: không tìm thấy SHA-256 cho $base trong SHA256SUMS" >&2; exit 1; }
    sha256_check "$VISUP_SRC" "$VISUP_SHA"
  fi
else
  TMP_DL="$(mktemp -d)"
  if [ -n "$URL_DL" ]; then
    VISUP_SRC="$TMP_DL/visup.dl"
    download_file "$URL_DL" "$VISUP_SRC"
    if [ -n "$SHA256_EXPECT" ]; then
      sha256_check "$VISUP_SRC" "$SHA256_EXPECT"
    else
      # thử tải .sha256 hoặc SHA256SUMS cùng thư mục
      url_dir="$(dirname "$URL_DL")"
      name="$(basename "$URL_DL")"
      got_hash=""
      if download_file "$url_dir/$name.sha256" "$TMP_DL/file.sha256" 2>/dev/null; then
        got_hash="$(awk 'NF>=1{print $1; exit}' "$TMP_DL/file.sha256")"
      elif download_file "$url_dir/SHA256SUMS" "$TMP_DL/SHA256SUMS" 2>/dev/null; then
        got_hash="$(sha256_from_sums "$TMP_DL/SHA256SUMS" "$name")"
      fi
      [ -n "$got_hash" ] || { echo "install.sh: tải mạng yêu cầu --sha256 hoặc SHA256SUMS/.sha256 cùng URL để xác thực" >&2; exit 1; }
      sha256_check "$VISUP_SRC" "$got_hash"
    fi
  else
    base="${DIST_SERVER%/}"
    dl_base="$base"
    case "$base" in
      */releases/latest/download) dl_base="${base%/latest/download}/download" ;;
    esac
    if is_channel "$VERSION"; then
      VER=""
      case "$base" in
        */releases/download)
          ch_first="${base%/releases/download}/releases/latest/download/channel-${VERSION}.json"
          ch_second="${base}/channel-${VERSION}.json" ;;
        *) ch_first="${base}/channel-${VERSION}.json"; ch_second="" ;;
      esac
      if download_file "$ch_first" "$TMP_DL/channel.json" 2>/dev/null; then
        VER="$(parse_channel_version "$TMP_DL/channel.json")"
      fi
      if [ -z "$VER" ] && [ -n "$ch_second" ]; then
        if download_file "$ch_second" "$TMP_DL/channel.json" 2>/dev/null; then
          VER="$(parse_channel_version "$TMP_DL/channel.json")"
        fi
      fi
      if [ -z "$VER" ]; then
        # GitHub Releases không lưu asset ở gốc download/: phân giải kênh qua
        # releases/latest/download/SHA256SUMS rồi suy version theo TARGET.
        latest_root="${base%/releases/download}"
        if ! download_file "${latest_root}/releases/latest/download/SHA256SUMS" "$TMP_DL/SHA256SUMS.latest" 2>/dev/null; then
          download_file "${base}/latest/download/SHA256SUMS" "$TMP_DL/SHA256SUMS.latest"
        fi
        hit="$(grep -o "visup-[0-9][^ ]*${TARGET}" "$TMP_DL/SHA256SUMS.latest" | head -n 1)"
        VER="$(printf '%s' "$hit" | sed -e 's/^visup-//' -e "s/-${TARGET}.*$//")"
      fi
      [ -n "$VER" ] || { echo "install.sh: không đọc được version từ channel-${VERSION}.json hay releases/latest" >&2; exit 1; }
      validate_version "$VER"
    else
      VER="${VERSION#v}"
      validate_version "$VER"
    fi
    NAME="visup-${VER}-${TARGET}"
    BIN_URL="${dl_base}/v${VER}/${NAME}"
    SUM_URL="${dl_base}/v${VER}/SHA256SUMS"
    VISUP_SRC="$TMP_DL/visup.dl"
    download_file "$BIN_URL" "$VISUP_SRC"
    download_file "$SUM_URL" "$TMP_DL/SHA256SUMS"
    WANT="$(sha256_from_sums "$TMP_DL/SHA256SUMS" "$NAME")"
    [ -n "$WANT" ] || { echo "install.sh: không tìm thấy SHA-256 cho $NAME trong SHA256SUMS" >&2; exit 1; }
    if [ -n "$SHA256_EXPECT" ]; then
      # nếu người dùng truyền --sha256, ưu tiên và vẫn phải khớp
      want_l="$(printf '%s' "$SHA256_EXPECT" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz')"
      sum_l="$(printf '%s' "$WANT" | tr 'ABCDEFGHIJKLMNOPQRSTUVWXYZ' 'abcdefghijklmnopqrstuvwxyz')"
      if [ "$want_l" != "$sum_l" ]; then
        echo "install.sh: --sha256 không khớp SHA256SUMS từ dist" >&2
        exit 1
      fi
    fi
    sha256_check "$VISUP_SRC" "$WANT"
  fi
fi

DEST="$HOME_DIR/bin/visup"
TMP_DEST="${DEST}.tmp.$$"
cp "$VISUP_SRC" "$TMP_DEST"
chmod 755 "$TMP_DEST"
mv -f "$TMP_DEST" "$DEST"
TMP_DEST=""

# shim sync (**VD-586/P12**: hỏng vẫn thử lần hai như cũ, nhưng phải in cảnh báo
# stderr — không nuốt lặng; không đổi mã thoát của installer ở sóng này)
VIS_HOME="$HOME_DIR" "$DEST" shim sync >/dev/null 2>&1 || VIS_HOME="$HOME_DIR" "$DEST" shim sync || echo "cảnh báo: visup shim sync hỏng (tiếp tục cài đặt; shim có thể thiếu — chạy lại 'visup shim sync' sau)" >&2

# thêm PATH vào profile theo $SHELL hiện hành nếu cần
if [ "$NO_MODIFY_PATH" -eq 0 ]; then
  export_line="export PATH=\"$HOME_DIR/bin:\$PATH\""
  shell_name="$(basename "${SHELL:-sh}" 2>/dev/null || echo sh)"
  case "$shell_name" in
    zsh) prof="$HOME/.zshrc" ;;
    bash)
      if [ -f "$HOME/.bashrc" ]; then prof="$HOME/.bashrc"; else prof="$HOME/.profile"; fi
      ;;
    fish)
      prof="$HOME/.config/fish/config.fish"
      export_line="set -gx PATH \"$HOME_DIR/bin\" \$PATH"
      mkdir -p "$HOME/.config/fish" 2>/dev/null || true
      ;;
    *) prof="$HOME/.profile" ;;
  esac
  if [ -f "$prof" ] && grep -F "$HOME_DIR/bin" "$prof" >/dev/null 2>&1; then
    echo "PATH đã có trong $prof"
  else
    printf '\n# ViScript (visup)\n%s\n' "$export_line" >> "$prof" 2>/dev/null || true
    echo "đã thêm PATH vào $prof"
  fi
  echo "nạp lại shell hoặc chạy: $export_line"
fi

# Tự tải toolchain và đặt mặc định để `vis` chạy ngay sau cài 1 dòng:
# máy mới hay máy đã có bản cũ chạy lại installer này là đủ.
# `visup update` chỉ nhận tên kênh (nó tải channel-<kênh>.json); khi nhà chưa có
# default nó tự đặt version vừa cài làm default, khi đã có default thì giữ nguyên —
# nên bản ghim phải đi qua kênh stable trên dist của chính bản đó
# rồi mới `default <version>`; lỗi mạng ở bước này chỉ cảnh báo kèm lệnh chạy
# tay (visup/shim/PATH đã cài xong ở trên), không làm installer dừng.
tc_done=0
if [ "$NO_TOOLCHAIN" -eq 0 ]; then
  if [ -n "$FROM_DIR" ]; then
    tc_unsigned="--allow-unsigned"
    if "$DEST" --version 2>/dev/null | grep -q "(+embedded-key"; then
      tc_unsigned=""
    fi
    echo "cảnh báo: bỏ qua tự tải toolchain vì cài ngoại tuyến bằng --from-dir (không gọi mạng); khi có mạng chạy tay:" >&2
    echo "  VIS_HOME=\"$HOME_DIR\" \"$DEST\" install stable $tc_unsigned" >&2
    echo "  VIS_HOME=\"$HOME_DIR\" \"$DEST\" default stable" >&2
  else
    if is_channel "$VERSION"; then
      tc_spec="$VERSION"
      tc_default="$VERSION"
      tc_bases="${DIST_SERVER%/}"
    elif [ -n "$URL_DL" ]; then
      tc_spec="stable"
      tc_default="stable"
      tc_bases="$(dirname "$URL_DL")"
    else
      tc_spec="$VER"
      tc_default="$VER"
      tc_bases="${DIST_SERVER%/}"
    fi
    # ST-1257: visup có khoá nhúng (marker (+embedded-key …) ở --version) ⇒ manifest tự
    # xác minh Ed25519, KHÔNG truyền --allow-unsigned; chưa nhúng (bản cũ) ⇒ truyền cờ + cảnh báo.
    tc_unsigned="--allow-unsigned"
    if "$DEST" --version 2>/dev/null | grep -q "(+embedded-key"; then
      tc_unsigned=""
    else
      echo "cảnh báo: tải toolchain với --allow-unsigned vì bootstrap visup chỉ neo bằng SHA256SUMS qua HTTPS (chưa có khoá Ed25519 nhúng); khi bản phát hành đã ký, cài tay bằng 'visup install --key <64-hex>'" >&2
    fi
    echo "đang tải toolchain $tc_spec ..."
    for tc_base in $tc_bases; do
      if VIS_HOME="$HOME_DIR" "$DEST" install "$tc_spec" --dist-server "$tc_base" $tc_unsigned; then
        tc_done=1
        break
      fi
    done
    if [ "$tc_done" -eq 0 ] && [ -z "$URL_DL" ]; then
      # Dự phòng cuối: dist mặc định của visup (GitHub Releases bản mới nhất).
      if VIS_HOME="$HOME_DIR" "$DEST" install "$tc_spec" $tc_unsigned; then
        tc_done=1
      fi
    fi
    if [ "$tc_done" -eq 1 ] && VIS_HOME="$HOME_DIR" "$DEST" default "$tc_default"; then
      echo "toolchain mặc định: $tc_default"
    else
      echo "cảnh báo: tự tải toolchain thất bại (visup đã cài; 'vis' có thể chưa chạy được). Chạy tay:" >&2
      echo "  VIS_HOME=\"$HOME_DIR\" \"$DEST\" install $tc_spec --dist-server ${tc_bases%% *} $tc_unsigned" >&2
      echo "  VIS_HOME=\"$HOME_DIR\" \"$DEST\" default $tc_default" >&2
    fi
  fi
fi

echo "visup đã được cài vào $DEST"
