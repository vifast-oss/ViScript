# SPDX-License-Identifier: MIT OR Apache-2.0
"""Cấu hình R154 tách khỏi `gen_report_json.py` (R1: ≤1500 dòng/tệp Python)."""

ROUND = {
    "head": "96f03d9d",
    "build_id": "R154-viscript-2026-12-13",
    "commits": {
        "ST-795": ["581c1e65"],
        "ST-796": ["20a82dd6"],
        "ST-797": ["6f300bda"],
        "ST-798": ["be071894"],
        "ST-799": ["30a60bb9"],
        "ST-800": ["d87e7469"],
        "ST-801": ["33cd584b"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-795": "DONE 581c1e65: nội suy escape \\\"…\\\" trong {…}; {f(\\\"a}b\\\")} chạy hai engine",
        "ST-796": "DONE 20a82dd6: vis explain đọc [diagnostics] lang theo vis.toml; CLI > env > tệp > vi",
        "ST-797": "DONE 6f300bda: escape lồng — đếm cụm backslash, lowerer chỉ giải escape mức ngoài",
        "ST-798": "DONE be071894: $x/$env.NAME nêu đường thay thế (vẫn VS0604)",
        "ST-799": "DONE 30a60bb9: cap (read) nói rõ read là mặc định, chỉ (write) mới khai",
        "ST-800": "DONE d87e7469: HOF lệnh thiếu đối số ở biểu thức ⇒ VS0401; mẫu Phụ lục B hợp lệ",
        "ST-801": "DONE 33cd584b: bin/vis-parity-sem — 512 ca test/sem, interp≡VM 0 lệch",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "gate --fast PASS trên ps (VD-289); vi-du-smoke 256/256; vis-docs-check OK; doc-python-smoke 330 khối OK.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "VIS_DIFF_N=100000: tong=100000, loi_tinh=6360, chay=93640, lech=0 sau ST-800; bin/vis-parity-sem 512 ca, 0 lệch.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 550,
        "note": "test/sem 550 ca (500 .vis + 50 .vish; core 512); fmt corpus 1135 tệp 0 cần sửa; doc-python-smoke 330 khối.",
    },
    "perf": {
        "baseline": "Không tối ưu lát này (ưu tiên ổn định); bench release tham khảo: opt-bench 7 ms, mapbench 8 ms, listbench 3 ms (VM).",
        "host": "ps (Linux x86_64)",
        "linux_gate": "gate --fast PASS; vis-diff 100k lệch 0; parity-sem 512 ca lệch 0",
    },
    "license": "# R154 — ViScript, vòng 154 (ST-795..801: nội suy escape lồng, đa ngữ explain, parity-sem)\n",
}
