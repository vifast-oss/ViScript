# SPDX-License-Identifier: MIT OR Apache-2.0
"""Đăng ký cấu hình các vòng muộn (R154..R158) cho `gen_report_json.py`.

Tách khỏi `gen_report_json.py` để giữ trần R1 (≤1500 dòng/tệp Python); generator chỉ gọi
`register(ROUNDS)` một lần.
"""

from rounds_r154 import ROUND as ROUND_154

ROUND_155 = {
    "head": "f131f8ef",
    "build_id": "R155-viscript-2026-12-13",
    "commits": {
        "ST-795": ["581c1e65"],
        "ST-796": ["20a82dd6"],
        "ST-797": ["6f300bda"],
        "ST-798": ["be071894"],
        "ST-799": ["30a60bb9"],
        "ST-800": ["d87e7469"],
        "ST-801": ["33cd584b"],
        "ST-802": ["f131f8ef"],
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
        "ST-802": "DONE f131f8ef: fmt byte-identical + idempotent cho nội suy lồng/escape lồng",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "gate --fast PASS trên ps (VD-289); vi-du-smoke 256/256; vis-docs-check OK; doc-python-smoke 331 khối OK.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "VIS_DIFF_N=100000: tong=100000, loi_tinh=6360, chay=93640, lech=0 sau ST-802; bin/vis-parity-sem 512 ca, 0 lệch.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 550,
        "note": "test/sem 550 ca (500 .vis + 50 .vish; core 512 parity); fmt corpus 1135 tệp 0 cần sửa; doc-python-smoke 331 khối.",
    },
    "perf": {
        "baseline": "Không tối ưu lát này (ưu tiên ổn định); bench release tham khảo: opt-bench 7 ms, mapbench 8 ms, listbench 3 ms (VM).",
        "host": "ps (Linux x86_64)",
        "linux_gate": "gate --fast PASS; vis-diff 100k lệch 0; parity-sem 512 ca lệch 0",
    },
    "license": "# R155 — ViScript, vòng 155 (ST-795..802: nội suy escape lồng, đa ngữ explain, parity-sem, fmt)\n",
}


ROUND_156 = dict(ROUND_155)
ROUND_156.update(
    head="5b83e8a1",
    build_id="R156-viscript-2026-12-13",
    commits={**ROUND_155["commits"], "ST-803": ["5b83e8a1"]},
    notes={
        **ROUND_155["notes"],
        "ST-803": "DONE 5b83e8a1: decode chấp sentinel 18..; 2 fixture range; roundtrip xanh",
    },
    sim={
        **ROUND_155["sim"],
        "note": "VIS_DIFF_N=100000: tong=100000, loi_tinh=6360, chay=93640, lech=0 sau ST-803; parity-sem 514 ca, 0 lệch.",
    },
    coverage={
        **ROUND_155["coverage"],
        "fixtures": 552,
        "note": "test/sem 552 ca (502 .vis + 50 .vish; core 514 parity); fmt corpus 1135 tệp 0 cần sửa; doc-python-smoke 331 khối.",
    },
    license="# R156 — ViScript, vòng 156 (ST-795..803: nội suy escape lồng, đa ngữ, parity-sem, sentinel range mở)\n",
)


ROUND_157 = dict(ROUND_156)
ROUND_157.update(
    head="0fdee20d",
    build_id="R157-viscript-2026-12-13",
    commits={**ROUND_156["commits"], "ST-804": ["0fdee20d"]},
    notes={
        **ROUND_156["notes"],
        "ST-804": "DONE 0fdee20d: vis-parity-sem --with-conformance; 1074 ca, 0 lệch",
    },
    sim={
        **ROUND_156["sim"],
        "diff_seeds": [3523158054, 20261213, 42424242],
        "note": "VIS_DIFF_N=100000 × 3 seed (3523158054/20261213/42424242): lech=0; parity-sem 514 ca (sem) và 1074 ca (kèm conformance), 0 lệch.",
    },
    coverage={
        **ROUND_156["coverage"],
        "note": "test/sem 552 ca (502 .vis + 50 .vish; core 514 parity); test/conformance 562 ca; fmt corpus 1135 tệp 0 cần sửa; doc-python-smoke 331 khối.",
    },
    license="# R157 — ViScript, vòng 157 (ST-795..804: nội suy escape lồng, đa ngữ, parity sem+conformance, sentinel range mở)\n",
)


ROUND_158 = dict(ROUND_157)
ROUND_158.update(
    head="f2f5ea76",
    build_id="R158-viscript-2026-12-13",
    commits={**ROUND_157["commits"], "ST-805": ["f2f5ea76"]},
    notes={
        **ROUND_157["notes"],
        "ST-805": "DONE f2f5ea76: sửa panic UTF-8 trong scan_interp; fuzz 3 phút 0 vi phạm",
    },
    gates={
        **ROUND_157["gates"],
        "note": "gate --fast PASS; vi-du-smoke 256/256; fuzz parser 3 phút 24.844.675 ca 0 vi phạm; doc-python-smoke 332 khối.",
    },
    license="# R158 — ViScript, vòng 158 (ST-795..805: nội suy, đa ngữ, parity sem+conformance, sửa panic UTF-8)\n",
)


def register(rounds: dict) -> None:
    """Gắn R154..R158 vào `ROUNDS` của generator (một lần gọi)."""
    rounds[154] = ROUND_154
    rounds[155] = ROUND_155
    rounds[156] = ROUND_156
    rounds[157] = ROUND_157
    rounds[158] = ROUND_158
