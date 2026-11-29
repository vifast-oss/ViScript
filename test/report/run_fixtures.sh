#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
set -u
cd "$(dirname "$0")/../.." || exit 1
if [ -z "${PYTHON:-}" ]; then
    for c in python3.12 python3.11 python3; do
        if command -v "$c" >/dev/null 2>&1; then PY="$c"; break; fi
    done
else
    PY="$PYTHON"
fi
echo "1..5"
n=0; bad=0
# **SỬA KÈM LÝ DO (VD-410 / ST-374a)**: bản cũ ghi cả 5 fixture vào `/tmp/vrepfx.out` cố định.
# Hai gate chạy song song ở hai worktree ghi đè file của nhau giữa lúc `run()` ghi xong và
# `grep` → đọc nhầm nội dung → `not ok ... sai lý do` oan (đã thấy ở ST-370a/c, ST-372a/b).
# Mỗi lần gọi lấy một file tạm riêng (tôn trọng TMPDIR) và dọn khi thoát; mọi ca, TAP,
# nội dung grep và mã thoát (0 PASS / 1 FAIL) giữ nguyên.
TMP=$(mktemp "${TMPDIR:-/tmp}/vrepfx.XXXXXX") || exit 1
trap 'rm -f "$TMP"' EXIT
run() {
    n=$((n + 1))
    if "$PY" test/report/check_report.py --file "test/report/fixtures/$1.json" --json-only >"$TMP" 2>&1; then
        echo "not ok $n - fixture $1 KHÔNG bị bắt"; bad=$((bad + 1))
    elif grep -q "$2" "$TMP"; then
        echo "ok $n - fixture $1 bị bắt"
    else
        echo "not ok $n - fixture $1 bị bắt nhưng sai lý do"; sed 's/^/    /' "$TMP"; bad=$((bad + 1))
    fi
}
run bad-head "head"
run bad-commit "commit"
run bad-status "queue"
run missing-task "thiếu task"
run bad-project "project"
if [ "$bad" -ne 0 ]; then echo "# fixtures: FAIL ($bad)"; exit 1; fi
echo "# fixtures: PASS"
