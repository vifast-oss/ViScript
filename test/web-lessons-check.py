# SPDX-License-Identifier: MIT OR Apache-2.0
"""Kiểm mọi bài học web bằng stdout thật (đợt rà soát VD-511/web):

- examples.json (tiếng Việt): có expected_stdout không rỗng và stdout thật
  (chạy bằng `vis run`, stdin rỗng) khớp từng byte.
- examples-i18n.json (en/ja/zh/ko): đủ 4 ngữ cho mọi bài, code + expected
  không rỗng, chạy thật khớp từng byte.

Trước đợt này expected_stdout là trường chết (bản vi toàn null, không cổng
nào tiêu thụ) nên bài học đổi output vẫn xanh. Chạy trong gate --fast cạnh
examples-smoke (nơi đó kiểm chuỗi con trên cả hai engine cho bản vi).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
STATIC = REPO / "web/server/static"
LANGS = ("en", "ja", "zh", "ko")


def resolve_bin() -> str:
    explicit = os.environ.get("VIS")
    if explicit:
        p = Path(explicit)
        # MSYS/Windows: `bin/vis-dev` truyền đường dẫn không `.exe`; Python không tự thêm như bash.
        if not p.is_file() and os.name == "nt" and not p.suffix:
            p = p.with_name(p.name + ".exe")
        if not p.is_file():
            raise SystemExit(f"web-lessons: không thấy binary {p}")
        return str(p)
    ten = "vis.exe" if os.name == "nt" else "vis"
    target = Path(os.environ.get("CARGO_TARGET_DIR") or (REPO / "target"))
    built = target / "debug" / ten
    if built.is_file():
        return str(built)
    if os.name != "nt" and (REPO / "vis").is_file():
        return str(REPO / "vis")
    raise SystemExit(f"web-lessons: chưa có target/debug/{ten} — chạy build trước")


def run_one(vis: str, td: Path, idx: int, code: str) -> tuple[int, str, str]:
    path = td / f"lesson-{idx}.vis"
    path.write_text(code, encoding="utf-8")
    r = subprocess.run([vis, "run", "--no-cache", str(path)], capture_output=True,
                       text=True, timeout=120, cwd=REPO, input="")
    return r.returncode, r.stdout, r.stderr


def main() -> int:
    vis = resolve_bin()
    entries = json.loads((STATIC / "examples.json").read_text(encoding="utf-8"))
    i18n = json.loads((STATIC / "examples-i18n.json").read_text(encoding="utf-8"))

    cases: list[tuple[str, str, str]] = []  # (tên, code, expected)
    errors: list[str] = []
    vi_ids = [e["id"] for e in entries]
    for e in entries:
        exp = e.get("expected_stdout")
        if not exp:
            errors.append(f"{e['id']}: expected_stdout rỗng/null ở examples.json")
            continue
        cases.append((f"{e['id']}/vi", e["code"], exp))
    if set(i18n.keys()) != set(vi_ids):
        errors.append(f"tập id lệch: examples-i18n thiếu {sorted(set(vi_ids) - set(i18n))}, "
                      f"thừa {sorted(set(i18n) - set(vi_ids))}")
    for lid, langs in i18n.items():
        for lang in LANGS:
            item = langs.get(lang)
            if item is None:
                errors.append(f"{lid}/{lang}: thiếu bản dịch")
                continue
            if not item.get("code") or not item.get("expected_stdout"):
                errors.append(f"{lid}/{lang}: code/expected_stdout rỗng")
                continue
            cases.append((f"{lid}/{lang}", item["code"], item["expected_stdout"]))

    print("TAP version 13")
    print(f"1..{len(cases)}")
    bad = 0
    with tempfile.TemporaryDirectory(prefix="web-lessons-") as td:
        td_path = Path(td)
        for idx, (name, code, exp) in enumerate(cases, 1):
            rc, out, err = run_one(vis, td_path, idx, code)
            if rc == 0 and out == exp:
                print(f"ok {idx} - {name}")
            else:
                bad += 1
                detail = (err.strip().splitlines() or [f"exit {rc}"])[-1]
                print(f"not ok {idx} - {name}: {detail}")
                if rc == 0:
                    print(f"#   stdout thật: {out[:160]!r}")
                    print(f"#   expected:    {exp[:160]!r}")
    for e in errors:
        print(f"# SCHEMA: {e}", file=sys.stderr)
        bad += 1
    if bad:
        print(f"# web-lessons: {bad} lỗi/{len(cases)} bài", file=sys.stderr)
        return 1
    print(f"# web-lessons: {len(cases)}/{len(cases)} bài khớp expected_stdout")
    return 0


if __name__ == "__main__":
    sys.exit(main())
