#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# vis-web-deploy.sh — BẢN NHÁP ở prototype (tương lai: bin/vis-web-deploy trong repo).
#
# Rsync web/dist từ máy ps lên jp (root@100.104.111.17 qua Tailscale) rồi
# docker compose up. MẶC ĐỊNH DRY-RUN: chỉ in mọi lệnh sẽ chạy, gồm cả rsync -n.
# Chỉ khi có --apply mới thực thi thật. Không có đường nào sửa Traefik/Coolify/acme.json.
#
# An toàn theo thiết kế:
#   - artifact chuyển vào thư mục staging dist.new-<ts> trên jp, KHÔNG ghi đè dist/ đang chạy;
#   - SHA256SUMS được kiểm trên jp (sha256sum -c) TRƯỚC khi xoay thư mục;
#   - xoay thư mục bằng mv (dist -> dist.bak-<ts>, dist.new-<ts> -> dist), giữ tối đa 3 bản bak;
#   - docker compose config -q chạy trước up -d --build để bắt lỗi cú pháp;
#   - lệnh rollback một dòng luôn được in sẵn sau mỗi lần áp thành công.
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

# Vị trí tương lai của script là bin/vis-web-deploy nên ROOT = thư mục cha của bin/.
# Override bằng VIS_WEB_ROOT khi đặt script ở chỗ khác (như bản prototype trong deploy/).
ROOT="${VIS_WEB_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
SSH_TARGET="${VIS_WEB_SSH:-root@100.104.111.17}"
REMOTE_DIR="${VIS_WEB_REMOTE_DIR:-/opt/viscript-web}"
DIST="$ROOT/web/dist"
DEPLOY_SRC="$ROOT/web/deploy"   # docker-compose.yml, Dockerfile, nginx.conf, .dockerignore
TS="$(date +%Y%m%d%H%M%S)"

run() {  # in lệnh; chỉ thực thi khi MODE=apply
  printf '+ %s\n' "$*"
  if [ "$MODE" = apply ]; then eval "$@"; fi
}

if [ "$BUILD" = 1 ]; then
  run "\"$ROOT/bin/vis-web-build\""
fi

# Tiền kiểm cục bộ (chạy thật cả ở dry-run: thiếu artifact thì không đi tiếp)
test -f "$DIST/SHA256SUMS" || { echo "thiếu $DIST/SHA256SUMS — chạy bin/vis-web-build trước" >&2; exit 3; }
for f in docker-compose.yml Dockerfile nginx.conf .dockerignore; do
  test -f "$DEPLOY_SRC/$f" || { echo "thiếu $DEPLOY_SRC/$f" >&2; exit 3; }
done

# Tên wasm đóng gói (để in lệnh kiểm chứng ở cuối; không bắt buộc ở vòng tiền kiểm)
WASM_NAME="$(basename "$(ls "$DIST"/assets/vis-wasm-run-*.wasm 2>/dev/null | head -n 1)" 2>/dev/null || true)"
[ -n "$WASM_NAME" ] || WASM_NAME="vis-wasm-run-<sha8>.wasm"

RSYNC_DRY=""; [ "$MODE" = dry-run ] && RSYNC_DRY="-n"

run "ssh $SSH_TARGET \"install -d -m 0755 $REMOTE_DIR\""
run "rsync -az $RSYNC_DRY \"$DIST/\" \"$SSH_TARGET:$REMOTE_DIR/dist.new-$TS/\""
run "rsync -az $RSYNC_DRY \"$DEPLOY_SRC/docker-compose.yml\" \"$DEPLOY_SRC/Dockerfile\" \"$DEPLOY_SRC/nginx.conf\" \"$DEPLOY_SRC/.dockerignore\" \"$SSH_TARGET:$REMOTE_DIR/\""

# Chuỗi áp trên jp: kiểm băm TRƯỚC khi xoay, xoay thư mục, kiểm cú pháp compose, rồi up.
REMOTE_APPLY="cd $REMOTE_DIR && test -f dist.new-$TS/SHA256SUMS && (cd dist.new-$TS && sha256sum -c SHA256SUMS >/dev/null) && (test -d dist && mv dist dist.bak-$TS || true) && mv dist.new-$TS dist && docker compose config -q && docker compose up -d --build && docker compose ps"

# Dọn bản bak cũ: giữ 3 bản dist.bak-* mới nhất (chỉ chạy sau khi bản mới đã up thành công).
REMOTE_PRUNE="cd $REMOTE_DIR && ls -1dt dist.bak-* 2>/dev/null | tail -n +4 | while read -r d; do rm -rf -- \"\$d\"; done; true"

ROLLBACK="ssh $SSH_TARGET \"cd $REMOTE_DIR && mv dist dist.bad-$TS && mv dist.bak-$TS dist && docker compose up -d --build\""

printf '+ ssh %s %q\n' "$SSH_TARGET" "$REMOTE_APPLY"
printf '+ ssh %s %q\n' "$SSH_TARGET" "$REMOTE_PRUNE"
printf '# rollback (một dòng): %s\n' "$ROLLBACK"

# Kiểm chứng sau deploy (chỉ đọc qua HTTPS công khai): dry-run chỉ in;
# apply chạy SAU khi compose up xong.
run_checks() {
  local fail=0
  for cmd in \
    "curl -sI http://viscript.vifast.org/" \
    "curl -sI https://viscript.vifast.org/" \
    "curl -sI -H 'Accept-Encoding: gzip' https://viscript.vifast.org/assets/$WASM_NAME" \
    "curl -s https://viscript.vifast.org/healthz"
  do
    printf 'check: %s\n' "$cmd"
    if [ "$MODE" = apply ]; then
      eval "$cmd" || { echo "# CẢNH BÁO: lệnh kiểm trên trượt — xem README-deploy.md mục 4" >&2; fail=1; }
    fi
  done
  return "$fail"
}

if [ "$MODE" = apply ]; then
  ssh "$SSH_TARGET" "$REMOTE_APPLY"
  ssh "$SSH_TARGET" "$REMOTE_PRUNE"
  echo "# đã áp bản $TS. Rollback khi cần bằng đúng một dòng:"
  echo "# $ROLLBACK"
  run_checks || true
else
  run_checks || true
  echo "# dry-run: không có thay đổi nào được áp lên $SSH_TARGET. Thêm --apply để triển khai."
fi
