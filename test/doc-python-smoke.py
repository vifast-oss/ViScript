#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""ST-541 — smoke mọi khối ` ```python ` trong `docs/*.md` bằng `vis check`.

Quy ước repo: tài liệu dùng fence ` ```python ` (GitHub tô màu) thay cho ` ```vis `
cho tới khi nâng `BLOCK_COUNT` của cổng `test/doc-examples/doc_examples.py`. Cổng cũ
chỉ nhận ` ```vis ` nên các khối mới **không** được kiểm; tập lệnh này bù đúng lỗ đó.

- Quét `docs/*.md` (+ `README.md` nếu có fence trần ` ```python `).
- Bỏ qua fence có info string khác (` ```python title="ViScript" ` đã do
  `test/readme-examples.py` phụ trách).
- Khối có dòng đầu `# doc-smoke: skip` được bỏ qua có khai báo (dùng cho đoạn giả mã
  cố ý không biên dịch được); hiện chưa dùng.
- Không chạy chương trình, chỉ `vis check` — nên không cần mạng/đĩa/DB.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
DOCS = REPO / "docs"
FENCE = re.compile(r"^```python\s*$")
CLOSE = re.compile(r"^```\s*$")
SKIP = "# doc-smoke: skip"


def blocks():
    """Yield (tệp, dòng mở khối 1-based, nội dung) cho mọi khối ` ```python ` trần."""
    files = sorted(DOCS.glob("*.md"))
    if (DOCS / "vi").is_dir():
        files += sorted((DOCS / "vi").glob("*.md"))
    readme = REPO / "README.md"
    if readme.is_file():
        files.append(readme)
    for md in files:
        lines = md.read_text(encoding="utf-8").splitlines()
        i = 0
        while i < len(lines):
            if not FENCE.match(lines[i]):
                i += 1
                continue
            start = i + 1  # 1-based, dòng mở fence
            i += 1
            body: list[str] = []
            while i < len(lines) and not CLOSE.match(lines[i]):
                body.append(lines[i])
                i += 1
            i += 1
            src = "\n".join(body) + "\n"
            if any(line.strip().startswith(SKIP) for line in body[:3]):
                yield md.name, start, None
            else:
                yield md.name, start, src


def resolve_bin(explicit: str | None) -> str:
    if explicit:
        p = Path(explicit)
        if not p.is_file():
            raise SystemExit(f"doc-python-smoke: không thấy binary {p}")
        return str(p)
    ten = "vis.exe" if os.name == "nt" else "vis"
    # **ST-00 (gate macOS)**: `bin/vis-gate-macos --full` build vào `CARGO_TARGET_DIR`
    # riêng; hardcode `REPO/target` sẽ chạy binary cũ (0.2.0) và đỏ oan.
    target = Path(os.environ.get("CARGO_TARGET_DIR") or (REPO / "target"))
    built = target / "debug" / ten
    if built.is_file():
        return str(built)
    if os.name != "nt":
        shim = REPO / "vis"
        if shim.is_file():
            return str(shim)
    raise SystemExit("doc-python-smoke: chưa build `vis` (chạy cargo build trước)")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", default=None, help="đường dẫn binary vis (mặc định target/debug/vis)")
    ap.add_argument("--verbose", action="store_true")
    args = ap.parse_args()
    vis = resolve_bin(args.bin)

    ok = skip = 0
    fails: list[str] = []
    with tempfile.TemporaryDirectory(prefix="vis-docpy-") as tmp:
        for idx, (name, line, src) in enumerate(blocks()):
            if src is None:
                skip += 1
                if args.verbose:
                    print(f"{name}:{line}: SKIP")
                continue
            f = Path(tmp) / f"blk{idx}.vis"
            f.write_text(src, encoding="utf-8")
            o = subprocess.run([vis, "check", str(f)], capture_output=True, text=True)
            if o.returncode == 0:
                ok += 1
                if args.verbose:
                    print(f"{name}:{line}: OK")
            else:
                detail = (o.stdout + o.stderr).strip().splitlines()
                tail = detail[-1] if detail else f"exit {o.returncode}"
                fails.append(f"{name}:{line}: {tail}")
                print(f"{name}:{line}: FAIL — {tail}", file=sys.stderr)

    print(f"doc-python-smoke: {ok} khối OK, {skip} skip, {len(fails)} FAIL")
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.exit(main())
