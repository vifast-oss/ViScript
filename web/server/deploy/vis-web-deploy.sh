#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# vis-web-deploy.sh - triển khai viscript.vifast.org bằng máy chủ ViScript TRỰC TIẾP.
#
# Không dùng nginx: image chạy `vis run web/server/main.vis`; Traefik của Coolify
# trên cùng host lo TLS/HTTP2. Mỗi lần deploy tạo build-<ts>/ gồm:
#   vis           binary release của repo này
#   server/       web/server (main.vis + lib/*.vis + i18n/*.json)
#   dist/         web/dist (đã qua vis-web-build)
#   docs/         Markdown guide docs/<lang>/guide/*.md (render động)
#   Dockerfile, .dockerignore
# docker-compose.yml ở remote dùng ${VIS_BUILD_DIR} trong .env để chọn build-<ts>.
#
# MẶC ĐỊNH DRY-RUN: chỉ in lệnh, không đổi remote. Thêm --apply để triển khai thật.
# Dữ liệu SQLite nằm trong named volume `viscript-web_viscript-data` (không mất khi rebuild).
# Secrets nằm ở /opt/viscript-web/.env (chmod 600); lần đầu script tự sinh ADMIN_PASSWORD/STATS_SALT.
set -euo pipefail

MODE="dry-run"; BUILD=0
for a in "$@"; do
  case "$a" in
    --apply) MODE="apply" ;;
    --build) BUILD=1 ;;
    -h|--help) echo "dùng: vis-web-deploy [--build] [--apply]   (mặc định dry-run)"; exit 0 ;;
    *) echo "tham số lạ: $a" >&2; exit 2 ;;
  esac
done

ROOT="${VIS_WEB_ROOT:-$(cd "$(dirname "$0")/../../.." && pwd)}"
SSH_TARGET="${VIS_WEB_SSH:-root@100.104.111.17}"
REMOTE_DIR="${VIS_WEB_REMOTE_DIR:-/opt/viscript-web}"
DIST="$ROOT/web/dist"
DEPLOY_SRC="$ROOT/web/server/deploy"
VIS_BIN="${VIS_BIN:-$ROOT/target/release/vis}"
TS="$(date +%Y%m%d%H%M%S)"
BUILD_DIR="build-$TS"

run() {  # in lệnh; chỉ thực thi khi MODE=apply
  printf '+ %s\n' "$*"
  if [ "$MODE" = apply ]; then eval "$@"; fi
}

if [ "$BUILD" = 1 ]; then
  # shellcheck source=../../../bin/_vis-toolchain.sh
  source "$ROOT/bin/_vis-toolchain.sh"
  CARGO_BIN="$(vis_find_cargo vis-web-deploy)"
  run "\"$ROOT/bin/vis-web-build\" --apply"
  run "cd \"$ROOT\" && \"$CARGO_BIN\" build --release -p vis-cli"
fi

# Tiền kiểm cục bộ (chạy thật cả ở dry-run).
test -f "$DIST/SHA256SUMS" || { echo "thiếu $DIST/SHA256SUMS - chạy bin/vis-web-build --apply trước" >&2; exit 3; }
test -x "$VIS_BIN" || { echo "thiếu binary $VIS_BIN - chạy cargo build --release -p vis-cli (hoặc thêm --build)" >&2; exit 3; }
test -f "$ROOT/web/server/main.vis" || { echo "thiếu web/server/main.vis" >&2; exit 3; }
test -d "$ROOT/web/server/lib" || { echo "thiếu web/server/lib" >&2; exit 3; }
test -d "$ROOT/docs/vi/guide" || { echo "thiếu docs/vi/guide (nguồn Markdown)" >&2; exit 3; }
for f in Dockerfile docker-compose.yml .dockerignore; do
  test -f "$DEPLOY_SRC/$f" || { echo "thiếu $DEPLOY_SRC/$f" >&2; exit 3; }
done

WASM_NAME="$(basename "$(ls "$DIST"/assets/vis-wasm-run-*.wasm 2>/dev/null | head -n 1)" 2>/dev/null || true)"
[ -n "$WASM_NAME" ] || WASM_NAME="vis-wasm-run-<sha8>.wasm"

echo "# build dir: $BUILD_DIR"
echo "# binary:   $VIS_BIN ($(stat -c '%s' "$VIS_BIN" 2>/dev/null || echo '?') B)"
echo "# dist:     $DIST"

run "ssh $SSH_TARGET \"install -d -m 0755 $REMOTE_DIR && install -d -m 0755 $REMOTE_DIR/$BUILD_DIR\""
run "rsync -az \"$DIST/\" \"$SSH_TARGET:$REMOTE_DIR/$BUILD_DIR/dist/\""
run "rsync -az --exclude static/ \"$ROOT/web/server/\" \"$SSH_TARGET:$REMOTE_DIR/$BUILD_DIR/server/\""
run "rsync -az \"$ROOT/docs/\" \"$SSH_TARGET:$REMOTE_DIR/$BUILD_DIR/docs/\""
run "rsync -az \"$VIS_BIN\" \"$SSH_TARGET:$REMOTE_DIR/$BUILD_DIR/vis\""
run "rsync -az \"$DEPLOY_SRC/Dockerfile\" \"$DEPLOY_SRC/.dockerignore\" \"$SSH_TARGET:$REMOTE_DIR/$BUILD_DIR/\""
run "rsync -az \"$DEPLOY_SRC/docker-compose.yml\" \"$SSH_TARGET:$REMOTE_DIR/docker-compose.yml\""

# Chuỗi áp trên remote: kiểm băm, chmod binary, bảo đảm .env + chọn build dir,
# kiểm cú pháp compose rồi build/up. `--env-file .env` giữ secrets ngoài image.
REMOTE_APPLY="cd $REMOTE_DIR && set -e && \
  test -f $BUILD_DIR/dist/SHA256SUMS && \
  (cd $BUILD_DIR/dist && sha256sum -c SHA256SUMS >/dev/null) && \
  chmod 0755 $BUILD_DIR/vis && \
  if [ ! -f .env ]; then umask 077; printf 'ADMIN_PASSWORD=%s\nSTATS_SALT=%s\n' \"\$(openssl rand -hex 16)\" \"\$(openssl rand -hex 16)\" > .env; fi && \
  chmod 600 .env && \
  sed -i '/^VIS_BUILD_DIR=/d' .env && \
  printf 'VIS_BUILD_DIR=$BUILD_DIR\n' >> .env && \
  docker compose --env-file .env config -q && \
  docker compose --env-file .env up -d --build --wait --wait-timeout 90 && \
  docker compose --env-file .env ps"

# Dọn build cũ (giữ 3 bản), xoá artifact nginx cũ sau khi bản mới đã lên.
REMOTE_PRUNE="cd $REMOTE_DIR && \
  ls -1dt build-* 2>/dev/null | tail -n +4 | while read -r d; do rm -rf -- \"\$d\"; done; \
  rm -rf dist dist.bak-* dist.new-* dist.bad-*; \
  rm -f nginx.conf Dockerfile .dockerignore; true"

PREV_BUILD="$(ssh "$SSH_TARGET" "cd $REMOTE_DIR 2>/dev/null && ls -1dt build-* 2>/dev/null | head -n 1" || true)"
if [ -n "$PREV_BUILD" ]; then
  ROLLBACK="ssh $SSH_TARGET \"cd $REMOTE_DIR && sed -i '/^VIS_BUILD_DIR=/d' .env && printf 'VIS_BUILD_DIR=%s\\n' '$PREV_BUILD' >> .env && docker compose --env-file .env up -d --build\""
else
  ROLLBACK="(chưa có build trước)"
fi

printf '+ ssh %s %q\n' "$SSH_TARGET" "$REMOTE_APPLY"
printf '+ ssh %s %q\n' "$SSH_TARGET" "$REMOTE_PRUNE"
printf '# rollback (một dòng): %s\n' "$ROLLBACK"

run_checks() {
  local fail=0 code body
  for u in / /en/ /ja/ /zh/ /ko/ /ja/guide/mini-game /login /healthz /admin /admin/portal.css; do
    printf 'check: %s ' "$u"
    if [ "$MODE" = apply ]; then
      code="$(curl -s -o /dev/null -w '%{http_code}' "https://viscript.vifast.org$u" || true)"
      echo "$code"
      case "$u" in
        /admin) [ "$code" = "200" ] || [ "$code" = "303" ] || fail=1 ;;
        *) [ "$code" = "200" ] || fail=1 ;;
      esac
    else
      echo "(dry-run)"
    fi
  done
  printf 'check: /assets/%s ' "$WASM_NAME"
  if [ "$MODE" = apply ]; then
    tmp_wasm="$(mktemp "${TMPDIR:-/tmp}/vis-wasm-check.XXXXXX")"
    code="$(curl -s -o "$tmp_wasm" -w '%{http_code}' "https://viscript.vifast.org/assets/$WASM_NAME" || true)"
    magic="$(od -An -tx1 -N4 "$tmp_wasm" 2>/dev/null | tr -d ' \n' || true)"
    rm -f "$tmp_wasm"
    echo "http=$code magic=$magic"
    [ "$code" = "200" ] && [ "$magic" = "0061736d" ] || fail=1
  else
    echo "(dry-run)"
  fi
  return "$fail"
}

if [ "$MODE" = apply ]; then
  ssh "$SSH_TARGET" "$REMOTE_APPLY"
  ssh "$SSH_TARGET" "$REMOTE_PRUNE"
  echo "# đã áp $BUILD_DIR. Rollback khi cần bằng đúng một dòng:"
  echo "# $ROLLBACK"
  # **ST-1266**: apply mode không nuốt lỗi healthcheck (fail-closed).
  run_checks
else
  run_checks || true
  echo "# dry-run: không có thay đổi nào được áp lên $SSH_TARGET. Thêm --apply để triển khai."
fi
