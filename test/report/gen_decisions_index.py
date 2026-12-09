#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Sinh/kiểm `agent/DECISIONS-INDEX.md` từ `agent/DECISIONS.md`.

Chỉ mục là **dẫn xuất** của `DECISIONS.md`; script này giữ nó khỏi lệch khi thêm `VD` mới.
Không sửa nội dung quyết định. Mặc định `--check`: exit 1 khi thiếu hàng hoặc header sai số.

    python3 test/report/gen_decisions_index.py --check
    python3 test/report/gen_decisions_index.py --write-missing
    python3 test/report/gen_decisions_index.py --self-test

`--write-missing` chỉ **thêm** hàng còn thiếu (không viết lại hàng cũ), đúng quy ước
“không tự động sửa nội dung lịch sử”.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DECISIONS = ROOT / "agent/DECISIONS.md"
INDEX = ROOT / "agent/DECISIONS-INDEX.md"

HEADING = re.compile(r"^### (VD-[0-9]+)\b\s*(?:\([^)]*\)\s*)?[·—-]\s*(.*)$")
BULLET = re.compile(r"^- \*\*(VD-[0-9]+)\*\*\s+(.*)$")
TABLE = re.compile(r"^\| \*\*(VD-[0-9]+)\*\* \| (.*) \|$")
ROW = re.compile(r"^\| (VD-[0-9]+) \|.*\| ([^|]+) \| ([0-9]+\+?) \|$")
COUNT = re.compile(r"Có \*\*([0-9]+)\*\* mục định nghĩa")


def headings(text: str) -> list[tuple[str, str, int]]:
    """(id, tiêu đề 1 dòng, số dòng 1-based) cho mọi `### VD-... — ...`."""
    out: list[tuple[str, str, int]] = []
    seen: set[str] = set()
    for i, line in enumerate(text.splitlines(), 1):
        m = HEADING.match(line) or BULLET.match(line) or TABLE.match(line)
        if not m:
            continue
        vid, title = m.group(1), m.group(2).strip()
        if vid in seen:
            # VD-268/VD-269 có nhiều heading "(phần …)" — chỉ mục giữ mục **đầu tiên**.
            continue
        seen.add(vid)
        # Bỏ hậu tố *(A0, ...)* ở cuối heading — chỉ mục cần tiêu đề 1 dòng.
        title = re.sub(r"\s*\*\([^*]*\)\*\s*$", "", title).strip()
        out.append((vid, title, i))
    return out


def rows(text: str) -> list[tuple[str, str, str]]:
    out: list[tuple[str, str, str]] = []
    for line in text.splitlines():
        m = ROW.match(line)
        if m:
            out.append((m.group(1), m.group(2).strip(), m.group(3)))
    return out


def check(decisions_text: str, index_text: str) -> list[str]:
    hs = headings(decisions_text)
    rs = rows(index_text)
    errs: list[str] = []
    h_ids = [h[0] for h in hs]
    r_ids = [r[0] for r in rs]
    missing = [h for h in h_ids if h not in set(r_ids)]
    extra = [r for r in r_ids if r not in set(h_ids)]
    if missing:
        errs.append("thiếu hàng trong DECISIONS-INDEX: " + ", ".join(missing))
    if extra:
        errs.append("hàng không có mục định nghĩa trong DECISIONS: " + ", ".join(extra))
    if len(rs) != len(hs):
        errs.append(f"số hàng lệch: index={len(rs)}, decisions={len(hs)}")
    m = COUNT.search(index_text)
    if not m:
        errs.append("header thiếu câu 'Có **N** mục định nghĩa'")
    elif int(m.group(1)) != len(rs):
        errs.append(f"header ghi {m.group(1)} mục, thực tế {len(rs)} hàng")
    if hs and rs and rs[-1][0] != hs[-1][0]:
        errs.append(f"hàng cuối là {rs[-1][0]}, mục mới nhất là {hs[-1][0]}")
    # Không so số dòng của hàng cũ: nội dung được phép dịch khi thêm VD mới
    # (chỉ mục là lịch sử; `--write-missing` ghi đúng dòng cho hàng mới).
    return errs


def write_missing(decisions_text: str, index_text: str) -> int:
    have = {r[0] for r in rows(index_text)}
    add = [(vid, title, line) for vid, title, line in headings(decisions_text) if vid not in have]
    if not add:
        return 0
    text = index_text.rstrip("\n") + "\n"
    for vid, title, line in add:
        text += f"| {vid} | {title} | đã chốt | {line} |\n"
    INDEX.write_text(text, encoding="utf-8")
    return len(add)


def self_test() -> int:
    dec = "# D\n\n### VD-01 — Một — A0\n### VD-02 — Hai *(A0, 2026-01-01)*\n"
    idx = (
        "Có **2** mục định nghĩa\n"
        "| VD | Tiêu đề | Trạng thái | Dòng |\n"
        "| VD-01 | Một — A0 | đã chốt | 3 |\n"
        "| VD-02 | Hai | đã chốt | 4 |\n"
    )
    assert not check(dec, idx), check(dec, idx)
    bad = idx.replace("| VD-02 | Hai | đã chốt | 4 |\n", "")
    assert check(dec, bad), "phải bắt được hàng thiếu"
    print("gen_decisions_index: self-test PASS")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Sinh/kiểm DECISIONS-INDEX từ DECISIONS")
    ap.add_argument("--root", default=str(ROOT), help="gốc repo (mặc định: repo hiện tại)")
    ap.add_argument("--check", action="store_true", help="exit 1 nếu chỉ mục lệch")
    ap.add_argument("--write-missing", action="store_true", help="chỉ thêm hàng còn thiếu")
    ap.add_argument("--self-test", action="store_true", help="chạy kiểm parser nội bộ")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    global DECISIONS, INDEX
    DECISIONS = Path(args.root) / "agent/DECISIONS.md"
    INDEX = Path(args.root) / "agent/DECISIONS-INDEX.md"
    d = DECISIONS.read_text(encoding="utf-8")
    i = INDEX.read_text(encoding="utf-8")
    if args.write_missing:
        n = write_missing(d, i)
        print(f"gen_decisions_index: đã thêm {n} hàng")
        i = INDEX.read_text(encoding="utf-8")
    errs = check(d, i)
    if errs:
        for e in errs:
            print(f"gen_decisions_index: {e}", file=sys.stderr)
        return 1
    print(f"gen_decisions_index: OK ({len(rows(i))} mục)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
