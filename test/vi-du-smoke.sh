#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# vi-du-smoke.sh — smoke test cho các ví dụ mới (args/log, TOML+merge, TSV) trên cả hai engine.
#
#   test/vi-du-smoke.sh           # dùng target/debug/vis (build nếu chưa có)
#   VIS=/đường/dẫn/vis test/vi-du-smoke.sh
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
    if [ "$engine" = vm ]; then
        "$VIS" run --vm --no-cache "$tep" -- "$@" >"$TMP/out" 2>"$TMP/err"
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
    if [ "$engine" = vm ]; then
        "$VIS" run --vm --no-cache --no-strict-caps "$tep" -- "$@" >"$TMP/out" 2>"$TMP/err"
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
    expect_grep args-log "$engine" vi-du/args-log.vis "mode=fast" --mode fast --port 9090 input.txt
    expect_grep args-log-help "$engine" vi-du/args-log.vis "--port <số nguyên>" --help
    expect_ma 2 args-log-loi "$engine" vi-du/args-log.vis "[error] tham số" --khong-co
    expect_stderr args-log-log "$engine" vi-du/args-log.vis "[info] khởi động: mode=fast port=9090" --mode fast --port 9090
    expect_grep toml-config "$engine" vi-du/toml-config.vis "port=9090"
    expect_grep toml-config-tls "$engine" vi-du/toml-config.vis "tls=true"
    expect_grep tsv-report "$engine" vi-du/tsv-report.vis "Bắc	150"
    expect_grep tsv-report-nam "$engine" vi-du/tsv-report.vis "Nam	95"
    expect_grep etl-sqlite "$engine" vi-du/etl-sqlite.vis "Bắc: 150"
    expect_grep etl-sqlite-xong "$engine" vi-du/etl-sqlite.vis "hoàn tất"
    expect_grep log-analyzer "$engine" vi-du/log-analyzer.vis "lỗi=2 tổng_ms=145"
    expect_grep log-analyzer-info "$engine" vi-du/log-analyzer.vis "INFO=3"
    expect_grep version-gate-dat "$engine" vi-du/version-gate.vis "1.10.0-rc.1 đạt"
    expect_grep version-gate-sai "$engine" vi-du/version-gate.vis "01.0.0 không hợp lệ"
    expect_grep version-gate-build "$engine" vi-du/version-gate.vis "build bị bỏ qua: 0"
    expect_grep bao-cao-bac "$engine" vi-du/bao-cao-so.vis "Bắc: 240"
    expect_grep bao-cao-tong "$engine" vi-du/bao-cao-so.vis "tổng: 520"
    expect_grep bao-cao-prime "$engine" vi-du/bao-cao-so.vis "97 nguyên tố? true"
    expect_grep bao-cao-kep "$engine" vi-du/bao-cao-so.vis "kẹp 130 vào 0..120: 120 (min 95, max 120)"
    expect_grep_nocap json-cau-hinh "$engine" vi-du/json-cau-hinh.vis "phiên bản: 0.2.0"
    expect_grep_nocap json-cau-hinh-don "$engine" vi-du/json-cau-hinh.vis "đã dọn"
    # Tránh emoji trong mẫu grep: `grep -F` trên MSYS/Windows không khớp non-BMP dù stdout đúng.
    expect_grep chuoi-unicode-nguoc "$engine" vi-du/chuoi-unicode.vis "tpircSiV"
    expect_grep chuoi-unicode-palindrome "$engine" vi-du/chuoi-unicode.vis "madam palindrome=true"
    expect_grep chuoi-unicode-prefix "$engine" vi-du/chuoi-unicode.vis "bỏ tiền tố: Script đ😀"
    expect_grep chuoi-unicode-suffix "$engine" vi-du/chuoi-unicode.vis "bỏ hậu tố: ViScript đ"
    expect_grep tong-hop-tong "$engine" vi-du/tong-hop.vis "tổng: 305"
    expect_grep tong-hop-dao "$engine" vi-du/tong-hop.vis "đảo mã: {1: Bắc, 2: Nam, 3: Trung}"
    expect_grep map-duyet-gioi "$engine" vi-du/map-duyet.vis 'giỏi: {"An": 9, "Chi": 10}'
    expect_grep map-duyet-khoa "$engine" vi-du/map-duyet.vis "khoá: [An, Bình, Chi]"
    # Sóng 175 — phủ 8 ví dụ chưa smoke + lỗi âm cli-chao/csv-join.
    expect_grep bao-cao-lop-an "$engine" vi-du/bao-cao-lop.vis "An: 9 điểm (giỏi)"
    expect_grep bao-cao-lop-em "$engine" vi-du/bao-cao-lop.vis "Em: 8 điểm (khá)"
    expect_grep danh-sach-chan "$engine" vi-du/danh-sach.vis "[2, 4, 6, 8]"
    expect_grep danh-sach-tong "$engine" vi-du/danh-sach.vis "10"
    expect_grep don-vi-size "$engine" vi-du/don-vi.vis "2.02kb"
    expect_grep don-vi-duration "$engine" vi-du/don-vi.vis "2h30m"
    expect_grep ham-chao "$engine" vi-du/ham.vis "Chào Minh, hẹn gặp lại!"
    expect_grep ham-binh-phuong "$engine" vi-du/ham.vis "49"
    expect_grep xin-chao "$engine" vi-du/xin-chao.vis "Xin chào, ViScript!"
    expect_grep cli-chao-ten "$engine" vi-du/cli-chao.vis "Xin chào Minh!" --ten Minh --so-lan 1
    expect_grep cli-chao-nga "$engine" vi-du/cli-chao.vis "XIN CHÀO MINH!" --ten Minh --nga
    expect_grep cli-chao-giup "$engine" vi-du/cli-chao.vis "--ten TEN" --giup
    expect_fail cli-chao-thieu "$engine" vi-du/cli-chao.vis "thiếu tham số bắt buộc --ten"
    expect_fail cli-chao-la "$engine" vi-du/cli-chao.vis "tham số lạ: '--khong-co'" --khong-co
    expect_ma 2 csv-join-giup "$engine" vi-du/csv-join.vis "cần đúng 3 tham số"
    # Sóng ví dụ nâng cao web (VD-593) — type/with, Result, enum, closure, async, trait.
    expect_grep ten-tieng-viet "$engine" vi-du/ten-tieng-viet.vis "Thành tiền: 255"
    expect_grep nhap-ban-phim "$engine" vi-du/nhap-ban-phim.vis "Xin chào, bạn!"
    expect_grep ban-ghi-with "$engine" vi-du/ban-ghi-with.vis "bản gốc còn 3 chiếc"
    expect_grep ket-qua-result-loi "$engine" vi-du/ket-qua-result.vis "trung bình 9/0: Err"
    expect_grep enum-match-guard "$engine" vi-du/enum-match.vis "tròn lớn (r=20)"
    expect_grep closure-tan-suat "$engine" vi-du/closure-ham-bac-cao.vis "tần suất An=3, Bình=2, Chi=1"
    expect_grep async-tong "$engine" vi-du/bat-dong-bo-async.vis "tổng = 30"
    expect_grep trait-impl "$engine" vi-du/trait-impl.vis "Học sinh: An được 9 điểm"
    # Sóng ST-518b (VD-611) — 8 ví dụ thư viện thực dụng, không host/mạng.
    expect_grep duong-dan-ghep "$engine" vi-du/duong-dan.vis "ghép: du-an"
    expect_grep duong-dan-chuan "$engine" vi-du/duong-dan.vis "chuẩn hoá: a/b/d"
    expect_grep chuoi-bao-cao-tong "$engine" vi-du/chuoi-bao-cao.vis "tổng    28"
    expect_grep chuoi-bao-cao-thay "$engine" vi-du/chuoi-bao-cao.vis "ViScript, ngôn ngữ Việt Nam"
    expect_grep json-sua-cong "$engine" vi-du/json-sua.vis "cổng mới: 9090"
    expect_grep json-sua-bat "$engine" vi-du/json-sua.vis "bật: true"
    # ST-600: ví dụ dùng set_path/remove_path (JSON sửa theo đường dẫn), csv.column, fs.copy_all.
    expect_grep json-sua-set-path "$engine" vi-du/json-sua.vis "\"port\": 9091"
    expect_grep json-duong-dan-port "$engine" vi-du/json-duong-dan.vis "port: 8080"
    expect_grep json-duong-dan-ptr "$engine" vi-du/json-duong-dan.vis "{\"server\":{\"port\":9090},\"a.b\":7}"
    expect_grep csv-cot-ten "$engine" vi-du/csv-cot.vis "[ten, An, Binh]"
    expect_grep csv-ban-ghi-ten "$engine" vi-du/csv-ban-ghi.vis "Binh"
    expect_grep csv-ban-ghi-cot "$engine" vi-du/csv-ban-ghi.vis "9,Binh"
    expect_grep_nocap fs-copy-all-b "$engine" vi-du/fs-copy-all.vis "b=B"
    expect_grep_nocap fs-copy-all-chan "$engine" vi-du/fs-copy-all.vis "ghi đè bị chặn"
    expect_grep csv-tong-hop-tong "$engine" vi-du/csv-tong-hop.vis "tổng: 28"
    expect_grep csv-tong-hop-ngoac "$engine" vi-du/csv-tong-hop.vis "Nam | Hồ Chí Minh, trung tâm | 7"
    expect_grep url-truy-van-ghep "$engine" vi-du/url-truy-van.vis "ghép: https://viscript.vifast.org/docs/SPEC.html"
    expect_grep url-truy-van-query "$engine" vi-du/url-truy-van.vis "query mới: lang=ja"
    expect_grep thoi-gian-utc "$engine" vi-du/thoi-gian.vis "UTC: 2026-12-12T09:30:00.000Z"
    expect_grep thoi-gian-khoang "$engine" vi-du/thoi-gian.vis "khoảng: 1h1m1s1ms"
    expect_grep thoi-gian-tuy-bien "$engine" vi-du/thoi-gian.vis "tuỳ biến: 12/12/2026 09:30:00"
    expect_grep bytes-bam-sha "$engine" vi-du/bytes-bam.vis "sha256: a23533c24f1d685fd5825da887fa5fcf8533de90cdf65b6399d817142e22d3ee"
    expect_grep bytes-bam-base64 "$engine" vi-du/bytes-bam.vis "base64: VmlTY3JpcHQg4pyT"
    expect_grep hash-crc32 "$engine" vi-du/hash-crc32.vis "123456789: 3421780262 (khớp zlib: true)"
    expect_grep ini-parse "$engine" vi-du/ini-cau-hinh.vis "server.host: 127.0.0.1"
    expect_grep ini-last-wins "$engine" vi-du/ini-cau-hinh.vis "last-wins: 2"
    expect_grep ini-encode "$engine" vi-du/ini-cau-hinh.vis "host=0.0.0.0"
    expect_grep regex-find-all "$engine" vi-du/regex-thuc-te.vis "find_all: [an@example.com, binh@example.org]"
    expect_grep regex-replace-all "$engine" vi-du/regex-thuc-te.vis "replace_all: aN bN"
    expect_grep regex-captures-all "$engine" vi-du/regex-thuc-te.vis "captures_all: [[Some(a:1), Some(a), Some(1)]"
    expect_grep crypto-sha256 "$engine" vi-du/crypto-hmac.vis "sha256 rỗng: e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    expect_grep crypto-hmac "$engine" vi-du/crypto-hmac.vis "hmac_sha256: f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
    expect_grep crypto-ct-eq "$engine" vi-du/crypto-hmac.vis "ct_eq khác: false"
    expect_grep env-path "$engine" vi-du/env-moi-truong.vis "PATH có: true"
    expect_grep env-parse "$engine" vi-du/env-moi-truong.vis "APP_MUC: debug"
    expect_grep env-require "$engine" vi-du/env-moi-truong.vis "require thiếu:"
    expect_grep math-hypot "$engine" vi-du/math-bo-sung.vis "hypot(3,4): 5"
    expect_grep math-round "$engine" vi-du/math-bo-sung.vis "round(2.5): 3"
    expect_grep math-pi "$engine" vi-du/math-bo-sung.vis "pi > 3.14: true"
    expect_grep rand-int "$engine" vi-du/rand-mo-phong.vis "int trong 1..=6: true"
    expect_grep rand-shuffle "$engine" vi-du/rand-mo-phong.vis "shuffle giữ đủ: true"
    expect_grep rand-uuid "$engine" vi-du/rand-mo-phong.vis "uuid dài 36: true"
    expect_grep thong-ke-trung-binh "$engine" vi-du/thong-ke.vis "trung bình: Some(8.083333333333334)"
    expect_grep thong-ke-chan "$engine" vi-du/thong-ke.vis "chẵn: [2, 4, 6]"
    expect_grep thong-ke-do-lech "$engine" vi-du/thong-ke.vis "độ lệch: Some("
    expect_grep danh-sach-nang-cao-max "$engine" vi-du/danh-sach-nang-cao.vis "cao nhất: An (9)"
    expect_grep danh-sach-nang-cao-count "$engine" vi-du/danh-sach-nang-cao.vis "số >=8: 2"
    expect_grep danh-sach-nang-cao-drop "$engine" vi-du/danh-sach-nang-cao.vis "bỏ while: [5, 3]"
    expect_grep danh-sach-nang-cao-chen "$engine" vi-du/danh-sach-nang-cao.vis "chèn: [1, 2, 4]"
    expect_grep danh-sach-nang-cao-tong "$engine" vi-du/danh-sach-nang-cao.vis "tổng điểm: 24"
    # proc.run/run_with cần cap[Proc] ⇒ chạy --no-strict-caps như tài liệu.
    expect_grep_nocap proc-run "$engine" vi-du/proc-chay.vis "stdout=xin chào"
    expect_grep_nocap proc-run-with "$engine" vi-du/proc-chay.vis "stdout=42:"
    expect_grep_nocap proc-exit-7 "$engine" vi-du/proc-chay.vis "exit 7 -> code=7, ok=false"
    # Sóng ST-551 — ví dụ net/fs/sqlite chạy được ngay, không tiến trình nền.
    expect_grep_nocap mang-echo "$engine" vi-du/mang-echo.vis "client: pong"
    # Server HTTP/1.1 tối giản bằng std.net (http.serve chờ ADR-018).
    expect_grep_nocap http-server-yeu-cau "$engine" vi-du/http-server-thu-cong.vis "server nhận: GET /suc-khoe?x=1 HTTP/1.1"
    expect_grep_nocap http-server-dap "$engine" vi-du/http-server-thu-cong.vis "client nhận: HTTP/1.1 200 OK"
    expect_grep_nocap http-server-body "$engine" vi-du/http-server-thu-cong.vis "client body: method=GET path=/suc-khoe"
    expect_grep_nocap tep-walk "$engine" vi-du/tep-walk.vis "walk: [a.txt, sub/, sub/c.txt, sub/d.md]"
    expect_grep_nocap tep-walk-moc-sua "$engine" vi-du/tep-walk.vis "mốc sửa dương: true"
    expect_grep_nocap don-thu-muc-rong "$engine" vi-du/don-thu-muc.vis "remove_dir: err đúng (còn nội dung)"
    expect_grep_nocap don-thu-muc-cay "$engine" vi-du/don-thu-muc.vis "remove_all: ok"
    expect_grep_nocap don-thu-muc-sach "$engine" vi-du/don-thu-muc.vis "còn tồn tại: false"
    expect_grep sqlite-giao-dich "$engine" vi-du/sqlite-giao-dich.vis "-> diem NULL"
    expect_grep sqlite-metadata-tables "$engine" vi-du/sqlite-metadata.vis "tables: [t]"
    expect_grep sqlite-metadata-pk "$engine" vi-du/sqlite-metadata.vis "primary_keys: [id]"
    expect_grep sqlite-metadata-index "$engine" vi-du/sqlite-metadata.vis "index_columns: [diem]"
    expect_grep sqlite-metadata-explain "$engine" vi-du/sqlite-metadata.vis "explain rows >= 1: true"
    expect_grep sqlite-metadata-db "$engine" vi-du/sqlite-metadata.vis "database_list >= 1: true"
    # Mã lỗi ổn định + thông điệp đa ngữ (docs/xu-ly-loi.md §8).
    expect_grep loi-da-ngu-vi "$engine" vi-du/loi-da-ngu.vis "E_CFG/vi: cấu hình không hợp lệ"
    expect_grep loi-da-ngu-en "$engine" vi-du/loi-da-ngu.vis "E_CFG/en: invalid configuration"
    expect_grep loi-da-ngu-ja "$engine" vi-du/loi-da-ngu.vis "E_CFG/ja: 設定が不正です"
    expect_grep loi-da-ngu-khac "$engine" vi-du/loi-da-ngu.vis "E_KHAC/ja: 不明なエラー (E_KHAC)"
    expect_grep loi-da-ngu-error "$engine" vi-du/loi-da-ngu.vis "Error.message: invalid configuration"
    # ST-731a (VD-765) — CSPRNG + pid + thời gian dân dụng, cả hai engine.
    expect_grep crypto-ngau-nhien-bytes "$engine" vi-du/crypto-ngau-nhien.vis "bytes=16 hex=32"
    expect_grep crypto-ngau-nhien-uuid "$engine" vi-du/crypto-ngau-nhien.vis "uuid v4: 36 ký tự, v4=true"
    expect_grep crypto-ngau-nhien-weekday "$engine" vi-du/crypto-ngau-nhien.vis "thứ của 1970-01-01: 3"
    # http-get cần mock python riêng ở 127.0.0.1:8765 (vi-du/http-mock.py) — cổng cố định dễ
    # đụng khi chạy song song, script chưa có hạ tầng tiến trình nền nên CHƯA đăng ký;
    # lớp phủ http hermetic đã có ở crates/vis-cli/tests/net_pkg_it/http_v2.rs.
    # expect_grep_nocap http-get "$engine" vi-du/http-get.vis "get: xin chao"
done

echo "vi-du-smoke: $PASS/$TOTAL PASS, $FAIL FAIL"
[ "$FAIL" -eq 0 ]
