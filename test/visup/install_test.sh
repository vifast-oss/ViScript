#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# test/visup/install_test.sh — kiểm thử ngoại tuyến + mock HTTP install.sh/install.ps1 (ST-405a/ST-406a).

set -u

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
INSTALL_SH="$ROOT/install.sh"
INSTALL_PS1="$ROOT/install.ps1"
TMP="$(mktemp -d)"
MOCK_PID=""
trap 'if [ -n "$MOCK_PID" ]; then kill "$MOCK_PID" >/dev/null 2>&1 || true; wait "$MOCK_PID" >/dev/null 2>&1 || true; fi; rm -rf "$TMP"' EXIT
fail=0
check() {
  if [ "$1" -eq 0 ]; then printf 'ok - %s\n' "$2"; else printf 'not ok - %s\n' "$2"; fail=$((fail + 1)); fi
}

# 1) sh -n cú pháp sạch
sh -n "$INSTALL_SH" >/dev/null 2>&1
check $? "sh -n install.sh"

# **ST-887**: --key bị từ chối sớm (bootstrap chưa xác minh chữ ký binary visup)
KEY_HOME="$TMP/key-home"
out="$(HOME="$TMP/fakehome-key" sh "$INSTALL_SH" --key "$(printf '11%.0s' $(seq 1 32))" --dist-server "http://127.0.0.1:1" --home "$KEY_HOME" --no-modify-path 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? "ST-887: --key bị từ chối trước khi tải (thật: $rc)"
printf '%s' "$out" | grep -q "từ chối"; check $? "ST-887: --key nêu rõ từ chối"
[ ! -e "$KEY_HOME/bin/visup" ]; check $? "ST-887: --key không tạo bin/visup"

# **ST-887**: --url http ngoài loopback bị từ chối ở cổng scheme
HTTP_HOME="$TMP/http-home"
out="$(HOME="$TMP/fakehome-http" sh "$INSTALL_SH" --url "http://example.com/visup" --sha256 "$(printf '11%.0s' $(seq 1 32))" --home "$HTTP_HOME" --no-modify-path 2>&1)"
rc=$?
[ "$rc" -ne 0 ]; check $? "ST-887: --url http ngoài loopback bị từ chối (thật: $rc)"
printf '%s' "$out" | grep -q "từ chối URL"; check $? "ST-887: --url nêu rõ cổng scheme"
[ ! -e "$HTTP_HOME/bin/visup" ]; check $? "ST-887: --url http không tạo bin/visup"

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
printf '%s' "$out" | grep -q "url="; check $? "dry-run in url"

# build visup
if command -v cargo >/dev/null 2>&1; then
  (cd "$ROOT" && cargo build -p vis-up --quiet) >/dev/null 2>&1
else
  printf 'not ok - cargo không có để build visup\n'; fail=$((fail+1))
fi

VISUP_BIN="$ROOT/target/debug/visup"
if [ -x "$VISUP_BIN" ] || [ -f "$VISUP_BIN" ]; then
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

  # 3) cài ngoại tuyến từ --from-dir với visup vừa build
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

  # **ST-887**: from-dir SHA256SUMS thiếu đúng basename phải lỗi (không fallback dòng đầu)
  MISS_SRC="$TMP/from-miss"
  MISS_HOME="$TMP/home-miss"
  mkdir -p "$MISS_SRC"
  cp "$VISUP_BIN" "$MISS_SRC/visup"
  chmod 755 "$MISS_SRC/visup"
  if [ -f "$SRC_DIR/SHA256SUMS" ]; then
    awk '{print $1 "  ten-khac"}' "$SRC_DIR/SHA256SUMS" > "$MISS_SRC/SHA256SUMS"
  else
    : > "$MISS_SRC/SHA256SUMS"
  fi
  out="$(HOME="$TMP/fakehome-miss" sh "$INSTALL_SH" --from-dir "$MISS_SRC" --home "$MISS_HOME" --no-modify-path 2>&1)"
  rc=$?
  [ "$rc" -ne 0 ]; check $? "ST-887: from-dir thiếu basename trong SHA256SUMS bị từ chối (thật: $rc)"
  [ ! -e "$MISS_HOME/bin/visup" ]; check $? "ST-887: from-dir thiếu basename không cài visup"

  # **ST-1266**: --from-dir ưu tiên visup đúng target, không lấy glob target khác.
  TARGET_TRIPLE="$(sh "$INSTALL_SH" --dry-run --home "$TMP/target-home" --no-modify-path 2>/dev/null | sed -n 's/^  target=//p' | head -n 1)"
  MULTI_SRC="$TMP/from-multi"
  MULTI_HOME="$TMP/home-multi"
  mkdir -p "$MULTI_SRC"
  printf '#!/bin/sh\nexit 1\n' > "$MULTI_SRC/visup-0.0-wrong-target"
  chmod 755 "$MULTI_SRC/visup-0.0-wrong-target"
  cp "$VISUP_BIN" "$MULTI_SRC/visup-1.0-$TARGET_TRIPLE"
  chmod 755 "$MULTI_SRC/visup-1.0-$TARGET_TRIPLE"
  if command -v sha256sum >/dev/null 2>&1; then
    (cd "$MULTI_SRC" && sha256sum visup-* > SHA256SUMS)
  elif command -v shasum >/dev/null 2>&1; then
    (cd "$MULTI_SRC" && shasum -a 256 visup-* > SHA256SUMS)
  fi
  out="$(HOME="$TMP/fakehome-multi" sh "$INSTALL_SH" --from-dir "$MULTI_SRC" --home "$MULTI_HOME" --no-modify-path 2>&1)"
  rc=$?
  [ "$rc" -eq 0 ]; check $? "ST-1266: from-dir nhiều target chọn đúng target exit 0 (thật: $rc; $out; target=$TARGET_TRIPLE)"
  cmp -s "$VISUP_BIN" "$MULTI_HOME/bin/visup"; check $? "ST-1266: đã cài đúng binary target $TARGET_TRIPLE, không lấy target lạ"
  WRONG_SRC="$TMP/from-wrong"
  mkdir -p "$WRONG_SRC"
  printf '#!/bin/sh\nexit 1\n' > "$WRONG_SRC/visup-0.0-wrong-target"
  chmod 755 "$WRONG_SRC/visup-0.0-wrong-target"
  out="$(HOME="$TMP/fakehome-wrong" sh "$INSTALL_SH" --from-dir "$WRONG_SRC" --home "$TMP/home-wrong" --no-modify-path 2>&1)"
  rc=$?
  [ "$rc" -ne 0 ]; check $? "ST-1266: chỉ có visup target lạ thì từ chối (thật: $rc; $out)"
  [ ! -e "$TMP/home-wrong/bin/visup" ]; check $? "ST-1266: target lạ không cài visup"

  # 5) không đụng $HOME thật (sentinel)
  [ ! -e "$HOME/.vis-installed-by-test" ]; check $? "không đụng $HOME thật (sentinel)"

  # 7) mock HTTP server cục bộ cho chế độ mạng
  MOCK_PORT_FILE="$TMP/mock.port"
  MOCK_LOG="$TMP/mock.log"
  python3 - "$VISUP_BIN" "$MOCK_PORT_FILE" >"$MOCK_LOG" 2>&1 <<'PYMOCK' &
import http.server, os, sys, hashlib, io, tarfile, json, platform
visup_bin = sys.argv[1]
port_file = sys.argv[2]
data = open(visup_bin,'rb').read()
sha = hashlib.sha256(data).hexdigest()
_sys = platform.system().lower(); _mach = platform.machine().lower()
target = {'linux': {'x86_64':'x86_64-unknown-linux-gnu','amd64':'x86_64-unknown-linux-gnu','aarch64':'aarch64-unknown-linux-gnu','arm64':'aarch64-unknown-linux-gnu'},
          'darwin': {'arm64':'aarch64-apple-darwin','x86_64':'x86_64-apple-darwin'},
          'windows': {'amd64':'x86_64-pc-windows-msvc','x86_64':'x86_64-pc-windows-msvc'}}.get(_sys, {}).get(_mach, 'x86_64-unknown-linux-gnu')
exe = '.exe' if _sys == 'windows' else ''
vis_bytes = b'#!/bin/sh\necho "vis 1.4.0"\n'
buf = io.BytesIO()
with tarfile.open(fileobj=buf, mode='w:gz') as tf:
    ti = tarfile.TarInfo('bin/vis' + exe); ti.size = len(vis_bytes); ti.mode = 0o755; ti.mtime = 0
    tf.addfile(ti, io.BytesIO(vis_bytes))
archive = buf.getvalue()
arch_sha = hashlib.sha256(archive).hexdigest()
arch_name = f'vis-1.4.0-{target}.tar.gz'
visup_name = f'visup-1.4.0-{target}{exe}'

def channel_doc(ch, host):
    base = f'http://{host}'
    return json.dumps({
        'format': 'visup-channel2', 'channel': ch, 'version': '1.4.0', 'date': '2026-12-15',
        'targets': {target: {
            'vis': {'url': f'{base}/dl/{arch_name}', 'archive': arch_name, 'sha256': arch_sha, 'size': len(archive)},
            'visup': {'url': f'{base}/v1.4.0/{visup_name}', 'file': visup_name, 'sha256': sha, 'size': len(data)},
        }},
    }).encode()

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass
    def do_GET(self):
        p = self.path
        host = self.headers.get('Host', '127.0.0.1')
        if p == '/channel-stable.json':
            body = channel_doc('stable', host)
            self.send_response(200); self.send_header('Content-Type','application/json'); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        if p == '/channel-beta.json':
            body = channel_doc('beta', host)
            self.send_response(200); self.send_header('Content-Type','application/json'); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        if p == '/v1.4.0/channel-stable.json':
            body = channel_doc('stable', host)
            self.send_response(200); self.send_header('Content-Type','application/json'); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        if p == f'/dl/{arch_name}':
            self.send_response(200); self.send_header('Content-Type','application/octet-stream'); self.send_header('Content-Length',str(len(archive))); self.end_headers(); self.wfile.write(archive); return
        if p.endswith('/SHA256SUMS'):
            # tạo SHA256SUMS bao gồm tên được yêu cầu nếu có trước đó? đơn giản: trả nhiều dòng khả dĩ
            # client sẽ tìm theo tên file trong URL tải
            # nhưng ta không biết tên; trả cho các target phổ biến
            names = [
                'visup-1.4.0-x86_64-unknown-linux-gnu',
                'visup-1.4.0-aarch64-unknown-linux-gnu',
                'visup-1.4.0-x86_64-apple-darwin',
                'visup-1.4.0-aarch64-apple-darwin',
                'visup-1.4.0-x86_64-pc-windows-msvc.exe',
                'visup-1.4.0-aarch64-pc-windows-msvc.exe',
                'visup-1.4.0-x86_64-pc-windows-msvc',
            ]
            body = ''.join(f'{sha}  {n}\n' for n in names).encode()
            self.send_response(200); self.send_header('Content-Type','text/plain'); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        if p.startswith('/v1.4.0/visup-1.4.0-'):
            self.send_response(200); self.send_header('Content-Type','application/octet-stream'); self.send_header('Content-Length',str(len(data))); self.end_headers(); self.wfile.write(data); return
        if p == '/direct/visup' or p == '/direct/visup.exe':
            self.send_response(200); self.send_header('Content-Type','application/octet-stream'); self.send_header('Content-Length',str(len(data))); self.end_headers(); self.wfile.write(data); return
        if p == '/direct/visup.sha256' or p == '/direct/visup.exe.sha256':
            body = (sha + '  visup\n').encode()
            self.send_response(200); self.send_header('Content-Type','text/plain'); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        self.send_response(404); self.end_headers()

srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), H)
with open(port_file, 'w') as f:
    f.write(str(srv.server_address[1]))
srv.serve_forever()
PYMOCK
  MOCK_PID=$!
  # đợi port
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    [ -f "$MOCK_PORT_FILE" ] && break
    sleep 0.1
  done
  MOCK_PORT="$(cat "$MOCK_PORT_FILE" 2>/dev/null || true)"
  if [ -n "$MOCK_PORT" ]; then
    # 7a) tải bản cụ thể 1.4.0 qua mock HTTP
    NET_HOME="$TMP/net-v"
    out="$(HOME="$TMP/fakehome-net1" sh "$INSTALL_SH" --version 1.4.0 --dist-server "http://127.0.0.1:$MOCK_PORT" --home "$NET_HOME" --no-modify-path 2>&1)"
    rc=$?
    [ "$rc" -eq 0 ]; check $? "mock HTTP bản cụ thể 1.4.0 exit 0 (thật: $rc; $out)"
    [ -x "$NET_HOME/bin/visup" ]; check $? "mock HTTP bản cụ thể cài <home>/bin/visup"
    [ -e "$NET_HOME/bin/vis" ]; check $? "mock HTTP bản cụ thể có shim bin/vis"
    vout="$("$NET_HOME/bin/visup" --version 2>&1)"; rc=$?
    [ "$rc" -eq 0 ]; check $? "mock HTTP bản cụ thể visup --version exit 0 (thật: $rc; $vout)"
    grep -q '1.4.0' "$NET_HOME/settings.toml" 2>/dev/null; check $? "mock HTTP bản cụ thể đặt default_toolchain 1.4.0"

    # 7b) tải theo kênh stable qua mock HTTP
    NET_HOME2="$TMP/net-ch"
    out="$(HOME="$TMP/fakehome-net2" sh "$INSTALL_SH" --version stable --dist-server "http://127.0.0.1:$MOCK_PORT" --home "$NET_HOME2" --no-modify-path 2>&1)"
    rc=$?
    [ "$rc" -eq 0 ]; check $? "mock HTTP kênh stable exit 0 (thật: $rc; $out)"
    [ -x "$NET_HOME2/bin/visup" ]; check $? "mock HTTP kênh stable cài <home>/bin/visup"
    vout="$("$NET_HOME2/bin/visup" --version 2>&1)"; rc=$?
    [ "$rc" -eq 0 ]; check $? "mock HTTP kênh stable visup --version exit 0 (thật: $rc; $vout)"
    [ -f "$NET_HOME2/channels/stable" ]; check $? "mock HTTP kênh stable ghi channels/stable"
    dout="$(VIS_HOME="$NET_HOME2" "$NET_HOME2/bin/visup" doctor 2>&1)"; rc=$?
    [ "$rc" -eq 0 ]; check $? "mock HTTP doctor exit 0 (thật: $rc)"
    printf '%s' "$dout" | grep -q "VIS_HOME=$NET_HOME2"; check $? "doctor in VIS_HOME đúng"

    # 7c) SHA256SUMS bị sửa 1 byte -> từ chối, không tạo bin/visup
    # tạo mock server riêng phục vụ SHA256SUMS sai
    BAD_PORT_FILE="$TMP/mock-bad.port"
    python3 - "$VISUP_BIN" "$BAD_PORT_FILE" >"$TMP/mock-bad.log" 2>&1 <<'PYMOCK2' &
import http.server, os, sys, hashlib
visup_bin = sys.argv[1]
port_file = sys.argv[2]
data = open(visup_bin,'rb').read()
sha = hashlib.sha256(data).hexdigest()
# flip 1 hex char
bad = list(sha)
for i,c in enumerate(bad):
    if c in '0123456789abcdef':
        bad[i] = '0' if c!='0' else '1'
        break
badsha = ''.join(bad)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass
    def do_GET(self):
        p = self.path
        if p.endswith('/SHA256SUMS'):
            names = [
                'visup-1.4.0-x86_64-unknown-linux-gnu','visup-1.4.0-aarch64-unknown-linux-gnu',
                'visup-1.4.0-x86_64-apple-darwin','visup-1.4.0-aarch64-apple-darwin',
                'visup-1.4.0-x86_64-pc-windows-msvc.exe','visup-1.4.0-aarch64-pc-windows-msvc.exe',
                'visup-1.4.0-x86_64-pc-windows-msvc',
            ]
            body = ''.join(f'{badsha}  {n}\n' for n in names).encode()
            self.send_response(200); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        if p.startswith('/v1.4.0/visup-1.4.0-'):
            self.send_response(200); self.send_header('Content-Length',str(len(data))); self.end_headers(); self.wfile.write(data); return
        self.send_response(404); self.end_headers()
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), H)
with open(port_file, 'w') as f:
    f.write(str(srv.server_address[1]))
srv.serve_forever()
PYMOCK2
    BAD_MOCK_PID=$!
    for _ in 1 2 3 4 5 6 7 8 9 10; do [ -f "$BAD_PORT_FILE" ] && break; sleep 0.1; done
    BAD_PORT="$(cat "$BAD_PORT_FILE" 2>/dev/null || true)"
    if [ -n "$BAD_PORT" ]; then
      BAD_NET_HOME="$TMP/net-bad"
      out="$(HOME="$TMP/fakehome-netbad" sh "$INSTALL_SH" --version 1.4.0 --dist-server "http://127.0.0.1:$BAD_PORT" --home "$BAD_NET_HOME" --no-modify-path 2>&1)"
      rc=$?
      [ "$rc" -ne 0 ]; check $? "mock HTTP SHA256SUMS tamper bị từ chối (thật: $rc)"
      [ ! -x "$BAD_NET_HOME/bin/visup" ]; check $? "mock HTTP tamper không tạo <home>/bin/visup"
    else
      printf 'not ok - không khởi động được mock server tamper\n'; fail=$((fail+1))
    fi
    kill "$BAD_MOCK_PID" >/dev/null 2>&1 || true; wait "$BAD_MOCK_PID" >/dev/null 2>&1 || true
  else
    printf 'not ok - không khởi động được mock HTTP server\n'; fail=$((fail+1))
  fi

    # 7d) kênh stable khi KHÔNG có channel-*.json (bố cục GitHub Releases thật):
    # phân giải qua /releases/latest/download/SHA256SUMS.
    LATEST_PORT_FILE="$TMP/mock-latest.port"
    python3 - "$VISUP_BIN" "$LATEST_PORT_FILE" >"$TMP/mock-latest.log" 2>&1 <<'PYMOCK4' &
import http.server, sys, hashlib
visup_bin = sys.argv[1]
port_file = sys.argv[2]
data = open(visup_bin,'rb').read()
sha = hashlib.sha256(data).hexdigest()
names = [
    'visup-1.4.0-x86_64-unknown-linux-gnu','visup-1.4.0-aarch64-unknown-linux-gnu',
    'visup-1.4.0-x86_64-apple-darwin','visup-1.4.0-aarch64-apple-darwin',
    'visup-1.4.0-x86_64-pc-windows-msvc.exe','visup-1.4.0-aarch64-pc-windows-msvc.exe',
    'visup-1.4.0-x86_64-pc-windows-msvc',
]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass
    def do_GET(self):
        p = self.path
        if p.endswith('/SHA256SUMS'):
            body = ''.join(f'{sha}  {n}\n' for n in names).encode()
            self.send_response(200); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        if '/v1.4.0/visup-1.4.0-' in p:
            self.send_response(200); self.send_header('Content-Length',str(len(data))); self.end_headers(); self.wfile.write(data); return
        self.send_response(404); self.end_headers()
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), H)
with open(port_file, 'w') as f:
    f.write(str(srv.server_address[1]))
srv.serve_forever()
PYMOCK4
    LATEST_PID=$!
    for _ in 1 2 3 4 5 6 7 8 9 10; do [ -f "$LATEST_PORT_FILE" ] && break; sleep 0.1; done
    LATEST_PORT="$(cat "$LATEST_PORT_FILE" 2>/dev/null || true)"
    if [ -n "$LATEST_PORT" ]; then
      NET_HOME4="$TMP/net-latest"
      out="$(HOME="$TMP/fakehome-netlatest" sh "$INSTALL_SH" --version stable --dist-server "http://127.0.0.1:$LATEST_PORT/releases/download" --home "$NET_HOME4" --no-modify-path 2>&1)"
      rc=$?
      [ "$rc" -eq 0 ]; check $? "kênh stable qua releases/latest fallback exit 0 (thật: $rc; $out)"
      [ -x "$NET_HOME4/bin/visup" ]; check $? "kênh stable qua latest cài <home>/bin/visup"
    else
      printf 'not ok - không khởi động được mock server latest\n'; fail=$((fail+1))
    fi
    kill "$LATEST_PID" >/dev/null 2>&1 || true; wait "$LATEST_PID" >/dev/null 2>&1 || true

    # 8a) D1: channel version ../../evil bị từ chối, không tạo file ngoài TMP_DL
    EVIL_PORT_FILE="$TMP/mock-evil.port"
    python3 - "$EVIL_PORT_FILE" >"$TMP/mock-evil.log" 2>&1 <<'PYMOCK3' &
import http.server, sys
port_file = sys.argv[1]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, fmt, *args):
        pass
    def do_GET(self):
        if self.path == '/channel-stable.json':
            body = b'{"version":"../../evil","channel":"stable"}'
            self.send_response(200); self.send_header('Content-Type','application/json'); self.send_header('Content-Length',str(len(body))); self.end_headers(); self.wfile.write(body); return
        self.send_response(404); self.end_headers()
srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), H)
with open(port_file, 'w') as f:
    f.write(str(srv.server_address[1]))
srv.serve_forever()
PYMOCK3
    EVIL_MOCK_PID=$!
    for _ in 1 2 3 4 5 6 7 8 9 10; do [ -f "$EVIL_PORT_FILE" ] && break; sleep 0.1; done
    EVIL_PORT="$(cat "$EVIL_PORT_FILE" 2>/dev/null || true)"
    if [ -n "$EVIL_PORT" ]; then
      EVIL_HOME="$TMP/net-evil"
      out="$(HOME="$TMP/fakehome-evil" sh "$INSTALL_SH" --version stable --dist-server "http://127.0.0.1:$EVIL_PORT" --home "$EVIL_HOME" --no-modify-path 2>&1)"
      rc=$?
      [ "$rc" -ne 0 ]; check $? "D1: channel version ../../evil bị từ chối (thật: $rc)"
      [ ! -x "$EVIL_HOME/bin/visup" ]; check $? "D1: ../../evil không tạo <home>/bin/visup"
      stray="$(find "$TMP/fakehome-evil" -type f 2>/dev/null | head -1 || true)"
      [ -z "$stray" ]; check $? "D1: ../../evil không tạo file lạ trong HOME giả"
    else
      printf 'not ok - không khởi động được mock server evil\n'; fail=$((fail+1))
    fi
    kill "$EVIL_MOCK_PID" >/dev/null 2>&1 || true; wait "$EVIL_MOCK_PID" >/dev/null 2>&1 || true

    # 8b) D1: --version "1.4.1/bad" bị từ chối
    BADVER_HOME="$TMP/net-badver"
    out="$(HOME="$TMP/fakehome-badver" sh "$INSTALL_SH" --version "1.4.1/bad" --dist-server "http://127.0.0.1:$MOCK_PORT" --home "$BADVER_HOME" --no-modify-path 2>&1)"
    rc=$?
    [ "$rc" -ne 0 ]; check $? "D1: --version 1.4.1/bad bị từ chối (thật: $rc)"
    [ ! -x "$BADVER_HOME/bin/visup" ]; check $? "D1: version bad không tạo <home>/bin/visup"

    # 8c) D1: cài đè nguyên tử khi <home>/bin/visup đã tồn tại, không để sót visup.tmp.*
    RE_HOME="$TMP/net-reinstall"
    out="$(HOME="$TMP/fakehome-re1" sh "$INSTALL_SH" --version 1.4.0 --dist-server "http://127.0.0.1:$MOCK_PORT" --home "$RE_HOME" --no-modify-path 2>&1)"
    rc=$?
    [ "$rc" -eq 0 ]; check $? "D1: cài lần 1 để chuẩn bị reinstall exit 0 (thật: $rc)"
    out2="$(HOME="$TMP/fakehome-re2" sh "$INSTALL_SH" --version 1.4.0 --dist-server "http://127.0.0.1:$MOCK_PORT" --home "$RE_HOME" --no-modify-path 2>&1)"
    rc2=$?
    [ "$rc2" -eq 0 ]; check $? "D1: cài đè lần 2 (nguyên tử) exit 0 (thật: $rc2)"
    [ -x "$RE_HOME/bin/visup" ]; check $? "D1: sau cài đè vẫn có <home>/bin/visup"
    leftover="$(find "$RE_HOME/bin" -maxdepth 1 -name 'visup.tmp.*' 2>/dev/null | head -1 || true)"
    [ -z "$leftover" ]; check $? "D1: không để sót visup.tmp.* sau cài đè"

  kill "$MOCK_PID" >/dev/null 2>&1 || true; wait "$MOCK_PID" >/dev/null 2>&1 || true; MOCK_PID=""
else
  printf 'not ok - không tìm thấy visup binary để test offline\n'; fail=$((fail+1))
fi

# 6) install.ps1 có đủ tham số + thuần VIS_HOME/.old
[ -f "$INSTALL_PS1" ]; check $? "install.ps1 tồn tại"
grep -q 'VIS_HOME' "$INSTALL_SH"; check $? "install.sh dùng VIS_HOME"
grep -q '\.old' "$INSTALL_PS1"; check $? "install.ps1 thay visup.exe qua .old"
! grep -q 'VISUP_HOME\|\.visup' "$INSTALL_SH" "$INSTALL_PS1"; check $? "installer không còn VISUP_HOME/.visup"
grep -q 'DryRun' "$INSTALL_PS1"; check $? "install.ps1 có tham số DryRun"
grep -q 'NoModifyPath' "$INSTALL_PS1"; check $? "install.ps1 có tham số NoModifyPath"
grep -q 'FromDir' "$INSTALL_PS1"; check $? "install.ps1 có tham số FromDir"
grep -q 'visup-\*-\$target' "$INSTALL_PS1"; check $? "ST-1266: install.ps1 chọn visup đúng target"
grep -q 'Get-FileHash' "$INSTALL_PS1"; check $? "install.ps1 dùng Get-FileHash"
grep -q 'Invoke-WebRequest' "$INSTALL_PS1"; check $? "install.ps1 dùng Invoke-WebRequest"
grep -q 'Tls12' "$INSTALL_PS1"; check $? "install.ps1 bật Tls12"
grep -q '\-Url' "$INSTALL_PS1" || grep -q '\[string\]\$Url' "$INSTALL_PS1"; check $? "install.ps1 có tham số Url"
grep -q '\-Sha256' "$INSTALL_PS1" || grep -q '\[string\]\$Sha256' "$INSTALL_PS1"; check $? "install.ps1 có tham số Sha256"

# 8d) D1 (ST-407b/VD-472): kiểm tĩnh install.ps1 có phòng thủ VER và tên tạm cố định
grep -q 'Assert-SafeVersion' "$INSTALL_PS1"; check $? "install.ps1 có hàm Assert-SafeVersion"
grep -q 'visup.dl.exe' "$INSTALL_PS1"; check $? "install.ps1 tải về tên tạm cố định visup.dl.exe"


grep -q 'Assert-HttpsUrl' "$INSTALL_PS1"; check $? "ST-887: install.ps1 có Assert-HttpsUrl"
grep -q 'từ chối -Key' "$INSTALL_PS1"; check $? "ST-887: install.ps1 từ chối -Key"
grep -q 'Invoke-SafeWebRequest' "$INSTALL_PS1"; check $? "ST-887: install.ps1 dùng Invoke-SafeWebRequest"

if [ "$fail" -ne 0 ]; then
  printf '# %s mục sai\n' "$fail" >&2
  exit 1
fi
printf '# install: PASS\n'
