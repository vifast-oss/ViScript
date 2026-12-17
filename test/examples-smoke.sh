#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# examples-smoke.sh — smoke test cho các ví dụ mới (args/log, TOML+merge, TSV) trên cả hai engine.
#
#   test/examples-smoke.sh           # dùng target/debug/vis (build nếu chưa có)
#   VIS=/đường/dẫn/vis test/examples-smoke.sh
#
# Không cần mạng. Kiểm stdout/stderr + mã thoát; `main -> int` không ánh xạ exit code
# (VD-444), nên ca hợp lệ kỳ vọng `0`; ca lỗi âm dùng `expect_ma` với mã kỳ vọng (2).
set -u
cd "$(dirname "${BASH_SOURCE[0]}")/.."

VIS="${VIS:-}"
if [ -z "$VIS" ]; then
    _tgt="${CARGO_TARGET_DIR:-target}"
    if [ -x "$_tgt/debug/vis" ]; then
        VIS="$_tgt/debug/vis"
    elif command -v vis >/dev/null 2>&1; then
        VIS=vis
    else
        echo "vis chưa build — chạy: cargo build --bin vis" >&2
        cargo build --bin vis || exit 2
        VIS="$_tgt/debug/vis"
    fi
fi
echo "vis: $VIS"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

PASS=0
FAIL=0
TOTAL=0
ok_case()  { printf 'ok %s\n' "$1"; PASS=$((PASS + 1)); TOTAL=$((TOTAL + 1)); }
bad_case() { printf 'FAIL %s\n' "$1"; FAIL=$((FAIL + 1)); TOTAL=$((TOTAL + 1)); }

# chay <engine> <tệp> [args...] — ghi stdout/stderr vào $TMP
chay() {
    local engine="$1" tep="$2"; shift 2
    if [ "$engine" = interp ]; then
        "$VIS" run --interp --no-cache "$tep" -- "$@" >"$TMP/out" 2>"$TMP/err"
    else
        "$VIS" run --no-cache "$tep" -- "$@" >"$TMP/out" 2>"$TMP/err"
    fi
}

expect_grep() { # <tên> <engine> <tệp> <grep> [args...]
    local name="$1" engine="$2" tep="$3" grep1="$4"; shift 4
    local code=0
    chay "$engine" "$tep" "$@" || code=$?
    if [ "$code" -eq 0 ] && grep -qF -- "$grep1" "$TMP/out"; then
        ok_case "$name/$engine"
    else
        bad_case "$name/$engine (exit=$code, thiếu: $grep1)"
        sed -n '1,5p' "$TMP/out" >&2
        sed -n '1,5p' "$TMP/err" >&2
    fi
}

expect_stderr() { # <tên> <engine> <tệp> <grep> [args...]
    local name="$1" engine="$2" tep="$3" grep1="$4"; shift 4
    local code=0
    chay "$engine" "$tep" "$@" || code=$?
    if [ "$code" -eq 0 ] && grep -qF -- "$grep1" "$TMP/err"; then
        ok_case "$name/$engine"
    else
        bad_case "$name/$engine (exit=$code, stderr thiếu: $grep1)"
        sed -n '1,5p' "$TMP/out" >&2
        sed -n '1,5p' "$TMP/err" >&2
    fi
}

expect_ma() { # <mã> <tên> <engine> <tệp> <grep> [args...]
    local want="$1" name="$2" engine="$3" tep="$4" grep1="$5"; shift 5
    local code=0
    chay "$engine" "$tep" "$@" || code=$?
    if [ "$code" -eq "$want" ] && { grep -qF -- "$grep1" "$TMP/err" || grep -qF -- "$grep1" "$TMP/out"; }; then
        ok_case "$name/$engine"
    else
        bad_case "$name/$engine (exit=$code, cần $want + lỗi: $grep1)"
        sed -n '1,5p' "$TMP/out" >&2
        sed -n '1,5p' "$TMP/err" >&2
    fi
}

expect_fail() { # <tên> <engine> <tệp> <grep> [args...]
    local name="$1" engine="$2" tep="$3" grep1="$4"; shift 4
    local code=0
    chay "$engine" "$tep" "$@" || code=$?
    if [ "$code" -ne 0 ] && { grep -qF -- "$grep1" "$TMP/err" || grep -qF -- "$grep1" "$TMP/out"; }; then
        ok_case "$name/$engine"
    else
        bad_case "$name/$engine (exit=$code, cần lỗi: $grep1)"
        sed -n '1,5p' "$TMP/out" >&2
        sed -n '1,5p' "$TMP/err" >&2
    fi
}

# Ví dụ cần `std.fs` (ghi/đọc JSON) chạy ở chế độ không strict caps; các ví dụ khác giữ strict.
chay_nocap() {
    local engine="$1" tep="$2"; shift 2
    if [ "$engine" = interp ]; then
        "$VIS" run --interp --no-cache --no-strict-caps "$tep" -- "$@" >"$TMP/out" 2>"$TMP/err"
    else
        "$VIS" run --no-cache --no-strict-caps "$tep" -- "$@" >"$TMP/out" 2>"$TMP/err"
    fi
}

expect_grep_nocap() { # <tên> <engine> <tệp> <grep> [args...]
    local name="$1" engine="$2" tep="$3" grep1="$4"; shift 4
    local code=0
    chay_nocap "$engine" "$tep" "$@" || code=$?
    if [ "$code" -eq 0 ] && grep -qF -- "$grep1" "$TMP/out"; then
        ok_case "$name/$engine"
    else
        bad_case "$name/$engine (exit=$code, thiếu: $grep1)"
        sed -n '1,5p' "$TMP/out" >&2
        sed -n '1,5p' "$TMP/err" >&2
    fi
}

for engine in interp vm; do
    expect_grep args-log "$engine" web/server/static/content/examples/args-log.vis "mode=fast" --mode fast --port 9090 input.txt
    expect_grep args-log-help "$engine" web/server/static/content/examples/args-log.vis "--port <số nguyên>" --help
    expect_ma 2 args-log-loi "$engine" web/server/static/content/examples/args-log.vis "[error] tham số" --khong-co
    expect_stderr args-log-log "$engine" web/server/static/content/examples/args-log.vis "[info] khởi động: mode=fast port=9090" --mode fast --port 9090
    expect_grep toml-config "$engine" web/server/static/content/examples/toml-config.vis "port=9090"
    expect_grep toml-config-tls "$engine" web/server/static/content/examples/toml-config.vis "tls=true"
    expect_grep tsv-report "$engine" web/server/static/content/examples/tsv-report.vis "Bắc	150"
    expect_grep tsv-report-nam "$engine" web/server/static/content/examples/tsv-report.vis "Nam	95"
    expect_grep etl-sqlite "$engine" web/server/static/content/examples/etl-sqlite.vis "Bắc: 150"
    expect_grep etl-sqlite-xong "$engine" web/server/static/content/examples/etl-sqlite.vis "hoàn tất"
    expect_grep log-analyzer "$engine" web/server/static/content/examples/log-analyzer.vis "lỗi=2 tổng_ms=145"
    expect_grep log-analyzer-info "$engine" web/server/static/content/examples/log-analyzer.vis "INFO=3"
    expect_grep version-gate-dat "$engine" web/server/static/content/examples/version-gate.vis "1.10.0-rc.1 đạt"
    expect_grep version-gate-sai "$engine" web/server/static/content/examples/version-gate.vis "01.0.0 không hợp lệ"
    expect_grep version-gate-build "$engine" web/server/static/content/examples/version-gate.vis "build bị bỏ qua: 0"
    expect_grep bao-cao-bac "$engine" web/server/static/content/examples/bao-cao-so.vis "Bắc: 240"
    expect_grep bao-cao-tong "$engine" web/server/static/content/examples/bao-cao-so.vis "tổng: 520"
    expect_grep bao-cao-prime "$engine" web/server/static/content/examples/bao-cao-so.vis "97 nguyên tố? true"
    expect_grep bao-cao-kep "$engine" web/server/static/content/examples/bao-cao-so.vis "kẹp 130 vào 0..120: 120 (min 95, max 120)"
    expect_grep_nocap json-cau-hinh "$engine" web/server/static/content/examples/json-cau-hinh.vis "phiên bản: 0.2.0"
    expect_grep_nocap json-cau-hinh-don "$engine" web/server/static/content/examples/json-cau-hinh.vis "đã dọn"
    # Tránh emoji trong mẫu grep: `grep -F` trên MSYS/Windows không khớp non-BMP dù stdout đúng.
    expect_grep chuoi-unicode-nguoc "$engine" web/server/static/content/examples/chuoi-unicode.vis "tpircSiV"
    expect_grep chuoi-unicode-palindrome "$engine" web/server/static/content/examples/chuoi-unicode.vis "madam palindrome=true"
    # Bỏ emoji khỏi mẫu grep (MSYS không khớp non-BMP); nhánh hậu tố vẫn kiểm emoji bị cắt.
    expect_grep chuoi-unicode-prefix "$engine" web/server/static/content/examples/chuoi-unicode.vis "bỏ tiền tố: Script đ"
    expect_grep chuoi-unicode-suffix "$engine" web/server/static/content/examples/chuoi-unicode.vis "bỏ hậu tố: ViScript đ"
    expect_grep tong-hop-tong "$engine" web/server/static/content/examples/tong-hop.vis "tổng: 305"
    expect_grep tong-hop-dao "$engine" web/server/static/content/examples/tong-hop.vis "đảo mã: {1: Bắc, 2: Nam, 3: Trung}"
    expect_grep map-duyet-gioi "$engine" web/server/static/content/examples/map-duyet.vis 'giỏi: {"An": 9, "Chi": 10}'
    expect_grep map-duyet-khoa "$engine" web/server/static/content/examples/map-duyet.vis "khoá: [An, Bình, Chi]"
    # Sóng 175 — phủ 8 ví dụ chưa smoke + lỗi âm cli-chao/csv-join.
    expect_grep bao-cao-lop-an "$engine" web/server/static/content/examples/bao-cao-lop.vis "An: 9 điểm (giỏi)"
    expect_grep bao-cao-lop-em "$engine" web/server/static/content/examples/bao-cao-lop.vis "Em: 8 điểm (khá)"
    expect_grep danh-sach-chan "$engine" web/server/static/content/examples/danh-sach.vis "[2, 4, 6, 8]"
    expect_grep danh-sach-tong "$engine" web/server/static/content/examples/danh-sach.vis "10"
    expect_grep don-vi-size "$engine" web/server/static/content/examples/don-vi.vis "2.02kb"
    expect_grep don-web/server/static/content/examplesration "$engine" web/server/static/content/examples/don-vi.vis "2h30m"
    expect_grep ham-chao "$engine" web/server/static/content/examples/ham.vis "Chào Minh, hẹn gặp lại!"
    expect_grep ham-binh-phuong "$engine" web/server/static/content/examples/ham.vis "49"
    expect_grep xin-chao "$engine" web/server/static/content/examples/xin-chao.vis "Xin chào, ViScript!"
    expect_grep var-tong "$engine" web/server/static/content/examples/var-vong-lap.vis "tổng 0..4: 6"
    expect_grep var-phi "$engine" web/server/static/content/examples/var-vong-lap.vis "phí trái: 30000"
    expect_grep cli-chao-ten "$engine" web/server/static/content/examples/cli-chao.vis "Xin chào Minh!" --ten Minh --so-lan 1
    expect_grep cli-chao-nga "$engine" web/server/static/content/examples/cli-chao.vis "XIN CHÀO MINH!" --ten Minh --nga
    expect_grep cli-chao-giup "$engine" web/server/static/content/examples/cli-chao.vis "--ten TEN" --giup
    expect_fail cli-chao-thieu "$engine" web/server/static/content/examples/cli-chao.vis "thiếu tham số bắt buộc --ten"
    expect_fail cli-chao-la "$engine" web/server/static/content/examples/cli-chao.vis "tham số lạ: '--khong-co'" --khong-co
    expect_ma 2 csv-join-giup "$engine" web/server/static/content/examples/csv-join.vis "cần đúng 3 tham số"
    # Sóng ví dụ nâng cao web (VD-593) — type/with, Result, enum, closure, async, trait.
    expect_grep ten-tieng-viet "$engine" web/server/static/content/examples/ten-tieng-viet.vis "Thành tiền: 255"
    expect_grep nhap-ban-phim "$engine" web/server/static/content/examples/nhap-ban-phim.vis "Xin chào, bạn!"
    expect_grep ban-ghi-with "$engine" web/server/static/content/examples/ban-ghi-with.vis "bản gốc còn 3 chiếc"
    expect_grep ket-qua-result-loi "$engine" web/server/static/content/examples/ket-qua-result.vis "trung bình 9/0: Err"
    expect_grep enum-match-guard "$engine" web/server/static/content/examples/enum-match.vis "tròn lớn (r=20)"
    expect_grep closure-tan-suat "$engine" web/server/static/content/examples/closure-ham-bac-cao.vis "tần suất An=3, Bình=2, Chi=1"
    expect_grep async-tong "$engine" web/server/static/content/examples/bat-dong-bo-async.vis "tổng = 30"
    expect_grep trait-impl "$engine" web/server/static/content/examples/trait-impl.vis "Học sinh: An được 9 điểm"
    expect_grep dyn-trait "$engine" web/server/static/content/examples/dyn-trait.vis "Giới thiệu: Lan dạy môn Toán"
    expect_grep dyn-trait-nhom "$engine" web/server/static/content/examples/dyn-trait.vis "sĩ số nhóm: 2"
    expect_grep kenh-chan-nhan "$engine" web/server/static/content/examples/kenh-chan.vis "nhận 10"
    expect_grep kenh-chan-tong "$engine" web/server/static/content/examples/kenh-chan.vis "đã nhận 3 giá trị, tổng = 60"
    # Sóng ST-518b (VD-611) — 8 ví dụ thư viện thực dụng, không host/mạng.
    expect_grep duong-dan-ghep "$engine" web/server/static/content/examples/duong-dan.vis "ghép: du-an"
    expect_grep duong-dan-chuan "$engine" web/server/static/content/examples/duong-dan.vis "chuẩn hoá: a/b/d"
    expect_grep chuoi-bao-cao-tong "$engine" web/server/static/content/examples/chuoi-bao-cao.vis "tổng    28"
    expect_grep chuoi-bao-cao-thay "$engine" web/server/static/content/examples/chuoi-bao-cao.vis "ViScript, ngôn ngữ Việt Nam"
    expect_grep json-sua-cong "$engine" web/server/static/content/examples/json-sua.vis "cổng mới: 9090"
    expect_grep json-sua-bat "$engine" web/server/static/content/examples/json-sua.vis "bật: true"
    # ST-600: ví dụ dùng set_path/remove_path (JSON sửa theo đường dẫn), csv.column, fs.copy_all.
    expect_grep json-sua-set-path "$engine" web/server/static/content/examples/json-sua.vis "\"port\": 9091"
    expect_grep json-duong-dan-port "$engine" web/server/static/content/examples/json-duong-dan.vis "port: 8080"
    expect_grep json-duong-dan-ptr "$engine" web/server/static/content/examples/json-duong-dan.vis "{\"server\":{\"port\":9090},\"a.b\":7}"
    expect_grep csv-cot-ten "$engine" web/server/static/content/examples/csv-cot.vis "[ten, An, Binh]"
    expect_grep csv-ban-ghi-ten "$engine" web/server/static/content/examples/csv-ban-ghi.vis "Binh"
    expect_grep csv-ban-ghi-cot "$engine" web/server/static/content/examples/csv-ban-ghi.vis "9,Binh"
    expect_grep_nocap fs-copy-all-b "$engine" web/server/static/content/examples/fs-copy-all.vis "b=B"
    expect_grep_nocap fs-copy-all-chan "$engine" web/server/static/content/examples/fs-copy-all.vis "ghi đè bị chặn"
    expect_grep csv-tong-hop-tong "$engine" web/server/static/content/examples/csv-tong-hop.vis "tổng: 28"
    expect_grep csv-tong-hop-ngoac "$engine" web/server/static/content/examples/csv-tong-hop.vis "Nam | Hồ Chí Minh, trung tâm | 7"
    expect_grep url-truy-van-ghep "$engine" web/server/static/content/examples/url-truy-van.vis "ghép: https://viscript.vifast.org/docs/SPEC.html"
    expect_grep url-truy-van-query "$engine" web/server/static/content/examples/url-truy-van.vis "query mới: lang=ja"
    expect_grep thoi-gian-utc "$engine" web/server/static/content/examples/thoi-gian.vis "UTC: 2026-12-12T09:30:00.000Z"
    expect_grep thoi-gian-khoang "$engine" web/server/static/content/examples/thoi-gian.vis "khoảng: 1h1m1s1ms"
    expect_grep thoi-gian-tuy-bien "$engine" web/server/static/content/examples/thoi-gian.vis "tuỳ biến: 12/12/2026 09:30:00"
    expect_grep bytes-bam-sha "$engine" web/server/static/content/examples/bytes-bam.vis "sha256: a23533c24f1d685fd5825da887fa5fcf8533de90cdf65b6399d817142e22d3ee"
    expect_grep bytes-bam-base64 "$engine" web/server/static/content/examples/bytes-bam.vis "base64: VmlTY3JpcHQg4pyT"
    expect_grep hash-crc32 "$engine" web/server/static/content/examples/hash-crc32.vis "123456789: 3421780262 (khớp zlib: true)"
    expect_grep ini-parse "$engine" web/server/static/content/examples/ini-cau-hinh.vis "server.host: 127.0.0.1"
    expect_grep ini-last-wins "$engine" web/server/static/content/examples/ini-cau-hinh.vis "last-wins: 2"
    expect_grep ini-encode "$engine" web/server/static/content/examples/ini-cau-hinh.vis "host=0.0.0.0"
    expect_grep regex-find-all "$engine" web/server/static/content/examples/regex-thuc-te.vis "find_all: [an@example.com, binh@example.org]"
    expect_grep regex-replace-all "$engine" web/server/static/content/examples/regex-thuc-te.vis "replace_all: aN bN"
    expect_grep regex-captures-all "$engine" web/server/static/content/examples/regex-thuc-te.vis "captures_all: [[Some(a:1), Some(a), Some(1)]"
    expect_grep crypto-sha256 "$engine" web/server/static/content/examples/crypto-hmac.vis "sha256 rỗng: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    expect_grep crypto-hmac "$engine" web/server/static/content/examples/crypto-hmac.vis "hmac_sha256: f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
    expect_grep crypto-ct-eq "$engine" web/server/static/content/examples/crypto-hmac.vis "ct_eq khác: false"
    expect_grep env-path "$engine" web/server/static/content/examples/env-moi-truong.vis "PATH có: true"
    expect_grep env-parse "$engine" web/server/static/content/examples/env-moi-truong.vis "APP_MUC: debug"
    expect_grep env-require "$engine" web/server/static/content/examples/env-moi-truong.vis "require thiếu:"
    expect_grep math-hypot "$engine" web/server/static/content/examples/math-bo-sung.vis "hypot(3,4): 5"
    expect_grep math-round "$engine" web/server/static/content/examples/math-bo-sung.vis "round(2.5): 3"
    expect_grep math-pi "$engine" web/server/static/content/examples/math-bo-sung.vis "pi > 3.14: true"
    expect_grep rand-int "$engine" web/server/static/content/examples/rand-mo-phong.vis "int trong 1..=6: true"
    expect_grep rand-shuffle "$engine" web/server/static/content/examples/rand-mo-phong.vis "shuffle giữ đủ: true"
    expect_grep rand-uuid "$engine" web/server/static/content/examples/rand-mo-phong.vis "uuid dài 36: true"
    expect_grep thong-ke-trung-binh "$engine" web/server/static/content/examples/thong-ke.vis "trung bình: Some(8.083333333333334)"
    expect_grep thong-ke-chan "$engine" web/server/static/content/examples/thong-ke.vis "chẵn: [2, 4, 6]"
    expect_grep thong-ke-do-lech "$engine" web/server/static/content/examples/thong-ke.vis "độ lệch: Some("
    expect_grep danh-sach-nang-cao-max "$engine" web/server/static/content/examples/danh-sach-nang-cao.vis "cao nhất: An (9)"
    expect_grep danh-sach-nang-cao-count "$engine" web/server/static/content/examples/danh-sach-nang-cao.vis "số >=8: 2"
    expect_grep danh-sach-nang-cao-drop "$engine" web/server/static/content/examples/danh-sach-nang-cao.vis "bỏ while: [5, 3]"
    expect_grep danh-sach-nang-cao-chen "$engine" web/server/static/content/examples/danh-sach-nang-cao.vis "chèn: [1, 2, 4]"
    expect_grep danh-sach-nang-cao-tong "$engine" web/server/static/content/examples/danh-sach-nang-cao.vis "tổng điểm: 24"
    # proc.run/run_with cần cap[Proc] ⇒ chạy --no-strict-caps như tài liệu.
    expect_grep_nocap proc-run "$engine" web/server/static/content/examples/proc-chay.vis "stdout=xin chào"
    expect_grep_nocap proc-run-with "$engine" web/server/static/content/examples/proc-chay.vis "stdout=42:"
    expect_grep_nocap proc-exit-7 "$engine" web/server/static/content/examples/proc-chay.vis "exit 7 -> code=7, ok=false"
    # Sóng ST-551 — ví dụ net/fs/sqlite chạy được ngay, không tiến trình nền.
    expect_grep_nocap mang-echo "$engine" web/server/static/content/examples/mang-echo.vis "client: pong"
    # Server HTTP/1.1 tối giản bằng std.net (http.serve chờ ADR-018).
    expect_grep_nocap http-server-yeu-cau "$engine" web/server/static/content/examples/http-server-thu-cong.vis "server nhận: GET /suc-khoe?x=1 HTTP/1.1"
    expect_grep_nocap http-server-dap "$engine" web/server/static/content/examples/http-server-thu-cong.vis "client nhận: HTTP/1.1 200 OK"
    expect_grep_nocap http-server-body "$engine" web/server/static/content/examples/http-server-thu-cong.vis "client body: method=GET path=/suc-khoe"
    expect_grep_nocap tep-walk "$engine" web/server/static/content/examples/tep-walk.vis "walk: [a.txt, sub/, sub/c.txt, sub/d.md]"
    expect_grep_nocap tep-walk-moc-sua "$engine" web/server/static/content/examples/tep-walk.vis "mốc sửa dương: true"
    expect_grep_nocap don-thu-muc-rong "$engine" web/server/static/content/examples/don-thu-muc.vis "remove_dir: err đúng (còn nội dung)"
    expect_grep_nocap don-thu-muc-cay "$engine" web/server/static/content/examples/don-thu-muc.vis "remove_all: ok"
    expect_grep_nocap don-thu-muc-sach "$engine" web/server/static/content/examples/don-thu-muc.vis "còn tồn tại: false"
    expect_grep sqlite-giao-dich "$engine" web/server/static/content/examples/sqlite-giao-dich.vis "-> diem NULL"
    expect_grep sqlite-metadata-tables "$engine" web/server/static/content/examples/sqlite-metadata.vis "tables: [t]"
    expect_grep sqlite-metadata-pk "$engine" web/server/static/content/examples/sqlite-metadata.vis "primary_keys: [id]"
    expect_grep sqlite-metadata-index "$engine" web/server/static/content/examples/sqlite-metadata.vis "index_columns: [diem]"
    expect_grep sqlite-metadata-explain "$engine" web/server/static/content/examples/sqlite-metadata.vis "explain rows >= 1: true"
    expect_grep sqlite-metadata-db "$engine" web/server/static/content/examples/sqlite-metadata.vis "database_list >= 1: true"
    # Mã lỗi ổn định + thông điệp đa ngữ (docs/xu-ly-loi.md §8).
    expect_grep loi-da-ngu-vi "$engine" web/server/static/content/examples/loi-da-ngu.vis "E_CFG/vi: cấu hình không hợp lệ"
    expect_grep loi-da-ngu-en "$engine" web/server/static/content/examples/loi-da-ngu.vis "E_CFG/en: invalid configuration"
    expect_grep loi-da-ngu-ja "$engine" web/server/static/content/examples/loi-da-ngu.vis "E_CFG/ja: 設定が不正です"
    expect_grep loi-da-ngu-khac "$engine" web/server/static/content/examples/loi-da-ngu.vis "E_KHAC/ja: 不明なエラー (E_KHAC)"
    expect_grep loi-da-ngu-error "$engine" web/server/static/content/examples/loi-da-ngu.vis "Error.message: invalid configuration"
    # ST-731a (VD-765) — CSPRNG + pid + thời gian dân dụng, cả hai engine.
    expect_grep crypto-ngau-nhien-bytes "$engine" web/server/static/content/examples/crypto-ngau-nhien.vis "bytes=16 hex=32"
    expect_grep crypto-ngau-nhien-uuid "$engine" web/server/static/content/examples/crypto-ngau-nhien.vis "uuid v4: 36 ký tự, v4=true"
    expect_grep crypto-ngau-nhien-weekday "$engine" web/server/static/content/examples/crypto-ngau-nhien.vis "thứ của 1970-01-01: 3"
    # http-get cần mock python riêng ở 127.0.0.1:8765 (web/server/static/content/examples/http-mock.py) — cổng cố định dễ
    # đụng khi chạy song song, script chưa có hạ tầng tiến trình nền nên CHƯA đăng ký;
    # lớp phủ http hermetic đã có ở crates/vis-cli/tests/net_pkg_it/http_v2.rs.
    # expect_grep_nocap http-get "$engine" web/server/static/content/examples/http-get.vis "get: xin chao"
done

echo "examples-smoke: $PASS/$TOTAL PASS, $FAIL FAIL"
[ "$FAIL" -eq 0 ]
