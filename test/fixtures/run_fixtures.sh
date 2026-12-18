#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Case âm bắt buộc của ST-01: mỗi luật của `vis-dev` phải CHỨNG MINH nó bắt được vi phạm.
set -u
# **SỬA KÈM LÝ DO (ST-147, VD-150)**: cùng lý do với bin/vis-dev — trên Windows (psvn) python3 mặc
# định ghi stdout/stderr bằng cp1252 + backslashreplace nên các câu kỳ vọng UTF-8 grep bên dưới
# (`phải đúng 6 mục`, `khối đỏ không khai báo`, `cũ hơn mã nguồn`, …) trượt. Chạy độc lập
# (`bash test/fixtures/run_fixtures.sh`, không qua vis-dev) vẫn phải UTF-8, nên đặt ngay ở đây.
# Kỳ vọng/ca/ngưỡng giữ nguyên; macOS/Linux vốn đã UTF-8 nên không đổi hành vi.
export PYTHONIOENCODING=utf-8
export PYTHONUTF8=1
VIS_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
REAL_AWK="$(command -v awk)"
REAL_WC="$(command -v wc)"
REAL_SED="$(command -v sed)"
REAL_GREP="$(command -v grep)"
DEV="$VIS_ROOT/bin/vis-dev"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
echo "1..69"
n=0; bad=0
expect_fail() {
    n=$((n + 1))
    local name="$1" want="$2" dir="$3"
    if bash "$DEV" rules --root "$dir" >"$tmp/out" 2>&1; then
        echo "not ok $n - $name KHÔNG bị bắt"; bad=$((bad + 1))
    elif grep -q "$want" "$tmp/out"; then
        echo "ok $n - $name bị bắt ($want)"
    else
        echo "not ok $n - $name bị bắt nhưng sai lý do"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    fi
}
expect_fail_dev() {
    n=$((n + 1))
    local name="$1" want="$2"
    shift 2
    if "$@" >"$tmp/out" 2>&1; then
        echo "not ok $n - $name KHÔNG bị bắt"; bad=$((bad + 1))
    elif grep -q "$want" "$tmp/out"; then
        echo "ok $n - $name bị bắt ($want)"
    else
        echo "not ok $n - $name bị bắt nhưng sai lý do"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    fi
}

# **ST-839 (`VD-860`)** — BLOCKED-ENV phải đúng **exit 3** (không phải FAIL 1 hay usage 2).
expect_exit3() {
    n=$((n + 1))
    local name="$1" want="$2"
    shift 2
    local code=0
    "$@" >"$tmp/out" 2>&1 || code=$?
    if [ "$code" -ne 3 ]; then
        echo "not ok $n - $name exit=$code (chờ 3)"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    elif grep -q "$want" "$tmp/out"; then
        echo "ok $n - $name BLOCKED-ENV exit 3 ($want)"
    else
        echo "not ok $n - $name exit 3 nhưng sai lý do"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    fi
}
# **ST-879 (bin-hardening đợt 3 B)**: fail-injection cho script bật `set -e` —
# chờ lệnh đỏ (rc ≠ 0) và, nếu có, thông điệp chẩn đoán khớp (want rỗng = chỉ cần đỏ).
expect_fail_b() {
    n=$((n + 1))
    local name="$1" want="$2"
    shift 2
    if "$@" >"$tmp/out" 2>&1; then
        echo "not ok $n - $name KHÔNG bị bắt"; bad=$((bad + 1))
    elif [ -z "$want" ] || grep -q "$want" "$tmp/out"; then
        echo "ok $n - $name (${want:-đỏ đúng})"
    else
        echo "not ok $n - $name bị bắt nhưng sai lý do"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    fi
}
expect_ok_dev() {
    n=$((n + 1))
    local name="$1" dir="$2"
    if bash "$DEV" rules --root "$dir" >"$tmp/out" 2>&1; then
        echo "ok $n - $name"
    else
        echo "not ok $n - $name (phải xanh)"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    fi
}
expect_ok_cmd() {
    n=$((n + 1))
    local name="$1"
    shift
    if "$@" >"$tmp/out" 2>&1; then
        echo "ok $n - $name"
    else
        echo "not ok $n - $name (phải xanh)"; sed 's/^/    /' "$tmp/out"; bad=$((bad + 1))
    fi
}
# qd fixtures (symlink) cho cây tạm: $1 = gốc, $2 = số lượng
mk_qd() {
    mkdir -p "$1/test/doc-examples"
    local i=0 f
    for f in "$VIS_ROOT"/test/doc-examples/qd*; do
        i=$((i + 1))
        [ "$i" -gt "$2" ] && break
        ln -sf "$f" "$1/test/doc-examples/"
    done
}
# 1) thiếu SPDX
mkdir -p "$tmp/1"; printf 'fn x() {}\n' > "$tmp/1/bad.rs"
expect_fail "thiếu SPDX" "R3" "$tmp/1"
# 2) tệp > 1.500 dòng
mkdir -p "$tmp/2"; { echo '// SPDX-License-Identifier: MIT OR Apache-2.0'; for i in $(seq 1 1501); do echo "// dòng $i"; done; } > "$tmp/2/long.rs"
expect_fail "tệp 1.501 dòng" "R1" "$tmp/2"
# 3) dùng unsafe
mkdir -p "$tmp/3"; printf '// SPDX-License-Identifier: MIT OR Apache-2.0\nunsafe fn x() {}\n' > "$tmp/3/u.rs"
expect_fail "unsafe" "R2" "$tmp/3"
# 4) vis-host-vifast nằm trong cây nguồn
mkdir -p "$tmp/4/vis-host-vifast"; printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/4/vis-host-vifast/Cargo.toml"
expect_fail "vis-host-vifast trong cây nguồn" "R4" "$tmp/4"
# 5) môi trường sạch không có cargo: phải báo "không thấy cargo", không được 127
# **SỬA KÈM LÝ DO (ST-121)**: bản cũ dùng `PATH=/usr/bin:/bin` và ngầm giả định cargo **không**
# nằm ở đó (đúng trên macOS — cargo chỉ ở ~/.cargo/bin). Trên Linux cargo của distro nằm ở
# /usr/bin/cargo, cùng chỗ với coreutils ⇒ PATH đó vẫn CÓ cargo, kịch bản "máy sạch" không dựng
# được (đo trên Ubuntu 26.04: rc=101 "failed to acquire package cache lock"). Nay dựng PATH theo
# máy: chỉ trỏ tới coreutils tối thiểu mà `bin/vis` cần (`dirname`), không bao giờ có cargo.
# Kỳ vọng của ca **không đổi**: rc ≠ 0, rc ≠ 127, thông điệp "không thấy cargo".
n=$((n + 1))
mkdir -p "$tmp/nocargo"
for t in dirname; do
    src=$(command -v "$t" 2>/dev/null) && ln -sf "$src" "$tmp/nocargo/$t"
done
out=$(env -i HOME=/nonexistent PATH="$tmp/nocargo" "$(command -v bash)" "$VIS_ROOT/bin/vis" explain VS0107 2>&1)
rc=$?
if [ "$rc" -eq 127 ]; then
    echo "not ok $n - thiếu cargo vẫn nổ 127"; bad=$((bad + 1))
elif [ "$rc" -ne 0 ] && echo "$out" | grep -q "không thấy cargo"; then
    echo "ok $n - thiếu cargo báo rõ ($rc)"
else
    echo "not ok $n - thiếu cargo xử lý sai (rc=$rc): $out"; bad=$((bad + 1))
fi
# 5b) **VD-586 (A1 Bước 10)**: shim gốc `vis` không còn phụ thuộc `dirname` ngoài —
# PATH sạch không có dirname vẫn tới được `bin/vis` (báo thiếu cargo như ca 5, không nổ 127).
# Trên Git Bash, symlink `bash` vào thư mục PATH trống không chạy được qua shebang
# `env` bản địa (symlink MSYS2 bị đọc như tệp text) ⇒ nhánh Windows kiểm tĩnh:
# shim không được chứa `dirname`, phải dùng `${0%/*}` như `bin/vis` (đã có ca 5 chạy động).
n=$((n + 1))
case "$(uname -s 2>/dev/null)" in
    MINGW* | MSYS* | CYGWIN*)
        if grep -q 'dirname' "$VIS_ROOT/vis" || ! grep -qF '${0%/*}' "$VIS_ROOT/vis"; then
            echo "not ok $n - shim gốc còn phụ thuộc dirname (kiểm tĩnh Windows)"; bad=$((bad + 1))
        else
            echo "ok $n - shim gốc không cần dirname (kiểm tĩnh Windows)"
        fi
        ;;
    *)
        mkdir -p "$tmp/nodir"
        ln -sf "$(command -v bash)" "$tmp/nodir/bash"
        out=$(env -i HOME=/nonexistent PATH="$tmp/nodir" "$tmp/nodir/bash" "$VIS_ROOT/vis" explain VS0107 2>&1)
        rc=$?
        if [ "$rc" -ne 0 ] && [ "$rc" -ne 127 ] && echo "$out" | grep -q "không thấy cargo"; then
            echo "ok $n - shim gốc không cần dirname (rc=$rc)"
        else
            echo "not ok $n - shim gốc vẫn phụ thuộc dirname ngoài (rc=$rc): $out"; bad=$((bad + 1))
        fi
        ;;
esac
# 6) doc-examples: khối ```vis chứa "..." KHÔNG khai báo allowlist ⇒ đỏ
mkdir -p "$tmp/6/docs"
printf '# tài liệu âm\n\n```vis\nfor i in 0..10: ...\n```\n' > "$tmp/6/docs/neg.md"
: > "$tmp/6/docs/doc-examples-allow.txt"
mk_qd "$tmp/6" 12
expect_fail_dev "doc-examples: khối đỏ ngoài allowlist" "khối đỏ không khai báo" \
    bash "$DEV" doc-examples --root "$tmp/6" --temp-root
# 7) allowlist cũ (khối đã xanh) ⇒ đỏ
mkdir -p "$tmp/7/docs"
printf '# tài liệu sạch\n\n```vis\nx = 1\n```\n' > "$tmp/7/docs/clean.md"
printf 'clean.md:3 lý do cũ (khối đã xanh)\n' > "$tmp/7/docs/doc-examples-allow.txt"
mk_qd "$tmp/7" 12
expect_fail_dev "doc-examples: ngoại lệ cũ đã xanh" "ngoại lệ cũ" \
    bash "$DEV" doc-examples --root "$tmp/7" --temp-root
# 8) allowlist sai số 7 (--root KHÔNG kèm --temp-root vẫn đủ luật) ⇒ đỏ
# **SỬA KÈM LÝ DO (ST-18)**: allowlist 7 → **9** mục (hai `vish-session` §9.7 dùng lệnh shell VS1),
# nên câu "sai số mục" phải khoá theo con số **hiện tại** — máy kiểm vẫn bắt đúng lỗi.
# **SỬA KÈM LÝ DO (ST-27, Agent 0 APPROVED)**: khối 662 (`extern cmd git(…, ...rest: str)`) nay
# **xanh** (variadic đã có) ⇒ allowlist còn **8** mục; câu "sai số mục" khoá theo con số hiện tại.
# **SỬA KÈM LÝ DO (ST-37, Agent 0 APPROVED `59a407c` + `260fe8a`, VD-70)**: **hai** khối `vish-session`
# §9.7 nay **xanh** — 1451 (`walk`/`where`/`sort_by`) và 672 (`ls ./photos | … | take 10`) — nhờ lệnh lạ
# = chương trình ngoài + khe ống **hợp nhất** (VD-69) ⇒ allowlist còn **6** mục; câu "sai số mục" khoá
# theo con số hiện tại (chặt hơn, không nới ngưỡng).
expect_fail_dev "doc-examples: allowlist sai số mục" "phải đúng 5 mục" \
    bash "$DEV" doc-examples --root "$tmp/7"
# 9) fixture lệch byte so với tài liệu ⇒ đỏ
# **SỬA KÈM LÝ DO (VD-241 đợt coercion Option, 2026-11-19)**: tài liệu thiết kế được cập nhật
# §4.4 (bảng giá trị `T??`) ⇒ khối `for i in 0..10: ...` dịch 318 → **325** (fixtures regen).
mkdir -p "$tmp/9/docs" "$tmp/9/test/doc-examples"
cp "$VIS_ROOT"/docs/*.md "$tmp/9/docs/"
cp "$VIS_ROOT"/docs/doc-examples-allow.txt "$tmp/9/docs/"
cp "$VIS_ROOT"/test/doc-examples/doc-* "$tmp/9/test/doc-examples/"
mk_qd "$tmp/9" 12
# **#151/ST-289**: tên fixture là slug ổn định (không còn số dòng) — chọn khối §4.1.
printf '\n# lệch byte\n' >> "$tmp/9/test/doc-examples/doc-viscript-thiet-ke-4-1-bien-va-scope-1.vis"
expect_fail_dev "doc-examples: fixture lệch byte" "KHÔNG khớp khối" \
    bash "$DEV" doc-examples --root "$tmp/9"
# 10) thiếu fixture qd (10) ⇒ đỏ (số do Agent 0 chốt: đúng 12)
mkdir -p "$tmp/10/docs"
printf '# tài liệu sạch\n\n```vis\nx = 1\n```\n' > "$tmp/10/docs/clean.md"
: > "$tmp/10/docs/doc-examples-allow.txt"
mk_qd "$tmp/10" 10
expect_fail_dev "doc-examples: qd-* = 10" "phải đúng 12 fixture qd" \
    bash "$DEV" doc-examples --root "$tmp/10" --temp-root
# 11) thừa fixture qd (13) ⇒ đỏ
mkdir -p "$tmp/11/docs"
cp "$tmp/10/docs/clean.md" "$tmp/11/docs/"
: > "$tmp/11/docs/doc-examples-allow.txt"
mk_qd "$tmp/11" 13
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n# QD 7.1: fixture thừa (case âm)\n# kỳ vọng: ok\nx = 1\n' \
    > "$tmp/11/test/doc-examples/qd-extra.vis"
expect_fail_dev "doc-examples: qd-* = 13" "phải đúng 12 fixture qd" \
    bash "$DEV" doc-examples --root "$tmp/11" --temp-root
# 12) binary `vis` cũ hơn mã nguồn ⇒ từ chối chạy (không dùng bản cũ)
mkdir -p "$tmp/12/docs"
cp "$tmp/10/docs/clean.md" "$tmp/12/docs/"
: > "$tmp/12/docs/doc-examples-allow.txt"
mk_qd "$tmp/12" 12
printf '#!/bin/sh\nexit 0\n' > "$tmp/12/fakevis"
chmod +x "$tmp/12/fakevis"
touch -t 200001010000 "$tmp/12/fakevis"
PY=$(command -v python3.12 || command -v python3.11 || command -v python3 || true)
expect_fail_dev "doc-examples: binary cũ bị từ chối" "cũ hơn mã nguồn" \
    "$PY" "$VIS_ROOT/test/doc-examples/doc_examples.py" --gate --root "$tmp/12" --temp-root --vis-bin "$tmp/12/fakevis"
# 13) R6 (VD-205): tài liệu chứa từ khoá bị bỏ ở pha 1 ⇒ đỏ
mkdir -p "$tmp/13/docs" "$tmp/13/test/gate"
printf '# tài liệu sạch\n\n```vis\nlet x: int? = none\n```\n' > "$tmp/13/docs/bad.md"
cp "$VIS_ROOT/test/gate/cu-cam.txt" "$tmp/13/test/gate/cu-cam.txt"
expect_fail_dev "danh sách cấm (R6): từ khoá cũ bị bắt" "R6" bash "$DEV" rules --root "$tmp/13"
# 14) R7 (VD-282): log > 50 KB mới trong agent/JOURNAL ⇒ đỏ
mkdir -p "$tmp/14/agent/JOURNAL" "$tmp/14/test/gate"
head -c 52000 /dev/zero | tr '\0' 'x' > "$tmp/14/agent/JOURNAL/moi.log"
: > "$tmp/14/test/gate/r7-legacy-logs.txt"
: > "$tmp/14/test/gate/r7-legacy-logs.txt.license"
expect_fail_dev "R7: log > 50 KB mới bị bắt" "R7" bash "$DEV" rules --root "$tmp/14"
# 15) R7: cùng tệp nằm trong danh sách legacy ⇒ được miễn (đóng băng lịch sử)
mkdir -p "$tmp/15/agent/JOURNAL" "$tmp/15/test/gate"
head -c 52000 /dev/zero | tr '\0' 'x' > "$tmp/15/agent/JOURNAL/legacy.log"
printf 'agent/JOURNAL/legacy.log\n' > "$tmp/15/test/gate/r7-legacy-logs.txt"
: > "$tmp/15/test/gate/r7-legacy-logs.txt.license"
expect_ok_dev "R7: legacy được miễn" "$tmp/15"
# 16) R8 (ST-310e): > 15 integration-test binary cấp 1 của vis-cli ⇒ đỏ
mkdir -p "$tmp/16/crates/vis-cli/tests"
i=0
while [ "$i" -lt 16 ]; do
    printf '// SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/16/crates/vis-cli/tests/t$i.rs"
    i=$((i + 1))
done
expect_fail "R8: > 15 test binary vis-cli bị bắt" "R8" "$tmp/16"
# 17) R9 (ST-310e): bản sao openat2 ngoài vis-host-native ⇒ đỏ
mkdir -p "$tmp/17/crates/vis-cli/src" "$tmp/17/test/gate"
printf '// SPDX-License-Identifier: MIT OR Apache-2.0\nfn mo() { let _ = openat2(); }\n' > "$tmp/17/crates/vis-cli/src/sao.rs"
: > "$tmp/17/test/gate/r9-openat2-ngoai-le.txt"
: > "$tmp/17/test/gate/r9-openat2-ngoai-le.txt.license"
expect_fail_dev "R9: openat2 ngoài vis-host-native bị bắt" "R9" bash "$DEV" rules --root "$tmp/17"
# 18) R8 (ST-314a/ST-416a): tổng > 40 binary cấp 1 trong crates/*/tests ⇒ đỏ
mkdir -p "$tmp/18/crates/a/tests" "$tmp/18/crates/b/tests" "$tmp/18/crates/vis-host-linux/tests"
i=0
while [ "$i" -lt 20 ]; do
    printf '// SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/18/crates/a/tests/t$i.rs"
    printf '// SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/18/crates/b/tests/t$i.rs"
    i=$((i + 1))
done
printf '// SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/18/crates/vis-host-linux/tests/landlock.rs"
expect_fail "R8: tổng > 40 (crates/*/tests) bị bắt" "R8" "$tmp/18"
# 19) R10 (ST-317c, #75): API-CODES.txt ↔ bảng §7.2 SPEC.md lệch mức/thiếu mã ⇒ đỏ
mkdir -p "$tmp/19/agent" "$tmp/19/docs" "$tmp/19/test/gate"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\nVS0101\terror: chuỗi chưa đóng\nVS0102\twarning: escape\n' \
    > "$tmp/19/agent/API-CODES.txt"
: > "$tmp/19/agent/API-CODES.txt.license"
: > "$tmp/19/test/gate/cu-cam.txt"
: > "$tmp/19/test/gate/cu-cam.txt.license"
printf '# spec\n\n### 7.2 Sổ mã\n\nSổ đóng băng **1 mã** đồng bộ.\n\n| Mã | Mức | Nghĩa ngắn |\n|---|---|---|\n| `VS0101` | error | chuỗi chưa đóng |\n\n### 7.3 Mã thoát\n' \
    > "$tmp/19/docs/SPEC.md"
expect_fail_dev "R10: API-CODES lệch SPEC §7.2 bị bắt" "R10" bash "$DEV" rules --root "$tmp/19"
# 20) R10: cùng một mã ở cả hai nguồn, đúng mức + đúng số khai báo ⇒ xanh
mkdir -p "$tmp/20/agent" "$tmp/20/docs" "$tmp/20/test/gate"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\nVS0101\terror: chuỗi chưa đóng\n' \
    > "$tmp/20/agent/API-CODES.txt"
: > "$tmp/20/agent/API-CODES.txt.license"
: > "$tmp/20/test/gate/cu-cam.txt"
: > "$tmp/20/test/gate/cu-cam.txt.license"
printf '# spec\n\n### 7.2 Sổ mã\n\nSổ đóng băng **1 mã** đồng bộ.\n\n| Mã | Mức | Nghĩa ngắn |\n|---|---|---|\n| `VS0101` | error | chuỗi chưa đóng |\n\n### 7.3 Mã thoát\n' \
    > "$tmp/20/docs/SPEC.md"
expect_ok_dev "R10: API-CODES khớp SPEC §7.2" "$tmp/20"
# 21) **VD-587 (A3-10)**: `find` hỏng ở khâu thu thập/quét docs ⇒ đỏ có thông điệp,
# không xanh giả toàn bộ luật (process-sub trần trước đây nuốt mã).
mkdir -p "$tmp/21/docs" "$tmp/21/test/gate" "$tmp/21/stubbin"
printf '# tài liệu\n' > "$tmp/21/docs/a.md"
: > "$tmp/21/test/gate/cu-cam.txt"; : > "$tmp/21/test/gate/cu-cam.txt.license"
printf '#!/bin/sh\nexit 1\n' > "$tmp/21/stubbin/find"; chmod +x "$tmp/21/stubbin/find"
expect_fail_dev "find hỏng bị bắt (không xanh giả)" "hỏng" env PATH="$tmp/21/stubbin:$PATH" bash "$DEV" rules --root "$tmp/21"
# 22) **VD-587 (A3-10)**: `awk` hỏng ⇒ R2/R3 báo không quét được, không xanh giả.
mkdir -p "$tmp/22/stubbin"
printf '// SPDX-License-Identifier: MIT OR Apache-2.0\nunsafe fn x() {}\n' > "$tmp/22/u.rs"
printf '#!/bin/sh\nexit 1\n' > "$tmp/22/stubbin/awk"; chmod +x "$tmp/22/stubbin/awk"
expect_fail_dev "awk hỏng bị bắt (không xanh giả R2/R3)" "awk hỏng" env PATH="$tmp/22/stubbin:$PATH" bash "$DEV" rules --root "$tmp/22"
# 23) **VD-587 (A3-9)**: `comm` hỏng ⇒ vis-targets exit 2, không in phủ-100% giả.
mkdir -p "$tmp/23/stubbin"
printf '#!/bin/sh\nexit 1\n' > "$tmp/23/stubbin/comm"; chmod +x "$tmp/23/stubbin/comm"
expect_fail_dev "comm hỏng bị bắt" "comm hỏng" env PATH="$tmp/23/stubbin:$PATH" bash "$VIS_ROOT/bin/vis-targets"
# --- R1-mềm (**VD-764** A2): allowlist đóng băng src > 1.000 dòng ---
mk_r1m() { # $1=dir $2=số dòng $3=nội dung allowlist $4=header
    local d="$1" n="$2" body="$3" hdr="$4" i=1
    mkdir -p "$d/crates/x/src" "$d/test/gate"
    { echo '// SPDX-License-Identifier: MIT OR Apache-2.0'; while [ "$i" -lt "$n" ]; do echo "// d$i"; i=$((i+1)); done; } > "$d/crates/x/src/a.rs"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; echo "# $hdr"; [ -n "$body" ] && printf '%b' "$body"; } > "$d/test/gate/r1-tran-src.txt"
    printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$d/test/gate/r1-tran-src.txt.license"
    printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$d/test/gate/r9-openat2-ngoai-le.txt"
    printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$d/test/gate/r9-openat2-ngoai-le.txt.license"
}
# 24) thiếu allowlist khi có crates/ ⇒ đỏ
mkdir -p "$tmp/24/crates/x/src"
{ echo '// SPDX-License-Identifier: MIT OR Apache-2.0'; for i in $(seq 1 1000); do echo "// d$i"; done; } > "$tmp/24/crates/x/src/a.rs"
expect_fail "R1-mềm: thiếu allowlist" "R1-mềm" "$tmp/24"
# 25) tệp 1.001 dòng ngoài allowlist ⇒ đỏ
mk_r1m "$tmp/25" 1001 "" "đóng băng 0 mục"
expect_fail "R1-mềm: ngoài allowlist" "ngoài allowlist" "$tmp/25"
# 26) tăng trần so với bản cũ ⇒ đỏ
mk_r1m "$tmp/26" 1002 'crates/x/src/a.rs\t1002\n' "đóng băng 1 mục"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n# đóng băng 1 mục\ncrates/x/src/a.rs\t1001\n' > "$tmp/26/base.txt"
expect_fail_dev "R1-mềm: tăng trần" "chỉ được giảm" env VIS_R1_BASE="$tmp/26/base.txt" bash "$DEV" rules --root "$tmp/26"
# 27) mục thừa (không còn tệp) ⇒ đỏ
mk_r1m "$tmp/27" 1001 'crates/x/src/a.rs\t1001\ncrates/x/src/khong-co.rs\t1001\n' "đóng băng 2 mục"
expect_fail "R1-mềm: mục thừa" "mục thừa" "$tmp/27"
# 28) header lệch số mục ⇒ đỏ
mk_r1m "$tmp/28" 1001 'crates/x/src/a.rs\t1001\n' "đóng băng 2 mục"
expect_fail "R1-mềm: header lệch" "header khai" "$tmp/28"
# 29) đúng trần ⇒ xanh
mk_r1m "$tmp/29" 1001 'crates/x/src/a.rs\t1001\n' "đóng băng 1 mục"
expect_ok_dev "R1-mềm: đúng trần xanh" "$tmp/29"
# --- R11 (**VD-764** A5): số liệu sống ↔ sổ điều khiển ---
SL="$VIS_ROOT/bin/vis-state-check"
mk_sl() { # $1=dir $2=api-std ghi ở tiêu đề $3=có bullet kiến trúc (1/0) $4=thêm dòng API-STD (1/0)
    local d="$1" v="$2" arch="$3" extra="$4"
    mkdir -p "$d/agent"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; printf 'f\tf()\n'; } > "$d/agent/API-STD.txt"
    [ "$extra" = 1 ] && printf 'g\tg()\n' >> "$d/agent/API-STD.txt"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; printf 'VS0001\tx\n'; } > "$d/agent/API-CODES.txt"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; echo '| ST-1 | x |'; } > "$d/agent/QUEUE.md"
    { echo "# Trạng thái hiện hành ViScript (API-STD $v/1 module · \`1\` QUEUE (cuối \`ST-1\` DONE))"
      if [ "$arch" = 1 ]; then
        echo '- **Kiến trúc & Chất lượng kho**: `API-STD = 1`, `API-CODES = 1`'
      fi
    } > "$d/agent/ACTIVE.md"
    printf 'API-STD = %s\n' "$v" > "$d/README.md"
    mkdir -p "$d/docs/vi"
    printf 'Mốc hiện tại trên `main`: **%s hàm / 1 module**\n' "$v" > "$d/docs/vi/thu-vien-chuan.md"
    printf '`main` hiện hành %s — xem ghi chú\n' "$v" > "$d/docs/COMPATIBILITY.md"
}
mk_sl_ver() { # $1=dir $2=cargo-version $3=doc-version
    local d="$1" cv="$2" dv="$3"
    mk_sl "$d" 1 1 0
    printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n[workspace.package]\nversion = "%s"\n' "$cv" > "$d/Cargo.toml"
    {
      printf '\nPhiên bản: **`%s`** (phát hành công khai hiện hành 2026-12-18)\n' "$dv"
      printf 'vis --version     # vis %s\n' "$dv"
      printf 'visup --version   # visup %s\n' "$dv"
    } >> "$d/README.md"
    printf 'Mốc hiện tại trên `main`: **1 hàm / 1 module** (`v%s`)\n' "$dv" > "$d/docs/vi/thu-vien-chuan.md"
}
# 31) sổ khớp sống ⇒ xanh
mk_sl "$tmp/31" 1 1 0
expect_ok_cmd "R11: sổ khớp sống xanh" "$SL" --root "$tmp/31"
# 32) tiêu đề ghi sai 1 số ⇒ đỏ
mk_sl "$tmp/32" 2 1 0
expect_fail_dev "R11: sổ ghi sai" "SỐ-LIỆU" "$SL" --root "$tmp/32"
# 33) thiếu dòng chuẩn (bullet kiến trúc) ⇒ đỏ fail-closed
mk_sl "$tmp/33" 1 0 0
expect_fail_dev "R11: thiếu dòng chuẩn" "thiếu dòng chuẩn" "$SL" --root "$tmp/33"
# 34) nguồn sống đổi (thêm hàm) ⇒ đỏ
mk_sl "$tmp/34" 1 1 1
expect_fail_dev "R11: nguồn sống đổi" "SỐ-LIỆU" "$SL" --root "$tmp/34"
# 39) README lệch nguồn sống ⇒ đỏ
cp -r "$tmp/31" "$tmp/39"
printf 'API-STD = 2\n' > "$tmp/39/README.md"
expect_fail_dev "R11: README lệch" "README.md" "$SL" --root "$tmp/39"
# --- A6 (**VD-764**): phát hiện công cụ hỏng thay vì xanh giả ---
# 35) R6: awk chết khi quét danh sách cấm ⇒ đỏ, không "không có vi phạm"
mkdir -p "$tmp/35/docs" "$tmp/35/test/gate" "$tmp/35/stubbin"
cp "$VIS_ROOT/test/gate/cu-cam.txt" "$tmp/35/test/gate/cu-cam.txt"
cp "$VIS_ROOT/test/gate/cu-cam.txt.license" "$tmp/35/test/gate/cu-cam.txt.license"
printf '# tài liệu\n' > "$tmp/35/docs/x.md"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in LIST=*cu-cam*) exit 1;; esac; done\nexec "%s" "$@"\n' "$REAL_AWK" > "$tmp/35/stubbin/awk"
chmod +x "$tmp/35/stubbin/awk"
expect_fail_dev "A6: R6 awk hỏng bị bắt" "R6: awk hỏng" env PATH="$tmp/35/stubbin:$PATH" bash "$DEV" rules --root "$tmp/35"
# 36) R1: wc trả rỗng (mã 0) ⇒ đỏ, không so -gt với chuỗi rỗng
mkdir -p "$tmp/36/stubbin"
{ echo '// SPDX-License-Identifier: MIT OR Apache-2.0'; echo '// a'; echo '// b'; } > "$tmp/36/a.rs"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in *.rs) exit 0;; esac; done\nif [ "$#" -eq 1 ] && [ "$1" = "-l" ]; then exit 0; fi\nexec "%s" "$@"\n' "$REAL_WC" > "$tmp/36/stubbin/wc"
chmod +x "$tmp/36/stubbin/wc"
expect_fail_dev "A6: R1 wc rỗng bị bắt" "không đếm được" env PATH="$tmp/36/stubbin:$PATH" bash "$DEV" rules --root "$tmp/36"
# 37) R9: sed hỏng khi đọc tệp ⇒ đỏ, không coi là "không khớp openat2"
mkdir -p "$tmp/37/crates/x/src" "$tmp/37/test/gate" "$tmp/37/stubbin"
{ echo '// SPDX-License-Identifier: MIT OR Apache-2.0'; echo '// a'; echo '// b'; } > "$tmp/37/crates/x/src/sao.rs"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n# đóng băng 1 mục\ncrates/x/src/sao.rs\t3\n' > "$tmp/37/test/gate/r1-tran-src.txt"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/37/test/gate/r1-tran-src.txt.license"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/37/test/gate/r9-openat2-ngoai-le.txt"
printf '# SPDX-License-Identifier: MIT OR Apache-2.0\n' > "$tmp/37/test/gate/r9-openat2-ngoai-le.txt.license"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in *sao.rs) exit 2;; esac; done\nexec "%s" "$@"\n' "$REAL_SED" > "$tmp/37/stubbin/sed"
chmod +x "$tmp/37/stubbin/sed"
expect_fail_dev "A6: R9 sed hỏng bị bắt" "sed lỗi" env PATH="$tmp/37/stubbin:$PATH" bash "$DEV" rules --root "$tmp/37"
# 38) vis-host-suite: grep đếm ca xanh hỏng ⇒ đỏ, không rơi xuống nhánh POSIX xanh
mkdir -p "$tmp/38/stubbin"
printf '#!/bin/sh\necho "1..1"\necho "ok 1 - ca gia"\n' > "$tmp/38/stubbin/cargo"
chmod +x "$tmp/38/stubbin/cargo"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in "^ok [0-9]+ - "*) exit 2;; esac; done\nexec "%s" "$@"\n' "$REAL_GREP" > "$tmp/38/stubbin/grep"
chmod +x "$tmp/38/stubbin/grep"
expect_fail_dev "A6: host-suite grep hỏng bị bắt" "không đếm được số ca xanh" env PATH="$tmp/38/stubbin:$PATH" CARGO="$tmp/38/stubbin/cargo" bash "$VIS_ROOT/bin/vis-host-suite"
# 39) vis-gate-windows: không đọc được HEAD cục bộ ⇒ BLOCKED-ENV exit 3
mkdir -p "$tmp/39/bin" "$tmp/39/stubbin"
cp "$VIS_ROOT/bin/vis-gate-windows" "$tmp/39/bin/vis-gate-windows"
printf '#!/bin/sh\necho "head_full: abc"
' > "$tmp/39/bin/vis-remote"
chmod +x "$tmp/39/bin/vis-remote"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in rev-parse) exit 128;; esac; done\nexec "%s" "$@"\n' "$(command -v git)" > "$tmp/39/stubbin/git"
chmod +x "$tmp/39/stubbin/git"
expect_fail_dev "A6: gate-windows HEAD cục bộ hỏng" "không đọc được HEAD cục bộ" env PATH="$tmp/39/stubbin:$PATH" VIS_GATE_WINDOWS_REMOTE=fake bash "$tmp/39/bin/vis-gate-windows" --quick
# 40) vis-jobs: grep đếm job hỏng ⇒ BLOCKED-ENV, không in bảng rỗng exit 0
mkdir -p "$tmp/40/stubbin"
# Stub `ps` để ca này độc lập nền: MSYS `ps` không nhận `-eo`, nếu không stub sẽ dừng ở nhánh ps lỗi.
printf '#!/bin/sh\necho "1 0 00:01 S cargo build"\n' > "$tmp/40/stubbin/ps"
chmod +x "$tmp/40/stubbin/ps"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in ".") exit 2;; esac; done\nexec "%s" "$@"\n' "$REAL_GREP" > "$tmp/40/stubbin/grep"
chmod +x "$tmp/40/stubbin/grep"
expect_fail_dev "A6: vis-jobs grep hỏng bị bắt" "không đếm được job nền" env PATH="$tmp/40/stubbin:$PATH" bash "$VIS_ROOT/bin/vis-jobs"
# 41) vis-targets: sort hỏng ⇒ đỏ rõ lý do, không "thiếu crate" oan
mkdir -p "$tmp/41/bin" "$tmp/41/stubbin"
cp "$VIS_ROOT/bin/vis-targets" "$tmp/41/bin/vis-targets"
printf '[workspace]\nmembers = ["crates/x"]\n' > "$tmp/41/Cargo.toml"
cat > "$tmp/41/stubbin/cargo" <<'EOS'
#!/bin/sh
case "$*" in *metadata*) echo '{"packages":[{"name":"x"}]}' ;; *) exit 0 ;; esac
EOS
chmod +x "$tmp/41/stubbin/cargo"
printf '#!/bin/sh\nexit 2\n' > "$tmp/41/stubbin/sort"
chmod +x "$tmp/41/stubbin/sort"
expect_fail_dev "A6: vis-targets sort hỏng bị bắt" "sort hỏng" env PATH="$tmp/41/stubbin:$PATH" CARGO="$tmp/41/stubbin/cargo" bash "$tmp/41/bin/vis-targets"
# 42) vis-gc-targets: grep kiểm worktree hỏng ⇒ từ chối dọn (không xoá target đang build)
mkdir -p "$tmp/42/bin" "$tmp/42/wt/target" "$tmp/42/stubbin"
cp "$VIS_ROOT/bin/vis-gc-targets" "$tmp/42/bin/vis-gc-targets"
cat > "$tmp/42/stubbin/git" <<EOS
#!/bin/sh
case "\$*" in
  *"worktree list --porcelain"*) echo "worktree $tmp/42/wt" ;;
esac
exit 0
EOS
chmod +x "$tmp/42/stubbin/git"
cat > "$tmp/42/stubbin/ps" <<'EOS'
#!/bin/sh
echo "cargo build"
EOS
chmod +x "$tmp/42/stubbin/ps"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in -F) exit 2;; esac; done\nexec "%s" "$@"\n' "$REAL_GREP" > "$tmp/42/stubbin/grep"
chmod +x "$tmp/42/stubbin/grep"
expect_fail_dev "A6: vis-gc-targets grep ps hỏng bị bắt" "grep lỗi" env PATH="$tmp/42/stubbin:$PATH" bash "$tmp/42/bin/vis-gc-targets" --force
# 43) vis-soak: ghi log hỏng (LOG là thư mục) ⇒ dừng rõ, không mất bằng chứng lặng lẽ
mkdir -p "$tmp/43/bin" "$tmp/43/logdir"
cp "$VIS_ROOT/bin/vis-soak" "$tmp/43/bin/vis-soak"
expect_fail_dev "A6: vis-soak tee hỏng bị bắt" "ghi log hỏng" bash "$tmp/43/bin/vis-soak" --append --log "$tmp/43/logdir"
# 44) **ST-839** vis-targets --preflight: thiếu target wasm ⇒ BLOCKED-ENV exit 3
mkdir -p "$tmp/44/bin" "$tmp/44/stubbin" "$tmp/44/sysroot"
cp "$VIS_ROOT/bin/vis-targets" "$tmp/44/bin/vis-targets"
cat > "$tmp/44/stubbin/rustc" <<EOS
#!/bin/sh
case "\$*" in
  *"--print sysroot"*) echo "$tmp/44/sysroot" ;;
  *) exit 1 ;;
esac
EOS
chmod +x "$tmp/44/stubbin/rustc"
expect_exit3 "A6: vis-targets thiếu target wasm" "BLOCKED-ENV: thiếu target" \
    env RUSTC="$tmp/44/stubbin/rustc" CARGO=true bash "$tmp/44/bin/vis-targets" --preflight
# 45) **ST-839** vis-wasm-suite --preflight: thiếu runtime ⇒ BLOCKED-ENV exit 3
mkdir -p "$tmp/45/bin" "$tmp/45/stubbin" "$tmp/45/sysroot/lib/rustlib/wasm32-wasip1/lib"
cp "$VIS_ROOT/bin/vis-wasm-suite" "$tmp/45/bin/vis-wasm-suite"
cat > "$tmp/45/stubbin/rustc" <<EOS
#!/bin/sh
case "\$*" in
  *"--print sysroot"*) echo "$tmp/45/sysroot" ;;
  *) exit 1 ;;
esac
EOS
chmod +x "$tmp/45/stubbin/rustc"
case "$(uname -s 2>/dev/null)" in
    MINGW* | MSYS* | CYGWIN*)
        # Python trên Windows không chạy trực tiếp script sh giả làm rustc (WinError 193):
        # dùng rustc thật (target wasm32-wasip1 đã cài) để vẫn kiểm nhánh thiếu runtime.
        expect_exit3 "A6: vis-wasm-suite thiếu runtime" "BLOCKED-ENV: không có wasmtime" \
            env RUSTC="$(cygpath -w "$(command -v rustc)")" CARGO=true \
            python3 "$tmp/45/bin/vis-wasm-suite" --preflight --runtime wasmtime
        ;;
    *)
        expect_exit3 "A6: vis-wasm-suite thiếu runtime" "BLOCKED-ENV: không có wasmtime" \
            env PATH="$tmp/45/stubbin:$PATH" RUSTC="$tmp/45/stubbin/rustc" CARGO=true \
            python3 "$tmp/45/bin/vis-wasm-suite" --preflight --runtime wasmtime
        ;;
esac

# --- **ST-879 (bin-hardening đợt 3 B)**: fail-injection `set -e` cho từng script cổng ---
# 47) bin/vis: thiếu _vis-toolchain.sh ⇒ `source` lỗi phải dừng ngay (rc=1), không đi tiếp tới exit 78.
mkdir -p "$tmp/47/bin"
cp "$VIS_ROOT/bin/vis" "$tmp/47/bin/vis"
expect_fail_b "B: vis source hỏng dừng ngay" "_vis-toolchain" bash "$tmp/47/bin/vis" explain VS0107
# 48) bin/vis-dev: `dirname` hỏng ⇒ VIS_ROOT hỏng, source thiếu ⇒ dừng (không thành exit 78).
mkdir -p "$tmp/48/stubbin" "$tmp/48/root"
printf '#!/bin/sh\nexit 1\n' >"$tmp/48/stubbin/dirname"; chmod +x "$tmp/48/stubbin/dirname"
expect_fail_b "B: vis-dev dirname hỏng bị bắt" "_vis-toolchain" \
    env PATH="$tmp/48/stubbin:$PATH" bash "$DEV" rules --root "$tmp/48/root"
# 49) bin/vis-lock: `cat` hỏng khi dựng PYCODE ⇒ dừng (trước đây chạy python rỗng exit 0).
mkdir -p "$tmp/49/stubbin"
printf '#!/bin/sh\nexit 1\n' >"$tmp/49/stubbin/cat"; chmod +x "$tmp/49/stubbin/cat"
expect_fail_b "B: vis-lock cat hỏng bị bắt" "" \
    env PATH="$tmp/49/stubbin:$PATH" bash "$VIS_ROOT/bin/vis-lock" -- true
# 50) bin/vis-remote: `mktemp` hỏng ở đầu ⇒ die 3 rõ.
mkdir -p "$tmp/50/stubbin"
printf '#!/bin/sh\nexit 1\n' >"$tmp/50/stubbin/mktemp"; chmod +x "$tmp/50/stubbin/mktemp"
expect_fail_b "B: vis-remote mktemp hỏng bị bắt" "không tạo được thư mục tạm" \
    env PATH="$tmp/50/stubbin:$PATH" bash "$VIS_ROOT/bin/vis-remote" --hosts
# 51) bin/vis-release: `awk` đọc version hỏng ⇒ thông điệp rõ (không chết mơ hồ).
mkdir -p "$tmp/51/stubbin"
printf '#!/bin/sh\nexit 2\n' >"$tmp/51/stubbin/awk"; chmod +x "$tmp/51/stubbin/awk"
expect_fail_b "B: vis-release awk hỏng bị bắt" "không đọc được version" \
    env PATH="$tmp/51/stubbin:$PATH" bash "$VIS_ROOT/bin/vis-release" --dry-run
# 52) bin/vis-linux: backend ssh lỗi ⇒ die 3 BLOCKED-ENV.
mkdir -p "$tmp/52/stubbin"
printf '#!/bin/sh\nexit 1\n' >"$tmp/52/stubbin/ssh"; chmod +x "$tmp/52/stubbin/ssh"
expect_fail_b "B: vis-linux ssh hỏng bị bắt" "không ssh được" \
    env VIS_LINUX_BACKEND=ssh VIS_LINUX_SSH=fake PATH="$tmp/52/stubbin:$PATH" \
    bash "$VIS_ROOT/bin/vis-linux" probe
# 53) bin/vis-status: `sed` in bảng job hỏng ⇒ dừng non-zero (trước đây nuốt lỗi rồi exit 0).
mkdir -p "$tmp/53/bin" "$tmp/53/agent/JOURNAL" "$tmp/53/stubbin"
cp "$VIS_ROOT/bin/vis-status" "$tmp/53/bin/vis-status"
cat >"$tmp/53/bin/vis-jobs" <<'EOS'
#!/bin/sh
printf 'PID CMD\n123 cargo build\n'
EOS
chmod +x "$tmp/53/bin/vis-jobs"
printf '#!/bin/sh\nfor a in "$@"; do case "$a" in "s/^/  /") exit 1;; esac; done\nexec "%s" "$@"\n' "$REAL_SED" >"$tmp/53/stubbin/sed"
chmod +x "$tmp/53/stubbin/sed"
expect_fail_b "B: vis-status sed hỏng bị bắt" "" \
    env PATH="$tmp/53/stubbin:$PATH" bash "$tmp/53/bin/vis-status"
# 54) bin/vis-targets: `tr` hỏng sau khi lấy metadata ⇒ báo không đọc được, exit 2.
mkdir -p "$tmp/54/bin" "$tmp/54/stubbin"
cp "$VIS_ROOT/bin/vis-targets" "$tmp/54/bin/vis-targets"
printf '[workspace]\nmembers = ["crates/x"]\n' >"$tmp/54/Cargo.toml"
cat >"$tmp/54/stubbin/cargo" <<'EOS'
#!/bin/sh
case "$*" in *metadata*) echo '{"packages":[{"name":"x"}]}' ;; *) exit 0 ;; esac
EOS
chmod +x "$tmp/54/stubbin/cargo"
printf '#!/bin/sh\nexit 1\n' >"$tmp/54/stubbin/tr"; chmod +x "$tmp/54/stubbin/tr"
expect_fail_b "B: vis-targets tr hỏng bị bắt" "không đọc được workspace metadata" \
    env PATH="$tmp/54/stubbin:$PATH" CARGO="$tmp/54/stubbin/cargo" bash "$tmp/54/bin/vis-targets"
# 55) bin/vis-soak: vòng gate đỏ (exit 7) ⇒ dừng đúng mã 7 + ghi log, không chạy tiếp vòng sau.
mkdir -p "$tmp/55/bin" "$tmp/55/tmp"
cp "$VIS_ROOT/bin/vis-soak" "$tmp/55/bin/vis-soak"
printf '#!/bin/sh\nexit 7\n' >"$tmp/55/vis-dev"; chmod +x "$tmp/55/vis-dev"
expect_fail_b "B: vis-soak vòng đỏ dừng" "DỪNG ở gate-1" \
    env VIS_SOAK_TMPDIR="$tmp/55/tmp" bash "$tmp/55/bin/vis-soak" --log "$tmp/55/soak.log"
# 56) bin/vis-dag-check: `mktemp` hỏng ⇒ exit 2 + thông điệp rõ.
mkdir -p "$tmp/56/stubbin"
printf '#!/bin/sh\nexit 1\n' >"$tmp/56/stubbin/mktemp"; chmod +x "$tmp/56/stubbin/mktemp"
expect_fail_b "B: vis-dag-check mktemp hỏng bị bắt" "không tạo được tệp tạm metadata" \
    env PATH="$tmp/56/stubbin:$PATH" CARGO=true bash "$VIS_ROOT/bin/vis-dag-check"
# 57) bin/vis-gc-targets: `df` hỏng ⇒ từ chối dọn (exit 3), không coi đĩa rỗng/đủ.
mkdir -p "$tmp/57/stubbin"
printf '#!/bin/sh\nexit 1\n' >"$tmp/57/stubbin/df"; chmod +x "$tmp/57/stubbin/df"
expect_fail_b "B: vis-gc-targets df hỏng bị bắt" "không đọc được dung lượng trống" \
    env PATH="$tmp/57/stubbin:$PATH" bash "$VIS_ROOT/bin/vis-gc-targets"
# 57b) **ST-1266**: vis-gc-targets từ chối giá trị số rỗng/thiếu; help script không lộ code.
n=$((n + 1))
gc_bad=0
for args in "--min-free-gb '' --apply" "--target-free-gb '' --apply" "--age-days '' --apply" "--min-free-gb"; do
    if eval "bash '$VIS_ROOT/bin/vis-gc-targets' $args" >"$tmp/out" 2>&1; then gc_bad=1; fi
    if ! grep -q 'số nguyên\|cần giá trị' "$tmp/out"; then gc_bad=1; fi
done
if [ "$gc_bad" -eq 0 ]; then echo "ok $n - ST-1266: vis-gc-targets từ chối tham số rỗng"; else echo "not ok $n - ST-1266: vis-gc-targets lọt tham số rỗng"; bad=$((bad + 1)); fi
n=$((n + 1))
help_bad=0
for f in vis-remote vis-targets vis-gc-targets vis-jobs vis-gate-windows; do
    if bash "$VIS_ROOT/bin/$f" --help 2>&1 | grep -qE '^set -e|^VIS_ROOT=|^REPO=|^APPLY=|^JSON='; then help_bad=1; fi
done
if [ "$help_bad" -eq 0 ]; then echo "ok $n - ST-1266: --help 5 script không lộ code"; else echo "not ok $n - ST-1266: --help còn lộ code"; bad=$((bad + 1)); fi
# --- parity-guard (ST-1012): chống test parity VM–VM tái phát ---
mk_pg() {
    local d="$1"
    mkdir -p "$d/agent" "$d/crates/x/src" "$d/crates/vis-cli/tests"
    printf '// x\n' > "$d/crates/x/src/a.rs"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; printf 'f\tf()\n'; } > "$d/agent/API-STD.txt"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; printf 'VS0001\tx\n'; } > "$d/agent/API-CODES.txt"
    { echo '# SPDX-License-Identifier: MIT OR Apache-2.0'; echo '| ST-1 | x |'; } > "$d/agent/QUEUE.md"
    { echo '# Trạng thái hiện hành ViScript (API-STD 1/1 module · `1` QUEUE (cuối `ST-1` DONE))'
      echo '- **Kiến trúc & Chất lượng kho**: `API-STD = 1`, `API-CODES = 1`, `R8 = 1/40`, max `src/` 1 dòng (`crates/x/src/a.rs`)'
    } > "$d/agent/ACTIVE.md"
}
# 58) mảng args CLI trùng trong vòng for ⇒ đỏ
mk_pg "$tmp/58"
cat >"$tmp/58/crates/vis-cli/tests/p1.rs" <<'EOS'
fn t() {
    for co in [&["--time"][..], &["--time"][..]] {}
}
EOS
expect_fail_dev "parity-guard: mảng args trùng bị bắt" "PARITY" "$SL" --root "$tmp/58"
# 59) let _ = vm ⇒ đỏ
mk_pg "$tmp/59"
cat >"$tmp/59/crates/vis-cli/tests/p2.rs" <<'EOS'
fn f(vm: bool) {
    let _ = vm;
}
EOS
expect_fail_dev "parity-guard: let _ = vm bị bắt" "PARITY" "$SL" --root "$tmp/59"
# 60) truyền --vm như cờ CLI thật ⇒ đỏ
mk_pg "$tmp/60"
cat >"$tmp/60/crates/vis-cli/tests/p3.rs" <<'EOS'
fn t() {
    let _ = chay(&["run", "--vm", "x"]);
}
EOS
expect_fail_dev "parity-guard: cờ --vm CLI bị bắt" "PARITY" "$SL" --root "$tmp/60"
# 61) nhãn sentinel --vm, sau `--`, và cặp interp/VM hợp lệ ⇒ xanh
mk_pg "$tmp/61"
cat >"$tmp/61/crates/vis-cli/tests/ok.rs" <<'EOS'
fn t() {
    if engine == "--vm" {}
    let _ = chay("--vm");
    for co in [&["--time"][..], &["--time", "--interp"][..]] {}
    Command::new("vis").arg("run").arg("--").args(["--time", "--vm"]);
}
EOS
expect_ok_cmd "parity-guard: sentinel/sau --/hai engine xanh" "$SL" --root "$tmp/61"
# --- ST-1247: tài liệu phát hành khớp Cargo & chặn tuyên bố phiên bản cũ hiện hành ---
# 62) tài liệu phát hành khớp Cargo ⇒ xanh
mk_sl_ver "$tmp/62" 0.9.0 0.9.0
expect_ok_cmd "R11: tài liệu phát hành khớp Cargo" "$SL" --root "$tmp/62"
# 63) tài liệu phát hành lệch Cargo ⇒ đỏ
mk_sl_ver "$tmp/63" 0.9.0 0.8.0
expect_fail_dev "R11: tài liệu phát hành lệch Cargo" "SỐ-LIỆU phiên bản tài liệu" "$SL" --root "$tmp/63"
# 64) tuyên bố phiên bản cũ hiện hành ⇒ đỏ
cp -r "$tmp/62" "$tmp/64"
printf '\n## Hạn chế (`v0.8.0` hiện hành)\n' >> "$tmp/64/README.md"
expect_fail_dev "R11: tuyên bố phiên bản cũ hiện hành" "SỐ-LIỆU phiên bản cũ" "$SL" --root "$tmp/64"
# 65) nhắc lịch sử có nhãn lịch sử ⇒ vẫn xanh
cp -r "$tmp/62" "$tmp/65"
printf '\nGhi chú lịch sử: phiên bản `0.8.0` là bản trước.\n' >> "$tmp/65/README.md"
expect_ok_cmd "R11: lịch sử có nhãn được phép" "$SL" --root "$tmp/65"
# 66) phiên bản cũ nhắc trần trong tài liệu hiệu lực ⇒ đỏ (ST-1249)
cp -r "$tmp/62" "$tmp/66"
printf '\nTài liệu cho ViScript v0.8.0.\n' > "$tmp/66/docs/xu-ly-mau.md"
expect_fail_dev "R11: phiên bản cũ nhắc trần" "SỐ-LIỆU phiên bản cũ" "$SL" --root "$tmp/66"
# 67) ví dụ --version cũ trong VISUP ⇒ đỏ
cp -r "$tmp/62" "$tmp/67"
printf '\ncurl … | sh -s -- --version 0.8.0\n' > "$tmp/67/docs/VISUP.md"
expect_fail_dev "R11: ví dụ --version cũ" "SỐ-LIỆU phiên bản cũ" "$SL" --root "$tmp/67"
# 68) tài liệu web/VS Code lệch phiên bản ⇒ đỏ
cp -r "$tmp/62" "$tmp/68"
mkdir -p "$tmp/68/web/server/static/guide" "$tmp/68/editors/vscode"
printf '<p>ViScript 0.8.0</p>\n' > "$tmp/68/web/server/static/guide/tour.html"
printf 'Extension cho ViScript `v0.8.0`.\n' > "$tmp/68/editors/vscode/README.md"
expect_fail_dev "R11: web/VS Code README cũ" "SỐ-LIỆU phiên bản cũ" "$SL" --root "$tmp/68"
# 69) tiền phát hành Cargo khớp tài liệu (cùng hậu tố) ⇒ xanh
mk_sl_ver "$tmp/69" 0.10.0-rc1 0.10.0-rc1
expect_ok_cmd "R11: tiền phát hành khớp" "$SL" --root "$tmp/69"
if [ "$bad" -ne 0 ]; then echo "# fixtures: FAIL ($bad)"; exit 1; fi
echo "# fixtures: PASS (cây sạch phải xanh)"
