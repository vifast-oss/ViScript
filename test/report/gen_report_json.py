#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Sinh `agent/reports/R<NN>-viscript.json` từ `QUEUE.md` tại một head cố định.

Script hợp nhất `gen-r35-json.py` + `gen-r36-json.py` (ST-310f) — giữ nguyên cấu hình
từng vòng, chỉ gom về một chỗ:

    python3 test/report/gen_report_json.py --round 35   # hoặc --round 36 --head <sha>

Mặc định dùng `head` đã chốt trong `ROUNDS`; `--head` để chốt lại khi A0 đổi head.
Script đọc `git show <head>:agent/QUEUE.md`, phủ **mọi** hàng `ST-*`/`KT-*`, lấy
status đúng QUEUE@head (kèm `queue` khi status chuẩn hoá/ghi đè khác raw), và chỉ
ghi commit đã có thật. Không placeholder `[SOAK_*]` trong JSON.
"""
from __future__ import annotations

import argparse, json, subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Chỉ các commit đã kiểm `git cat-file -e <sha>^{commit}`; task khác để [].
_COMMITS_CHUNG = {
    "ST-290": ["3627f3bc", "a48d5b8"],
    "ST-291": ["269ff71", "8cc3588"],
    "ST-292": ["eca4e82", "e47b3ca"],
    "ST-293": ["82064e9", "6d6bfe9"],
    "ST-294": ["39cc81cc", "e35dcf6"],
    "ST-295": ["ba4023f", "cd76da5"],
    "ST-296": ["8696edc", "c2accdf"],
    "ST-296d-tools": ["b36f8a5", "4b2484f"],
    "ST-296a": ["53990c0", "e04d051"],
    "ST-296b": ["067e1a5", "1b27cb8"],
    "ST-296c": ["ab8d393", "044b289"],
    "ST-296d": ["a1730c5", "90844bc"],
    "ST-297": ["f4cb136"],
    "ST-299a": ["5cc1903", "060a744"],
    "ST-299b": ["3b8049c", "aab5ffa"],
    "ST-300": ["3581c9a", "8286caf", "b3a9742"],
}

ROUNDS: dict[int, dict] = {
    35: {
        "head": "9af397648d0345c22b1351cdc1cfd308027093ca",  # cập nhật khi chốt
        "build_id": "gd2-v045-r35-{head7}-20261123",
        "commits": {
            **_COMMITS_CHUNG,
            "ST-297": ["f4cb136", "8a9f93e"],
            "ST-300": ["3581c9a", "8286caf", "b3a9742"],
        },
        "overrides": {
            # Bản JSON chốt R35 đã ghi DONE sau soak 4h; QUEUE@head còn REVIEW (legacy).
            "ST-298": "DONE",
        },
        "blocked_mode": "raw",  # R35: BLOCKED/REVIEW theo raw QUEUE
        # ST-298 được chỉnh tay sau soak 4h: `note` đứng trước `queue` trong bản chốt.
        "note_truoc_queue": {"ST-298"},
        "notes": {
            "ST-297": "DONE f4cb136: gate 3660/4; Windows 3x full 3611/0/3; #149 đóng",
            "ST-298": "DONE: 3x full 3611/0/3 @f4cb136; soak 4h 985 vong, fail 0, flake 1, free RAM 8204–8766 MB; proc/threads 0/0 sau mỗi vòng; fd/handle không đo được sau soak (NO_PROC; không còn tiến trình vis/cargo/rustc); dirty cuối 0; Windows Tier 1 (VD-283)",
            "ST-299a": "DONE 5cc1903/060a744: WasiHost wasm32-wasip1; wasm 26/26",
            "ST-299b": "DONE 3b8049c/aab5ffa: vis-loader đa tệp; native 29/29, wasm 28/28",
            "ST-300": "REVIEW: harness WASI 388/390 = 99,5%; release v0.4.5/R35 chờ",
            "ST-300b": "READY: tách vis-host-native/vis-pkg sau tag v0.4.5",
            "ST-301": "READY: đóng #192 + Pha 2a sau tag v0.4.5",
        },
        "blocked_q": {
            "ST-298": "Đã hoàn tất soak 4h + Tier 1; QUEUE@9af3976 còn REVIEW (legacy), trạng thái DONE ghi ở field queue override",
            "ST-300": "Harness WASI xong; phần release v0.4.5 + R35 + tag đang chờ A0",
        },
        "gates": {"fast": "PASS", "full": "—", "nightly": "PASS"},
        "sim": {
            "seeds": 0,
            "failures": 0,
            "diff_seeds": [202611230230, 20261115],
            "note": "diff 100k seed 202611230230 lech=0 (100000; 69,2 s); soak 3x seed 20261115 lech=0",
        },
        "coverage": {
            "tokens": 0,
            "fixtures": 525,
            "note": "test/sem 525 (475 .vis + 50 .vish); WASI: 388/390 eligible = 99,5%; native oracle 475/475",
        },
        "perf": {
            "baseline": "Giai đoạn 2 v0.4.5 — chưa tag; R35 đang chốt",
            "host": "ps (Linux; rustc 1.100.0)",
            "linux_gate": "PASS @f4cb136: 3660 passed / 4 skipped",
            "release_linux": "chưa chạy release v0.4.5; final QA chốt trước tag",
            "linux_soak": "final soak 45122b7/84e8eb6: 10/10 (759 s); 3x diff lech=0, host 54/54, cache 5/5, wasm 28/28",
            "windows_full": "3x full 3611/0/3 @f4cb136; host 54/54; targets 18/18 + 17/1; dirty 0",
            "windows_soak": "4h đang chạy; chưa công bố Tier 1",
            "wasi": "bin/vis-wasm-sem 388/390 eligible = 99,5%; VM 390/390; 2 stack-overflow interp (known)",
            "tags": "v0.4.0 @c2accdf; v0.4.1 @90844bc; v0.4.5 chưa tag",
            "note": "Không placeholder trong JSON; soak/Tier 1 chốt ở tài liệu md trước tag",
        },
        "license": "# R35 — ViScript, vòng 35 (Giai đoạn 2 `v0.4.5`) — sinh bởi gen_report_json.py\n",
    },
    36: {
        "head": "c3b7290751aaa9ab131eb89ba8829d4f78078e47",  # cập nhật khi A0 chốt head R36
        "build_id": "gd3-v050-r36-{head7}-20261123",
        "commits": {
            **_COMMITS_CHUNG,
            "ST-297": ["f4cb136"],
            "ST-298": ["30890ba", "3daff62"],
            "ST-300": ["3581c9a", "8286caf", "b3a9742", "84e8eb6"],
            "ST-300b": ["5675a7f", "770fdf7"],
            "ST-300m1": ["24ee56e", "2cbbed0", "d6aa839", "c3b7290"],
            "ST-301": ["3e8c2cc", "2bc6be7"],
            "ST-302": ["d444c9c", "d3ea467"],
            "ST-303": ["728a5bc", "a114e38"],
            "ST-304": ["32b921d", "6e0675a"],
            "ST-305": ["b64e925", "fa1a70b"],
        },
        # Ghi đè trạng thái khi sổ QUEUE@head chưa lật. Giá trị gốc vẫn ghi ở trường `queue`.
        "overrides": {
            "ST-300m1": "DONE",    # đã merge vào head c3b7290
            "ST-302": "REVIEW",    # d3ea467 local, chưa merge; Windows/macOS quick chưa chạy
            "ST-304": "REVIEW",    # 6e0675a local, chưa merge; Windows/macOS chưa chạy
            "ST-304b": "REVIEW",   # đang chạy, chưa có commit
            "ST-305": "REVIEW",    # fa1a70b local; release v0.5.0 + 3-OS + R36 còn chờ
            "ST-306": "REVIEW",    # đang chạy, chưa có commit
        },
        "blocked_mode": "status",  # R36: BLOCKED/REVIEW theo status sau ghi đè
        "notes": {
            "ST-297": "DONE f4cb136: gate 3660/4; Windows 3x full 3611/0/3; #149 đóng",
            "ST-298": "DONE: v0.4.5 tag @3daff62; soak 4h Windows 985 vòng/0 fail; Tier 1",
            "ST-299a": "DONE 5cc1903/060a744: WasiHost wasm32-wasip1; wasm 26/26",
            "ST-299b": "DONE 3b8049c/aab5ffa: vis-loader đa tệp; native 29/29, wasm 28/28",
            "ST-300": "DONE: vis-wasm-sem 388/390 eligible = 99,5%; 2 stack-overflow interp (#193)",
            "ST-300b": "DONE 770fdf7: tách vis-host-native/vis-pkg; main.rs 225 dòng",
            "ST-300m1": "DONE c3b7290 (merge): Darwin errno, #137 đóng; gate 3672/4; mps quick PASS; release arm64 PASS",
            "ST-300m2": "BLOCKED: CHƯA chạy trên mps rảnh — không có kết quả đo; chờ bin/vis-lock",
            "ST-300m3": "BLOCKED: CHƯA chạy 3x full + soak 4h trên mps — không tuyên bố Tier 1 macOS",
            "ST-301": "DONE 2bc6be7: lambda annot + T?? + #192/#155; fuzz 1h 0 vi phạm",
            "ST-302": "REVIEW d3ea467 (local, chưa merge): async impl/cmd #13 + derives Json #8; gate 3676/4; diff 100k lech=0",
            "ST-303": "DONE a114e38: vis new/doc/repl; gate 3671/4",
            "ST-304": "REVIEW 6e0675a (local, chưa merge): vish-edit; gate 3679/4; 8/8 test; warm 50 us",
            "ST-304b": "REVIEW: đang chạy; chưa có commit/kết quả trong repo",
            "ST-305": "REVIEW fa1a70b (local): LSP hover generic + completion std.* + VS Code; gate 3674/4; release v0.5.0 chờ",
            "ST-306": "REVIEW: đang chạy; chưa có commit/kết quả trong repo",
        },
        "blocked_q": {
            "ST-300m2": "Chưa chạy trên mps rảnh (không có kết quả #147/#152); chờ bin/vis-lock",
            "ST-300m3": "Chưa chạy 3x vis-gate-macos --full + soak 4h; chưa công bố macOS Tier 1",
            "ST-302": "d3ea467 local chưa merge; Windows/macOS quick chưa chạy",
            "ST-304": "6e0675a local chưa merge; Windows/macOS chưa chạy",
            "ST-304b": "Đang chạy; chưa có commit để nghiệm thu",
            "ST-305": "fa1a70b local; còn release v0.5.0 + QA 3-OS + R36",
            "ST-306": "Đang chạy; chưa có commit để nghiệm thu",
        },
        "gates": {"fast": "PASS", "full": "—", "nightly": "—"},
        "sim": {
            "seeds": 0,
            "failures": 0,
            "diff_seeds": [20261115],
            "note": "ST-302 (nhánh): diff 100k seed 20261115 lech=0 (84,6 s); R36 chưa chạy lại toàn ma trận",
        },
        "coverage": {
            "tokens": 0,
            "fixtures": 525,
            "note": "test/sem 525 (475 .vis + 50 .vish); WASI kế thừa R35 388/390 eligible = 99,5%",
        },
        "perf": {
            "baseline": "Giai đoạn 3 v0.5.0 — R36 QA prep, chưa tag",
            "host": "ps (Linux; rustc 1.93.1)",
            "linux_gate": "PASS @c3b7290: 3672/4 (m1); nhánh: ST-302 3676/4, ST-304 3679/4, ST-305 3674/4",
            "release_linux": "chưa chạy release v0.5.0",
            "linux_soak": "chưa chạy QA R36 (xem JOURNAL/v050-qa-matrix.md)",
            "windows_full": "chưa chạy QA R36",
            "windows_soak": "chưa chạy QA R36",
            "macos": "m1 quick PASS trên mps + release aarch64-apple-darwin PASS; m2/m3 BLOCKED, chưa có kết quả",
            "wasi": "kế thừa R35: 388/390 eligible = 99,5%; chưa chạy lại R36",
            "tags": "v0.4.0 @c2accdf; v0.4.1 @90844bc; v0.4.5 @3daff62; v0.5.0 chưa tag",
            "note": "Số QA 3-OS/soak R36 chỉ điền sau khi chạy đủ ma trận JOURNAL/v050-qa-matrix.md; không placeholder trong JSON",
        },
        "license": "# R36 — ViScript, vòng 36 (Giai đoạn 3 `v0.5.0`, QA prep) — sinh bởi gen_report_json.py\n",
    },
}

# **Sóng 113 (`VD-507`)**: CLI DX nhanh + phát hành `v0.1.1`. Thêm sau literal để giữ nguyên
# các cấu hình R35/R36 lịch sử; cùng schema với các vòng trước.
ROUNDS[47] = {
    "head": "5b1e15b8e59795324945575f2647308aaa74aae3",
    "build_id": "R47-viscript-2026-12-09",
    "commits": {
        "ST-425": ["51308e7b", "3228efcc"],
        "ST-426": ["83d63618"],
        "ST-427": ["5b1e15b8"],
    },
    # QUEUE@head còn READY cho 3 hàng mới; A0 chốt DONE sau khi Release + E2E xanh.
    "overrides": {"ST-425": "DONE", "ST-426": "DONE", "ST-427": "DONE"},
    "blocked_mode": "raw",
    "notes": {
        "ST-425": "DONE: mặc định vis run/vis test dùng VM (+cache), --interp escape hatch; vá variadic ...rest tại call-site (không đổi VBC1); test cache hermetic; gate --fast PASS",
        "ST-426": "DONE: vis run -e, tự định tuyến vis <tệp.vis>, shebang dòng 1; 3 test CLI parity VM≡interp",
        "ST-427": "DONE: bump 0.1.1 (workspace + 2 lock + VSCode + PHIEN_BAN + re-pin cache), tag v0.1.1, Release Latest 9 asset, E2E ps/psvn PASS, R47",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Sóng 113 (ST-427): gate --fast PASS trên ps + psvn (GATE_EXIT=0, DIRTY=0, C: 46G); clippy -D warnings PASS; dag/vscode-check/rules PASS (24 crate/5 tầng, 0 unsafe); WASI sem 390/390 + suite 28/28 + conformance 400x2; vis-diff 100k lech=0; fuzz_mutate + worker_leak_it PASS; staging vis-release --channel stable + vis-vscode-pack --verify PASS.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [20261115],
        "note": "vis-diff 100k seed 20261115 lech=0 (95.471 chương trình chạy, 65,9 s); fuzz_mutate 0 vi phạm; worker_leak_it 0 rò. Không soak 4h/24h theo VD-289 (chế độ Phát triển Kiến trúc).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 568,
        "note": "Số lịch sử 568 ca conformance; WASI sem 390/390 eligible (100%), suite 28/28, conformance 400x2 = 0 hỏng — chạy lại trên head v0.1.1.",
    },
    "perf": {
        "head_do": "5b1e15b8e59795324945575f2647308aaa74aae3",
        "baseline": "Sóng 112 (official ps, load 0.67/0.72): geomean runtime 5,300 → 5,096 ms (−3,8%); A/B ghim nhân geomean −14,4%. Sóng 113 không đổi runtime engine, chỉ đổi mặc định CLI sang VM.",
        "host": "ps (Linux x86_64, i5-1235U) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast + clippy + dag/vscode/rules; WASI 390/390 + 28/28 + 400x2; vis-diff 100k lech=0.",
        "windows_gate": "PASS: psvn gate --fast GATE_EXIT=0, DIRTY=0, C: 46G; đóng gói + smoke E2E tải thật PASS.",
        "version": "vis 0.1.1 / visup 0.1.1 — workspace + 2 Cargo.lock + VS Code + PHIEN_BAN `0.1.1+v011-2026-12-09`.",
        "kpi": "Mặc định vis run/vis test nay dùng VM (+cache) — người dùng nhận ngay tốc độ VM nhanh hơn interp 4–19×; KPI Sóng 112 (geomean ≤ 3,8 ms, runtime thắng Python ≥ 4/10) vẫn là mục tiêu của các sóng tối ưu tiếp theo.",
        "tag": "Tag duy nhất mới: v0.1.1 @5b1e15b8; v0.1.0 + Release v0.1.0 giữ nguyên.",
        "ghi_chu": "R47 phủ 100% 786/786 hàng QUEUE@head; 45 báo cáo PASS check_report.py --all; 0 thay đổi VBC1/ABI/LOCK_PHIEN_BAN.",
    },
    "license": "# R47 — ViScript, vòng 47 (Sóng 113, phát hành `v0.1.1`) — sinh bởi gen_report_json.py\n",
}

# **R132**: ba đợt kiến trúc kiểu ST-515/ST-516/ST-517 (Unknown/E-lat/builtin/hiệu năng/
# soundness #245/#248/#249/#250), head chốt sau docs ST-517h. Chỉ thêm cấu hình; giữ
# nguyên các vòng lịch sử phía trên.
ROUNDS[132] = {
    "head": "c357afd928eae724a3d619b04a15ad01a9c2c1ed",
    "build_id": "R132-viscript-2026-12-12",
    "commits": {
        "ST-515a": ["b8af32b2"],
        "ST-515b": ["219c6e7c"],
        "ST-515c": ["59950fb0"],
        "ST-515d": ["66a39fe4", "45c66ecd"],
        "ST-515e": ["dfc78ee2", "eb7152c7", "1e93c72d"],
        "ST-515f": ["812fb919"],
        "ST-515g": ["86275271"],
        "ST-515h": ["3278b298"],
        "ST-515i": ["40b769d7"],
        "ST-516a": ["22982a68", "c12193bb"],
        "ST-516b": ["5358cad7"],
        "ST-516c": ["e0bb2623"],
        "ST-516d": ["df8a1227"],
        "ST-516e": ["8353e448"],
        "ST-516f": ["25635529", "8eba17d9"],
        "ST-516g": ["ea853961"],
        "ST-516h": ["136838b1"],
        "ST-516i": ["0d984a1a", "12bb6c66"],
        "ST-516j": ["d3b35ea9"],
        "ST-516k": ["1c233d96"],
        "ST-516l": ["5307707d"],
        "ST-517a": ["ad4a6fc3"],
        "ST-517b": ["a0fc466f"],
        "ST-517c": ["5bea1631"],
        "ST-517d": ["d65d8b35"],
        "ST-517e": ["ae7dfc3c"],
        "ST-517f": ["ceae4d12"],
        "ST-517g": ["51556bd2"],
        "ST-517h": ["52c2db5e"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-515a": "DONE b8af32b2: #243 await lồng qua container; test ret_await_long_243 + ca khoá",
        "ST-515b": "DONE 219c6e7c: lõi #242 destructure trần (pat_err_sym + EnvSnap + cổng vế trần)",
        "ST-515c": "DONE 59950fb0: #244 spawn residual #243 (Task[ret], peel Task/task)",
        "ST-515d": "DONE 66a39fe4/45c66ecd: alias plain-bind #242; hết chẩn đoán thừa khi annot let-else không giải được",
        "ST-515e": "DONE dfc78ee2/eb7152c7/1e93c72d: Unknown C1-C3 (Type::Unknown, producer, cổng trần + tha Opt)",
        "ST-515f": "DONE 812fb919: E-a nền gens_than + carve thân generic",
        "ST-515g": "DONE 86275271: N1 trần Unknown bắt ở mọi biên annot (giữ ngoại lệ Opt)",
        "ST-515h": "DONE 3278b298: E-b giữ TypeRef T trong thân hàm generic; fixture prov-list-t-tra-list-int .out→.err",
        "ST-515i": "DONE 40b769d7: E-c TypeRef T trong thân method generic (self giữ {error} theo nợ)",
        "ST-516a": "DONE 22982a68/c12193bb: #238 upcast dyn Sub→dyn Base + container (chỉ lá dyn)",
        "ST-516b": "DONE 5358cad7: #236 hàng 19 collect_impl xuyên module, đúng một VS0302",
        "ST-516c": "DONE e0bb2623: S1 bảng builtin_method xương (2 hàng Span/Error)",
        "ST-516d": "DONE df8a1227: #247 task[T]→Task[T] tại named_type",
        "ST-516e": "DONE 8353e448: #229 builtin::method thử host.call_dyn_method cho list/str/map/set/stream/chan/span",
        "ST-516f": "DONE 25635529/8eba17d9: S2-1 Ty mở rộng + S2-2 bảng 53 hàng builtin",
        "ST-516g": "DONE ea853961: S2-3a test khoá nguyên văn chẩn đoán method lõi",
        "ST-516h": "DONE 136838b1: #230 MethodRet nguyên thuỷ/container + show tĩnh",
        "ST-516i": "DONE 0d984a1a/12bb6c66: S2-3b tyck dùng bảng builtin + vá hậu S4",
        "ST-516j": "DONE d3b35ea9: S2-4 runtime dùng bảng ở cổng loại trừ sugar",
        "ST-516k": "DONE 1c233d96: S2-5 LSP dùng bảng builtin, xoá PHUONG_LOI chép tay",
        "ST-516l": "DONE 5307707d: #231 kiểm thân mặc định gọi self.<m> khác trait ⇒ VS0403 tĩnh",
        "ST-517a": "DONE ad4a6fc3: #232 băm đệ quy khoá phức hợp + so_none",
        "ST-517b": "DONE a0fc466f: S3b container ép dyn theo tên trần (list/map/set/stream)",
        "ST-517c": "DONE 5bea1631: #248-A dispatcher giữ Unknown thay vì rửa {error}",
        "ST-517d": "DONE d65d8b35: #249-B mặc-định trường generic kiểm tại khai báo (rec_tmpl)",
        "ST-517e": "DONE ae7dfc3c: #249-A self của impl generic mang T thật (HParam ký hiệu)",
        "ST-517f": "DONE ceae4d12: #245-R1 cờ pat_err arm-local qua if/match + p9 lưu-rồi-annot",
        "ST-517g": "DONE 51556bd2: #248-B container Unknown qua Call/Method + rong phương thức giữ-rỗng",
        "ST-517h": "DONE 52c2db5e: #250 concrete→dyn trong container (Opt/map/Result/tuple/lồng 2 lớp)",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps và psvn cho mọi lát ST-515/516/517 (lượt cuối: psvn 4441 test, 0 fail @52c2db5e; docs R132 không đổi mã).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054, 20261115],
        "note": "vis-diff 100000 lech=0 tại các lát chạm compiler/runtime/VM (seed 3523158054; bộ nhanh 2000 seed 20261115); 0 flip ngoài ngân sách VD-602.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "test/sem 549 runnable (499 .vis + 50 .vish, core 511); diag_cmp 446 xanh / 70 lỗi biên dịch / 33 lỗi chạy (core 408/70/33); conformance fixtures 577 không đổi.",
    },
    "perf": {
        "baseline": "Đợt kiến trúc kiểu + soundness; không tag phát hành (PAUSED).",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS mọi lát; nextest 4441 passed/3 skipped trên psvn ở tip mã 52c2db5e.",
        "windows_gate": "PASS: psvn gate --fast 4441 test, 0 fail; vis-docs-check/report-check PASS.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "ST-517a đo A/B khoá bản ghi 10k: ~5,0s → 25ms (debug); các lát còn lại là soundness/kiến trúc kiểu, 0 đổi runtime.",
    },
    "license": "# R132 — ViScript, vòng 132 (ST-515/ST-516/ST-517 kiến trúc kiểu + soundness) — sinh bởi gen_report_json.py\n",
}

# **R133**: Sóng ST-518 thư viện thường dùng + tài liệu chi tiết + kết luận chẩn đoán đa ngữ.
# Chỉ thêm cấu hình; giữ nguyên các vòng lịch sử phía trên.
ROUNDS[133] = {
    "head": "ecd18000608d956c9a70f4435d71086db92d22a2",
    "build_id": "R133-viscript-2026-12-12",
    "commits": {
        "ST-518a": ["f2bcd5b0"],
        "ST-518b": ["1b600b8a", "ecd18000"],
        "ST-518c": ["c7cbeec5"],
        "ST-518d": ["d3f80bd9"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-518a": "DONE f2bcd5b0: str.slice (scalar Unicode) + list.slice (phần tử), âm từ cuối/clamp/không trap; API-STD 318→320; test/std 74→76",
        "ST-518b": "DONE 1b600b8a+ecd18000: 8 ví dụ thư viện + vi-du/README + 32 case smoke; sửa mẫu smoke path không phụ thuộc dấu phân cách Windows",
        "ST-518c": "DONE c7cbeec5: docs/thu-vien-chuan.md hướng dẫn 26 module theo tác vụ; trỏ từ docs/README + getting-started",
        "ST-518d": "DONE d3f80bd9: docs/chan-doan-da-ngu.md số liệu 57 mã vi/en/ja vs 290 điểm ghép chuỗi; kết luận chưa mở VIS_LANG; lộ trình 3 pha",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps và psvn tại ecd18000 (psvn 126/126 smoke, 0 fail; vis-docs-check/report-check/doc-examples PASS).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054, 20261115],
        "note": "vis-diff 100000 lech=0 (seed 3523158054) sau ST-518a; bộ nhanh 2000 seed 20261115 cũng lech=0.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "test/std 76 ca (thêm str_slice/list_slice); stdlib_it 345 passed; vi-du-smoke 126/126; test/sem 549; diag_cmp 446/70/33; conformance fixtures 577 không đổi.",
    },
    "perf": {
        "baseline": "Thư viện + tài liệu; không đổi engine/VM, không tag phát hành (PAUSED).",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; stdlib_it 345; test/std 76; smoke 126/126.",
        "windows_gate": "PASS: psvn gate --fast tại ecd18000; smoke 126/126; test/std 76.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "ST-518a chỉ thêm hai hàm std (slice) và test; 0 đổi VBC1/Value/ABI/engine; không có A/B hiệu năng.",
    },
    "license": "# R133 — ViScript, vòng 133 (ST-518 thư viện thường dùng + tài liệu + chẩn đoán đa ngữ) — sinh bởi gen_report_json.py\n",
}

# **R134**: Sóng ST-519 tiện ích dữ liệu (regex.escape/json.decode_lines) + tài liệu CLI/web.
# Chỉ thêm cấu hình; giữ nguyên các vòng lịch sử phía trên.
ROUNDS[134] = {
    "head": "268c04c7cec25f737436de89497d23198cad0dcd",
    "build_id": "R134-viscript-2026-12-12",
    "commits": {
        "ST-519a": ["95314993"],
        "ST-519b": ["10098dc1"],
        "ST-519c": ["268c04c7"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-519a": "DONE 95314993: regex.escape (regex-lite) + json.decode_lines (NDJSON strict, lỗi dòng vật lý, BOM từ chối); API-STD 320→322; test/std 76→78",
        "ST-519b": "DONE 10098dc1: SPEC/CHEAT/COMPAT/README/CHANGELOG + docs/thu-vien-chuan + web tra-cuu/index lên 322 hàm, bổ sung slice",
        "ST-519c": "DONE 268c04c7: docs/cli.md sổ tay CLI thực hành; trỏ từ docs/README + getting-started",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps và psvn tại 268c04c7 (psvn smoke 126/126, 0 fail); vis-docs-check 210 liên kết/57 tệp, doc-examples 31 khối.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 (seed 3523158054, ~71 s) sau ST-519a; không đổi VBC1/Value/engine ngoài 2 hàm std.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "test/std 78 ca (thêm regex_escape/json_decode_lines); stdlib_it 345 passed; lang_it 606; types_it 221; smoke 126/126; conformance fixtures 577 không đổi.",
    },
    "perf": {
        "baseline": "Tiện ích dữ liệu + tài liệu; không đổi engine/VM, không tag phát hành (PAUSED).",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; stdlib_it 345; test/std 78; smoke 126/126.",
        "windows_gate": "PASS: psvn gate --fast tại 268c04c7; smoke 126/126; test/std 78.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "ST-519a chỉ thêm hai hàm std (regex.escape/json.decode_lines) và test; 0 đổi VBC1/Value/ABI/engine.",
    },
    "license": "# R134 — ViScript, vòng 134 (ST-519 regex.escape + json.decode_lines + tài liệu CLI/web) — sinh bởi gen_report_json.py\n",
}

# **R135**: Sóng ST-520 tối ưu `str.slice` một lượt (không đổi API).
ROUNDS[135] = {
    "head": "615bdc3763e0274c7dbfbbd4f40bb77b8983f990",
    "build_id": "R135-viscript-2026-12-12",
    "commits": {
        "ST-520a": ["615bdc37"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-520a": "DONE 615bdc37: str.slice một lượt chars() tới end cho chỉ số không âm (tiền tố ~2x, hậu tố ~18%); nhánh âm giữ count()+chuan_hoa_chi_so; thêm 5 ca biên fixture",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps (cây sạch tại 615bdc37) và psvn (smoke 126/126, 0 fail; git pull --ff-only sạch).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 (seed 3523158054, 130,3 s) trên cây có bản vá str.slice; không đổi VBC1/Value/ABI.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "test/std 78 ca (str_slice thêm 5 ca biên: 0/i64::MAX, 2/i64::MAX, i64::MAX/i64::MAX, 2/2, Unicode 3/99); stdlib_it 345 passed; smoke 126/126.",
    },
    "perf": {
        "baseline": "Debug, 2000 lần trên chuỗi 1M 'a': tiền tố (0,10) 137–141 ms; hậu tố (999990,1000000) 23,1–23,4 s.",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; stdlib_it 345; smoke 126/126.",
        "windows_gate": "PASS: psvn gate --fast tại 615bdc37; smoke 126/126.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Sau vá: tiền tố 71–72 ms (~2x); hậu tố 19,2 s (~18%); SubQ đo độc lập hậu tố 10,86→6,18 ms (~43%). 0 đổi VBC1/Value/ABI/API.",
    },
    "license": "# R135 — ViScript, vòng 135 (ST-520 tối ưu str.slice một lượt chars()) — sinh bởi gen_report_json.py\n",
}

# **R136**: Sóng ST-521 đếm scalar + sổ tay phương thức + bytes.from_list.
ROUNDS[136] = {
    "head": "2e1b5e1bcca9a96f89a843f06f60190dd3bce29d",
    "build_id": "R136-viscript-2026-12-12",
    "commits": {
        "ST-521a": ["b0948798"],
        "ST-521b": ["17831a32"],
        "ST-521c": ["2e1b5e1b"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-521a": "DONE b0948798: char_count ngoài ASCII dùng chars().count() (release 51→13 ms, debug 1227→13 ms); bỏ bộ lọc byte, ASCII giữ s.len()",
        "ST-521b": "DONE 17831a32: docs/phuong-thuc-loi.md 54 phương thức lõi; vá SPEC/CHEAT/COMPAT set 10 / stream 7",
        "ST-521c": "DONE 2e1b5e1b: bytes.from_list(list[int]) -> Result[bytes, Error]; API-STD 322→323; test/std 79",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại b0948798/17831a32/2e1b5e1b và trên psvn tại 2e1b5e1b (smoke 126/126, 0 fail).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 sau ST-521a (71,4 s) và sau ST-521c (69,8 s); không đổi VBC1/Value/ABI.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "test/std 79 ca (thêm bytes_from_list); stdlib_it 345 passed; types_it stdlib_ty 62; API freeze 3/3; smoke 126/126; web 323 hàm.",
    },
    "perf": {
        "baseline": "Debug: 50M scalar ngoài ASCII 1227 ms; release 51 ms.",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast ×3; vis-diff 100k lech=0; stdlib_it 345; smoke 126/126.",
        "windows_gate": "PASS: psvn gate --fast tại 2e1b5e1b; smoke 126/126.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "char_count ngoài ASCII: release 51→13 ms (~3,9×), debug 1227→13 ms (~94×); ASCII và phương thức str.len không đổi.",
    },
    "license": "# R136 — ViScript, vòng 136 (ST-521 char_count + sổ tay phương thức + bytes.from_list) — sinh bởi gen_report_json.py\n",
}

# **R137**: Sóng ST-522 fast-path ASCII cho str.slice/char_at.
ROUNDS[137] = {
    "head": "29f14ba0a81562e25ca57adb355263e88cf0b32b",
    "build_id": "R137-viscript-2026-12-12",
    "commits": {
        "ST-522a": ["29f14ba0"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-522a": "DONE 29f14ba0: fast-path ASCII cho str.slice/char_at (tiền tố byte ASCII ⇒ cắt byte/một byte), fallback chars(); release hậu tố 1490→93 ms (~16×), worst +4,6%",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 29f14ba0; psvn PASS tại 29f14ba0 (smoke 126/126, 0 fail).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 (seed 3523158054, 68,0 s) sau ST-522a; không đổi VBC1/Value/ABI.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "test/std 79 ca (str_slice thêm 11 ca ASCII/hỗn hợp); stdlib_it 345; test char_at mới; smoke 126/126; API-STD 323 không đổi.",
    },
    "perf": {
        "baseline": "Release, 2000 vòng, chuỗi 1M 'a': hậu tố 1490 ms, tiền tố 68 ms; Vi hậu tố 746 ms; worst (ASCII + 'đ' cuối) 1493 ms.",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; stdlib_it 345; smoke 126/126.",
        "windows_gate": "PASS: psvn gate --fast tại 29f14ba0; smoke 126/126.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Sau vá: hậu tố ASCII 93 ms (~16×), tiền tố 66 ms, Vi hậu tố 772 ms (+3,5%), worst 1562 ms (+4,6%); debug hậu tố 19,0→1,82 s (~10,6×), worst +28% (chỉ debug).",
    },
    "license": "# R137 — ViScript, vòng 137 (ST-522 fast-path ASCII str.slice/char_at) — sinh bởi gen_report_json.py\n",
}

# **R138**: Sóng ST-523 4 phương thức lõi list/set.
ROUNDS[138] = {
    "head": "bf9cf7ea24f4ce9005f59c1ff81470329d8dda9e",
    "build_id": "R138-viscript-2026-12-12",
    "commits": {
        "ST-523a": ["bf9cf7ea"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-523a": "DONE bf9cf7ea: list.to_set + set.symmetric_diff/is_subset/is_superset; chặn list[fn].to_set() như literal set; METHODS 53→57, docs 58; API-STD giữ 323",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại bf9cf7ea; psvn PASS tại bf9cf7ea (smoke 126/126, 0 fail).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 (seed 3523158054, 68,3 s) sau ST-523a; không đổi VBC1/Value/ABI/API-STD.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "lang_it 608 (thêm 2 test set); LSP 34; stdlib_it 345; smoke 126/126; methods 57/58 docs.",
    },
    "perf": {
        "baseline": "Không đổi engine/VM; chỉ thêm method lõi.",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; lang_it 608; LSP 34; smoke 126/126.",
        "windows_gate": "PASS: psvn gate --fast tại bf9cf7ea; smoke 126/126.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "0 đổi VBC1/Value/ABI; API-STD giữ 323/26 module; METHODS 53→57.",
    },
    "license": "# R138 — ViScript, vòng 138 (ST-523 list.to_set + set.symmetric_diff/is_subset/is_superset) — sinh bởi gen_report_json.py\n",
}

# **R139**: Sóng ST-524 vá #239/#240 literal int cho float/float?.
ROUNDS[139] = {
    "head": "09d84f781c0c7e0da08e9223600f32ec0cfa953e",
    "build_id": "R139-viscript-2026-12-12",
    "commits": {
        "ST-524a": ["09d84f78"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-524a": "DONE 09d84f78: #239/#240 — literal int âm vào float, literal int vào float? (một lớp Opt); tyck is_int_lit + coerce Opt(Float); lowering phát Float thật, auto-lift Some; lật test plain-opt, thêm ca chối biến int/int?/float??",
    },
    "blocked_q": {},
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 09d84f78; psvn hoãn theo VD-618 (chỉ chạy ở Pha Phát hành).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 (seed 3523158054, 67,9 s) sau ST-524a; không đổi VBC1/Value/ABI.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "lang_it 609 (thêm intfloat_neg_literal, lật plain-opt + ca chối); SO-NO 250 = 9 mở / 236 đóng; smoke 126/126.",
    },
    "perf": {
        "baseline": "Không đổi engine/VM; chỉ tyck/lowering.",
        "host": "ps (Linux x86_64) + psvn (Windows x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; lang_it 609; smoke 126/126.",
        "windows_gate": "—: psvn hoãn theo VD-618 (không sửa mã đặc thù Windows).",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "0 đổi VBC1/Value/ABI/API; #239/#240 đóng; json.encode xác nhận -1.0/1.0 (không Int trá hình).",
    },
    "license": "# R139 — ViScript, vòng 139 (ST-524 vá #239/#240 literal int cho float/float?) — sinh bởi gen_report_json.py\n",
}

# **R140**: Sóng ST-525 (3 hàm math/bytes) + ST-526a (?. Unknown) + ST-527a (dọn Value::Dyn).
ROUNDS[140] = {
    "head": "aa57d7b8922d570dfce02b365e6784ef6a125692",
    "build_id": "R140-viscript-2026-12-12",
    "commits": {
        "ST-525a": ["8b5dff32"],
        "ST-526a": ["65465cc1"],
        "ST-527a": ["aa57d7b8"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-525": "DONE: Sóng ST-525, API-STD 323→326, vẫn 26 module; R140",
        "ST-525a": "DONE 8b5dff32: math.signum/is_finite + bytes.from_hex; signum giữ ±0, hex lỗi theo vị trí byte, parser dùng chung crypto; test/std 80",
        "ST-525b": "DONE: R140 gộp ST-525/526a/527a; report-check PASS, QUEUE 1056",
        "ST-526": "DONE: phần ?. đóng #248; phần leak Bin chuyển #251",
        "ST-526a": "DONE 65465cc1: base Unknown của ?. trả Opt[Unknown], hết VS0412/VS0403 oan; lang_it 609; diff 100k lech=0",
        "ST-526b": "BLOCKED: chuyển nợ #251 — cần thiết kế contextual typing cho lambda; thử lan Unknown qua Bin làm đỏ filter/VD-205",
        "ST-527": "DONE: xoá biểu diễn chết Value::Dyn/VisDyn, đóng #241",
        "ST-527a": "DONE aa57d7b8: xoá variant/struct + 8 nhánh đọc, thay 2 gc_test bằng Record/chan; Value 32 B/ABI/cache không đổi; gate PASS, diff 100k lech=0",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — leak Bin với operand Unknown cần contextual typing cho lambda/đối số generic; thử lan Unknown ở toan_tu.rs làm đỏ filter/VD-205 nên đã revert.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại aa57d7b8; psvn hoãn theo VD-618 (chỉ chạy ở Pha Phát hành).",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 sau từng lát ST-525a/526a/527a (seed 3523158054; lần cuối 68,6 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "lang_it 609; stdlib_it 347; vis-core 102; vis-runtime 363; dyn_v20 30; smoke 126/126; test/std 80; SO-NO 251 = 8 mở / 238 đóng.",
    },
    "perf": {
        "baseline": "Không đổi engine/VM; ST-525 thêm 3 hàm std, ST-526a/527a chỉ tyck/dọn biểu diễn.",
        "host": "ps (Linux x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; smoke 126/126.",
        "windows_gate": "—: psvn hoãn theo VD-618 (không sửa mã đặc thù Windows).",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "0 đổi VBC1/Value 32 B/ABI/API-CODES; API-STD 326; METHODS 57; #241 đóng, #248 đóng phần ?., #251 mở.",
    },
    "license": "# R140 — ViScript, vòng 140 (ST-525 + ST-526a + ST-527a) — sinh bởi gen_report_json.py\n",
}

# **R141**: Sóng ST-528 (5 hàm math/json/str).
ROUNDS[141] = {
    "head": "529ed61e87507bedbe74e054d9653aa673893c10",
    "build_id": "R141-viscript-2026-12-12",
    "commits": {
        "ST-528a": ["529ed61e"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-528": "DONE: Sóng ST-528, API-STD 326→331, vẫn 26 module; R141",
        "ST-528a": "DONE 529ed61e: math.atan/cbrt/tanh + json.encode_lines + str.is_alphabetic; stdlib_it 350; api freeze 331; gate PASS; diff 100k lech=0",
        "ST-528b": "DONE: R141 + ROADMAP/STATE/ACTIVE; report-check PASS 1059 hàng QUEUE",
        "ST-526b": "BLOCKED: chuyển nợ #251 — cần contextual typing cho lambda; xem R140",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — leak Bin với operand Unknown cần contextual typing cho lambda/đối số generic; thử lan Unknown ở toan_tu.rs làm đỏ filter/VD-205 nên đã revert.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 529ed61e; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 sau ST-528a (seed 3523158054, 67,7 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "stdlib_it 350 (thêm 3 test); api freeze 331; test/std 80; smoke 126/126; SO-NO 251 = 8 mở / 238 đóng.",
    },
    "perf": {
        "baseline": "Không đổi engine/VM; thêm 5 hàm std thuần.",
        "host": "ps (Linux x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; smoke 126/126.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "0 đổi VBC1/Value 32 B/ABI/API-CODES; API-STD 331; METHODS 57; không mở nợ mới.",
    },
    "license": "# R141 — ViScript, vòng 141 (ST-528: 5 hàm math/json/str) — sinh bởi gen_report_json.py\n",
}

# **R142**: Sóng ST-529 P0 (chặn trùng method generic khác trait).
ROUNDS[142] = {
    "head": "400d7a6513118f21020ffe9ce024a986bf616df8",
    "build_id": "R142-viscript-2026-12-12",
    "commits": {
        "ST-529a": ["400d7a65"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-529": "DONE: P0 chặn c3 `Hop[T]`/`Hop[int]` bằng VS0302; #235/#225 giữ mở; R142",
        "ST-529a": "DONE 400d7a65: lower_fn ưu tiên full Type + fallback ten_kieu; điểm B bỏ (mac||der); lang_it 611; gate PASS; diff 100k lech=0",
        "ST-529b": "DONE: R142 + ROADMAP/STATE/ACTIVE; report-check PASS 1062 hàng QUEUE",
        "ST-526b": "BLOCKED: chuyển nợ #251 — cần contextual typing cho lambda; xem R140",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — leak Bin với operand Unknown cần contextual typing cho lambda/đối số generic; thử lan Unknown ở toan_tu.rs làm đỏ filter/VD-205 nên đã revert.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 400d7a65; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 sau ST-529a (seed 3523158054, 68,0 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 577,
        "note": "lang_it 611 (thêm 2 ca generic trait); stdlib_it 350; test/std 80; smoke 126/126; SO-NO 251 = 8 mở / 238 đóng.",
    },
    "perf": {
        "baseline": "Không đổi engine/VM; chỉ lower/trait_impl.",
        "host": "ps (Linux x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; smoke 126/126.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "0 đổi VBC1/Value 32 B/ABI/API-STD; #235/#225 giữ mở; không mở nợ mới.",
    },
    "license": "# R142 — ViScript, vòng 142 (ST-529a: chặn trùng method generic khác trait) — sinh bởi gen_report_json.py\n",
}
# **R143**: Sóng ST-531 (#245 R6) + ST-530 (#251 contextual typing + Unknown).
ROUNDS[143] = {
    "head": "93e31262687ab4d0e42143bef4cc7bb20d7ede1c",
    "build_id": "R143-viscript-2026-12-12",
    "commits": {
        "ST-531a": ["af94ee49"],
        "ST-530a": ["93e31262"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-531": "DONE: R6 tuple/list trên subject `{error}` hết `VS0412` kép; annot `let … else` = payload",
        "ST-531a": "DONE af94ee49: `pat/gan.rs` trong = trong_cau_truc || !subj.is_error(); 12 test st531_r6; lang_it 620; gate PASS; diff 100k lech=0",
        "ST-531b": "DONE: R143 gộp ST-531+ST-530; report-check 1068 hàng QUEUE",
        "ST-530": "DONE: contextual typing lambda HOF + lan Unknown qua toán tử; đóng #251",
        "ST-530a": "DONE 93e31262: muc_tieu_lambda + toan_tu/kieu_nut(Bin); 8 test st530_lambda_ctx; lang_it 631; gate PASS; diff 100k lech=0",
        "ST-530b": "DONE: R143; report-check 1068 hàng QUEUE",
        "ST-526b": "BLOCKED: chuyển nợ #251 — đã đóng ở ST-530a; giữ dòng lịch sử BLOCKED",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a (contextual typing + lan Unknown); dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 93e31262; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 sau ST-530a (seed 3523158054, 67,6 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 579,
        "note": "lang_it 631 (+20: 12 st531_r6, 8 st530_lambda_ctx); stdlib_it 350; test/std 80; smoke 126/126; SO-NO 251 = 6 mở / 240 đóng.",
    },
    "perf": {
        "baseline": "Không đổi engine/VM; chỉ tyck/pat.",
        "host": "ps (Linux x86_64)",
        "linux_gate": "PASS: gate --fast; vis-diff 100k lech=0; smoke 126/126.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "0 đổi VBC1/Value 32 B/ABI/API-STD; đóng #245/#251; #237/#250 chờ recon.",
    },
    "license": "# R143 — ViScript, vòng 143 (ST-531 #245 R6 + ST-530 #251) — sinh bởi gen_report_json.py\n",
}
# **R146**: list.first/last + map.get; F2 read fusion; vi-du net/fs/sqlite; i18n chốt.
ROUNDS[146] = {
    "head": "b6c673c1",
    "build_id": "R146-viscript-2026-12-12",
    "commits": {
        "ST-553a": ["7c18969b"],
        "ST-550a": ["027fe01c"],
        "ST-551a": ["1bf2a847"],
        "ST-552": ["b6c673c1"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-553": "DONE: API-STD 337→340 (list.first/last + map.get); docs/web đồng bộ",
        "ST-553a": "DONE 7c18969b: 2 test st553_common; stdlib_it 353; types_it 221; gate PASS; diff 100k lech=0",
        "ST-550": "DONE: F2 FastOp AddListIndexToSlot; listbench ×20 135→55 ms (F1→F2), canonical 6→2 ms",
        "ST-550a": "DONE 027fe01c: 4 unit test; control 0%; gate PASS; diff 100k lech=0",
        "ST-551": "DONE: 4 ví dụ net/http/fs/sqlite + mock python; smoke 132/132",
        "ST-551a": "DONE 1bf2a847: mang-echo/tep-walk/sqlite-giao-dich chạy hai engine; http-get chạy tay với mock",
        "ST-552": "DONE b6c673c1: i18n phase 1 đã có (57×3 + explain --lang); không mở VIS_LANG",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 027fe01c và 1bf2a847; check PASS; smoke 132/132; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 cho ST-553 (72,6 s) và ST-550 (73,0 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 590,
        "note": "lang_it 649; stdlib_it 353; types_it 221; smoke 132/132; doc-python-smoke 25/25; SO-NO 252 = 6 mở / 241 đóng.",
    },
    "perf": {
        "baseline": "listbench VM ×20: pre-F1 260 ms, F1 135 ms, F2 54 ms; canonical 13→2 ms.",
        "host": "ps (Linux x86_64), release, taskset -c 2, median 7",
        "linux_gate": "PASS: F2 on F1 −59,3%; pre-F1→F2 −79,2%; control writebench/mapbench/sieve/fib_rec/stream_pipeline 0,0%.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Hai FastOp F1+F2 chỉ trong RAM, VBC1=2; API 340.",
    },
    "license": "# R146 — ViScript, vòng 146 (list/map + F2 fusion + ví dụ + i18n chốt) — sinh bởi gen_report_json.py\n",
}
# **R150**: API vòng 3 (7 hàm) + F10 IterNext;StoreLocal + ví dụ/docs.
ROUNDS[150] = {
    "head": "6ed5ed99",
    "build_id": "R150-viscript-2026-12-12",
    "commits": {
        "ST-575a": ["28124789"],
        "ST-579a": ["ac4ad021"],
        "ST-580a": ["d84b30fb"],
        "ST-582a": ["943d6510"],
        "ST-583a": ["6ed5ed99"],
"ST-585": [], "ST-585a": [],
        "ST-590": [], "ST-593": [], "ST-591": [],
"ST-592": [], "ST-595": [],
        "ST-595a": [],
"ST-594": [], "ST-594a": [],
"ST-596": [], "ST-596a": [],
"ST-597": [], "ST-597a": [],
"ST-598": [], "ST-599": [], "ST-599a": [],
"ST-600": [], "ST-600a": [],
"ST-601": [], "ST-601a": [],
"ST-602": [], "ST-602a": [],
"ST-603": [],
        "ST-603a": [],
"ST-604": [],
        "ST-604a": [],
"ST-605": [],
        "ST-605a": [],
"ST-606": [],
        "ST-606a": [],
"ST-607": [],
        "ST-607a": [],
"ST-608": [],
        "ST-608a": [],
"ST-609": [],
        "ST-609a": [],
"ST-610": [],
        "ST-610a": [],
        "ST-611": [], "ST-612": [], "ST-613": [],
        "ST-615": [], "ST-616": [], "ST-617": [],
        "ST-618": [], "ST-619": [], "ST-620": [],
        "ST-621": [], "ST-622": [], "ST-623": [],
        "ST-624": [], "ST-625": [], "ST-626": [],
        "ST-627": [], "ST-628": [], "ST-629": [],
        "ST-630": [], "ST-631": [], "ST-632": [],
        "ST-633": [], "ST-634": [], "ST-635": [],
        "ST-636": [], "ST-639": [], "ST-637": [],
        "ST-638": [], "ST-642": [], "ST-640": [],
        "ST-641": [], "ST-645": [], "ST-643": [],
        "ST-644": [], "ST-646": [], "ST-647": [],
        "ST-648": [], "ST-649": [], "ST-650": [],
        "ST-651": [], "ST-652": [], "ST-653": [],
        "ST-654": [], "ST-655": [], "ST-656": [],
        "ST-657": [], "ST-658": [], "ST-586": [],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-575": "DONE: API 359→366 (parse_int_or/sum_by/insert + 4 math int); F10 IterNext;StoreLocal; opt-bench 8→7 ms (−12,5%; wall −11,8%)",
        "ST-575a": "DONE 28124789: 4 ca parity + 2 unit F10; gate PASS, smoke 160/160, diff 100k lech=0",
        "ST-579": "DONE: API 366→371 (json.get_path_* + str.parse_float_or); 2 ca parity",
        "ST-579a": "DONE ac4ad021: stdlib_it 371; gate PASS, smoke 160/160, diff 100k lech=0",
        "ST-580": "DONE: API 371→376 (json.pointer_* + str.parse_bool_or); 2 ca parity",
        "ST-582": "DONE: F11 mapbench −5,2% wall; 0 hồi quy; NO-GO FibLike",
        "ST-583": "DONE: API 376→381 (fs.write_lines/csv.column_index/regex.group/sqlite.as_int/list.take_last)",
        "ST-583a": "DONE 6ed5ed99: 3 ca parity, host_parity 89; gate PASS, smoke 160/160, diff 100k lech=0",
        "ST-585": "DONE: API 381→386 (list.drop_last/split_at/repeat + sqlite.as_str/as_float); 3 ca parity; stdlib_it 380, host_parity 91; gate PASS, diff 100k lech=0",
        "ST-585a": "DONE: fake cargo vis-up 1.100.1 + dọn quota /tmp; net_update PASS 0,17 s; gate --fast PASS",
        "ST-590": "DONE: parse_type báo VS0201 kèm gợi ý khi gặp kiểu hợp A | B; 2 ca st590; lang_it 651; gate PASS, diff 100k lech=0",
        "ST-593": "DONE: vá phòng thủ #235 — tra sym theo chiều trait ở lower_fn/chuan_bi_impl; 3 ca st593, types_it 224; gate PASS, diff 100k lech=0",
        "ST-591": "DONE: giữ generic_scope suốt thân hàm/method; let y:T và Hop[T] trong generic chạy; lang_it 655; gate PASS, diff 100k lech=0",
        "ST-592": "DONE: path() gọi như hàm ⇒ VS0301 sớm; VS0101 kèm gợi ý JSON (không đụng catalog); lang_it 659; gate PASS, diff 100k lech=0",
        "ST-595": "DONE: audit tài liệu Iceman+Muse; 3 lỗi cheat-sheet + SPEC 350 hàm",
        "ST-595a": "DONE: docs/han-che-ngon-ngu.md 10 mục; doc-smoke 33 khối OK, docs-check 230 liên kết",
        "ST-594": "DONE: audit API vòng 8 Iceman+Muse; chốt 5 hàm, loại list.get_or/http.get_json/json.set_path",
        "ST-594a": "DONE: json.get_path_list/map + csv.column + fs.copy_all + sqlite.row_maps; API 391; stdlib_it 385; host_parity 93; gate PASS",
        "ST-596": "DONE: audit #249b Iceman+Muse; GO helper truong_typeref",
        "ST-596a": "DONE: Hop[T]/Pair[B,A]/o?.v chạy; sai kiểu VS0412; 5 ca st596; lang_it 664; gate PASS",
        "ST-597": "DONE: audit+thiết kế json.set_path Iceman+Muse; A0 chốt v1 chỉ Obj, idx==len Err",
        "ST-597a": "DONE: json.set_path; API 392; st597 parity; stdlib_it 386; gate PASS, diff 100k lech=0",
        "ST-598": "DONE: hoãn http.get_json (async parity); NO-GO io.prompt + list.sort_by_float",
        "ST-599": "DONE: audit method TypeRef Iceman+Muse; gốc hop_nhat",
        "ST-599a": "DONE: hop_nhat nhận TypeRef; method/chuỗi generic chạy; 5 ca st599; lang_it 669; gate PASS",
        "ST-600": "DONE: audit remove_path Iceman+Muse; chốt strict, Arr dịch trái",
        "ST-600a": "DONE: json.remove_path; API 393; st600 parity; stdlib_it 387; gate PASS",
        "ST-601": "DONE: audit http.get_json; GO composition trên http.get cả hai",
        "ST-601a": "DONE: http.get_json; API 394; net_pkg_it 174; host_parity 94; gate PASS",
        "ST-602": "DONE: rà docs/vi-du API mới (Iceman+Muse)",
        "ST-602a": "DONE: vi-du csv/fs-copy-all + recipe io + bảng module + row_maps thật; smoke 168; doc-smoke 40",
        "ST-603": "DONE: audit pointer set/remove Iceman+Muse; `-` = Err",
        "ST-603a": "DONE: json.set/remove_pointer; API 396; st603 parity; stdlib_it 388; gate PASS",
        "ST-604": "DONE: audit chẩn đoán map.a / if x =; 2 mục GO",
        "ST-604a": "DONE: gợi ý [\"a\"] + ==; types_it 225; syntax_it 78; gate PASS",
        "ST-605": "DONE: audit trang JSON Iceman+Muse; A0 chọn docs/xu-ly-json.md",
        "ST-605a": "DONE: docs/xu-ly-json.md + vi-du json-duong-dan; doc-smoke 46; smoke 172",
        "ST-606": "DONE: audit F13; Muse call_1, Iceman JSON 0.5-2%; A0 A/B chọn call_1",
        "ST-606a": "DONE: 9 HOF sang call_1; map -50%, filter -42%; stdlib_it 390; gate PASS",
        "ST-607": "DONE: audit csv.records Iceman+Muse; nguyên văn + last-wins",
        "ST-607a": "DONE: csv.records; API 397; st607 parity; stdlib_it 391; gate PASS",
        "ST-608": "DONE: audit get_json_timeout Iceman+Muse; GO cả hai",
        "ST-608a": "DONE: http.get_json_timeout; API 398; net_pkg_it 175; host_parity 95",
        "ST-609": "DONE: audit csv.encode_records; GO cả hai; tên encode_records",
        "ST-609a": "DONE: csv.encode_records; API 399; st609 parity; stdlib_it 392; gate PASS",
        "ST-610": "DONE: audit sổ tay 58 phương thức; 58 khớp mã, 6 câu chữ",
        "ST-610a": "DONE: sửa sổ tay (sugar/set order/split rỗng/?.); doc-smoke 50",
        "ST-611": "DONE: sửa khoá Obj derives Json; get_path/set_path/from_json chạy; lang_it 671; gate PASS",
        "ST-612": "DONE: gợi ý VS0414 str+int (f-string/str(x)); lang_it 672; gate PASS",
        "ST-613": "DONE: fast-op nối chuỗi biến s=s+t; VM 3375->5 ms; lang_it 676; gate PASS",
        "ST-615": "DONE: banner SQLite theo --sqlite-debug; sqlite_it 107/107; gate PASS",
        "ST-616": "DONE: for khong duyet duoc bao tinh VS0412; lang_it 679; gate PASS",
        "ST-617": "DONE: trang docs/xu-ly-csv.md; smoke 58, docs 246/61",
        "ST-618": "DONE: trang docs/xu-ly-thoi-gian.md; smoke 63, docs 249/62",
        "ST-619": "DONE: trang docs/xu-ly-chuoi.md; smoke 69, docs 252/63",
        "ST-620": "DONE: trang docs/xu-ly-loi.md; smoke 79, docs 258/65",
        "ST-621": "DONE: trang docs/xu-ly-tep.md; smoke 79, docs 258/65",
        "ST-622": "DONE: goi y s[i] dung .chars/.char_at/.slice; lang_it 680; gate PASS",
        "ST-623": "DONE: assert sai kieu bi tu choi tinh; lang_it 681; gate PASS",
        "ST-624": "DONE: range khong int bao VS0416; lang_it 682; gate PASS",
        "ST-625": "DONE: toan tu cung kieu khong ho tro bao ro kieu; lang_it 683; gate PASS",
        "ST-626": "DONE: goi y !x->not, else if->elif; lang_it 684; gate PASS",
        "ST-627": "DONE: trang docs/xu-ly-http.md + mock; smoke 89, docs 266/67",
        "ST-628": "DONE: trang docs/xu-ly-sqlite.md; smoke 89, docs 266/67",
        "ST-629": "DONE: goi y println/null/range; lang_it 685; gate PASS",
        "ST-630": "DONE: goi y import/def/class/f-string; lang_it 686; gate PASS",
        "ST-631": "DONE: explain --lang all vi/en/ja; cli_it xanh; gate PASS",
        "ST-632": "DONE: goi y C/JS/Python (colon, and/or, ;, //, elif, let mut, void); lang_it 687",
        "ST-633": "DONE: trang docs/xu-ly-regex.md; smoke 94, docs 269/68",
        "ST-634": "DONE: goi y tyck Option/arity/match; lang_it 692; gate PASS",
        "ST-635": "DONE: trang docs/xu-ly-rand-va-bam.md; smoke 106, docs 277/70",
        "ST-636": "DONE: trang docs/xu-ly-cli-va-moi-truong.md; smoke 106, docs 277/70",
        "ST-639": "DONE: goi y x++/x--; lang_it 693; gate PASS",
        "ST-637": "DONE: trang docs/xu-ly-danh-sach.md; smoke 118, docs 283/72",
        "ST-638": "DONE: trang docs/xu-ly-so-va-tien.md; smoke 118, docs 283/72",
        "ST-642": "DONE: goi y String/Int/Float/Bool -> str/int/float/bool; lang_it 694",
        "ST-640": "DONE: trang docs/xu-ly-kieu-va-match.md; smoke 127, docs 289/74",
        "ST-641": "DONE: trang docs/xu-ly-du-an.md; smoke 127, docs 289/74",
        "ST-645": "DONE: goi y sorted/sum/min/max/zip/enumerate; lang_it 695",
        "ST-643": "DONE: trang docs/xu-ly-trait.md; smoke 139, docs 294/76",
        "ST-644": "DONE: trang docs/xu-ly-bat-dong-bo.md; smoke 139, docs 294/76",
        "ST-646": "DONE: goi y switch/try/throw/lambda/True/nil; lang_it 696",
        "ST-647": "DONE: trang docs/xu-ly-cau-hinh.md; smoke 149, docs 302/78",
        "ST-648": "DONE: trang docs/xu-ly-url-va-tcp.md; smoke 149, docs 302/78",
        "ST-649": "DONE: goi y dict/Dict/Map/List/array/Set; lang_it 697",
        "ST-650": "DONE: trang docs/xu-ly-hieu-nang.md; smoke 157, docs 308/80",
        "ST-651": "DONE: trang docs/xu-ly-kiem-thu.md; smoke 157, docs 308/80",
        "ST-652": "DONE: goi y method Python/JS list/map; lang_it 698",
        "ST-653": "DONE: trang docs/xu-ly-ham.md; smoke 165, docs 311/81",
        "ST-654": "DONE: goi y method chuoi Python/Java/JS + set contains; lang_it 696",
        "ST-655": "DONE: bo sung literal Duration vao trang thoi gian; smoke 172, docs 317/82",
        "ST-656": "DONE: trang docs/xu-ly-unicode.md; smoke 172, docs 317/82",
        "ST-657": "DONE: goi y thuoc tinh length/size/keys/first/last; lang_it 697",
        "ST-658": "DONE: trang docs/xu-ly-vong-lap.md; smoke 178, docs 322/83",
        "ST-659": "DONE: goi y in/is/mau tuple khi parse; lang_it 699",
        "ST-660": "DONE: trang docs/xu-ly-map-va-set.md; smoke 190, docs 334/85",
        "ST-661": "DONE: trang docs/xu-ly-bien-doi-day.md; smoke 190, docs 334/85",
        "ST-662": "DONE: trang docs/xu-ly-bytes-va-ma-hoa.md; smoke 201, docs 349/87",
        "ST-663": "DONE: trang docs/xu-ly-generic.md; smoke 201, docs 349/87",
        "ST-666": "DONE: goi y get(k, mac_dinh) map/list; lang_it 700",
        "ST-664": "DONE: trang docs/xu-ly-bao-mat.md; smoke 211, docs 361/89",
        "ST-665": "DONE: trang docs/xu-ly-du-lieu-lon.md; smoke 211, docs 361/89",
        "ST-669": "DONE: goi y replace_n/splitn/find(slice); lang_it 701",
        "ST-667": "DONE: trang docs/xu-ly-tu-python.md; smoke 222, docs 374/91",
        "ST-668": "DONE: trang docs/xu-ly-cheat-sheet.md; smoke 222, docs 374/91",
        "ST-670": "DONE: trang docs/xu-ly-tu-javascript.md; smoke 234, docs 393/93",
        "ST-671": "DONE: trang docs/xu-ly-tu-rust.md; smoke 234, docs 393/93",
        "ST-672": "DONE: trang docs/xu-ly-lo-trinh.md; smoke 235, docs 449/95",
        "ST-673": "DONE: trang docs/xu-ly-du-an-mau.md; smoke 235, docs 449/95",
        "ST-674": "DONE: trang docs/xu-ly-loi-thuong-gap.md; smoke 250, docs 466/97",
        "ST-675": "DONE: trang docs/xu-ly-cong-thuc.md; smoke 250, docs 466/97",
        "ST-676": "DONE: min_by/max_by nhan khoa float/cmp_value; 1 test parity",
        "ST-677": "DONE: sort_by nhan khoa float; 1 test parity; gate PASS, diff lech=0",
        "ST-678": "DONE: trang docs/xu-ly-tu-java.md; 6 khoi parity; docs 256/477",
        "ST-679": "DONE: sua xu-ly-so-va-tien theo do that; docs 256/477",
        "ST-680": "DONE: VIS_LANG mac dinh cho vis explain; test cli_it; gate PASS",
        "ST-681": "DONE: sua lambda x => ... tra () tren frame driver; 1 test parity",
        "ST-682": "DONE: sum_by/group_by choi khoa sai tai check; 3 test",
        "ST-683": "DONE: trang docs/xu-ly-tu-go.md; 5 khoi parity; docs 261/487",
        "ST-684": "DONE: sua bang phuong thuc loi theo audit; docs 261/487",
        "ST-685": "DONE: goi y list[int]/float; 2 test; gate PASS, diff lech=0",
        "ST-686": "DONE: goi y truthiness if xs / if not xs; test tyck_v2; gate PASS",
        "ST-687": "DONE: goi y // % float; 1 test; gate PASS, diff lech=0",
        "ST-688": "DONE: trang docs/xu-ly-tu-c.md; 5 khoi parity; docs 266/496",
        "ST-689": "DONE: audit check xanh nhung trap; P1+P2 -> ST-690",
        "ST-690": "DONE: chan som 8 FnBool + khoa sort/min/max + arity map; 4 test",
        "ST-691": "DONE: goi y thuoc tinh Java/JS; 1 test; gate PASS, diff lech=0",
        "ST-692": "DONE: trang docs/xu-ly-tu-kotlin.md; 6 khoi parity; docs 273/506",
        "ST-693": "DONE: sua bang loi theo audit; docs 273/506",
        "ST-694": "DONE: FAQ size; byte nguyen, khong tich luy sai so; docs 273/506",
        "ST-695": "DONE: docs/faq.md 10 cau; sua s.len la scalar; docs 278/526",
        "ST-696": "DONE: docs/xu-ly-tu-csharp.md 7 muc, 6 khoi parity; docs 284/537",
        "ST-697": "DONE: list.flat_map method; 2 test parity; gate PASS, diff lech=0",
        "ST-698": "DONE: docs/xu-ly-tu-swift.md 7 muc, 6 khoi parity; docs 290/547",
        "ST-699": "DONE: do lai 11 bai runs=5 taskset; VM thang Python runtime 5/11, wall 11/11",
        "ST-700": "DONE: list/stream filter_map T->U?; 4 test parity/luoi; docs 61 phuong thuc; gate PASS, diff lech=0",
        "ST-702": "DONE: std.hash.crc32 IEEE; API-STD 400/27; vector Python zlib; gate PASS, diff lech=0", "ST-703": "DONE: goi y bytes.from_str/from_list; 1 test; gate PASS",
        "ST-704": "DONE: vis watch polling+debounce, once; 3 unit + 3 E2E; gate PASS, diff lech=0",
        "ST-705": "DONE: map.entries list[tuple[K,V]] thứ tự chèn; 4 test; docs 62 method; gate PASS, diff lech=0",
        "ST-706": "DONE: map.from_entries list[tuple[K,V]]→map last-wins O(n); hop_nhat tuple tham số; API 401; 2 test; gate PASS, diff lech=0",
        "ST-707": "DONE: items→entries, to_map→from_entries; hard_link snapshot; soak strict; 3×15 pass; gate PASS, diff lech=0",
        "ST-708": "DONE: vis watch chặn thư mục với check/run; test vẫn nhận; 4 E2E; gate PASS, diff lech=0",
        "ST-709": "DONE: benchmark map_build 12 bài; from_entries vs dict vs HashMap; self-test 12/12; vm 2ms",
        "ST-710": "DONE: vis repl :doc + ten_ty dùng chung; 5 PTY + api_dong_bang 3; gate PASS, diff lech=0",
        "ST-711": "DONE: vis bundle + .visb (VISB v1 nguồn); 5 unit + 6 E2E; gate PASS, diff lech=0",
        "ST-712": "DONE: bundle --verify/--list; 8 E2E; gate PASS, diff lech=0",
        "ST-586": "NO-GO: F12 borrow trim thử 2 unit xanh nhưng wall 100 mẫu −3,3%, fib_iter +3,2% ⇒ hoàn nguyên",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps; smoke 160/160; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0: 73,5 s (F10).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 590,
        "note": "st575 4 ca; st579 2 ca; 2 unit fast_iter_next; lang_it 649; stdlib_it 377; types_it 221; smoke 160/160; doc-python 25/25; API-STD 381.",
    },
    "perf": {
        "baseline": "opt-bench 8→7 ms (wall 10,15→8,95); fib_iter 2M 44,6→45,0 ms; fib_rec 20 ms; map_lookup 8 ms.",
        "host": "ps (Linux x86_64), release, taskset -c 2",
        "linux_gate": "PASS: F10 −12,5% (wall −11,8%); fib_iter 2M +1,0% wall; fib_rec/map_lookup/mapbench/trim 0,0%.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Không đổi VBC1; API 381.",
    },
    "license": "# R150 — ViScript, vòng 150 (API vòng 3 + F10 + docs) — sinh bởi gen_report_json.py\n",
}
# **R149**: API vòng 2 + get_str map + ví dụ mới.
ROUNDS[149] = {
    "head": "38bc2e1f",
    "build_id": "R149-viscript-2026-12-12",
    "commits": {
        "ST-561g": ["cfe70dd7"],
        "ST-568a": ["1c014858"],
        "ST-567a": ["69e1efcf"],
        "ST-569a": ["38bc2e1f"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-561g": "DONE cfe70dd7: ví dụ time.format/list.stdev/fs.modified; smoke 144/144",
        "ST-567": "DONE: API 351→356 (list.count/take_while/drop_while + str.remove_prefix/suffix); 2 ca parity",
        "ST-567a": "DONE 69e1efcf: gate PASS, smoke 144/144, diff 100k lech=0",
        "ST-568": "DONE: F6/F7 dùng VisMap::get_str; map_lookup 10→8 ms (−20%), opt-bench 9→8 ms (−11,1%)",
        "ST-568a": "DONE 1c014858: 0 hồi quy; gate PASS, diff 100k lech=0",
        "ST-569": "DONE: API 359 (min_by/max_by/remove_at); hoà giữ đầu, remove_at trap biên",
        "ST-569a": "DONE 38bc2e1f: 2 ca parity + trap; gate PASS, smoke 144/144, diff 100k lech=0",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại ST-568/567/569; smoke 144/144; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 ×3: get_str 69,0 s; ST-567 75,4 s; ST-569 69,4 s.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 590,
        "note": "st567 2 ca; st569 2 ca; 8 unit fast_map*; smoke 144/144; doc-python 25/25; API-STD 359.",
    },
    "perf": {
        "baseline": "map_lookup 10→8 ms; opt-bench 9→8 ms; mapbench 5 ms; trim 8 ms; fib_rec 20 ms.",
        "host": "ps (Linux x86_64), release, taskset -c 2",
        "linux_gate": "PASS: get_str −20%/−11,1%; mapbench/listbench/trim/fib_iter 0%; fib_rec median 20 ms hai bên.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Không đổi VBC1; API 359.",
    },
    "license": "# R149 — ViScript, vòng 149 (API vòng 2 + get_str + ví dụ) — sinh bởi gen_report_json.py\n",
}
# **R148**: thư viện thường dùng (6+1+1+1 hàm), docs sâu, kiểm chứng R147.
ROUNDS[148] = {
    "head": "2f2164b6",
    "build_id": "R148-viscript-2026-12-12",
    "commits": {
        "ST-555b": ["4e5e58f9"],
        "ST-561a": ["0aab1cb7"],
        "ST-561b": ["a7f8f81f"],
        "ST-561c": ["fb8d5ec8"],
        "ST-561d": ["ccf14337"],
        "ST-561e": ["e8981107"],
        "ST-561f": ["0034d207"],
        "ST-560a": ["7b6126ed"],
        "ST-564a": ["5c1fb648"],
        "ST-565a": ["0cf018cd"],
        "ST-566a": ["2f2164b6"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-555b": "DONE 4e5e58f9: sửa số đếm web fs/list/map + ví dụ first/last/map.get/remove_dir",
        "ST-560": "DONE: API 342→348 (list.find/position/any/all + map.keys_sorted + str.reverse); 2 ca parity",
        "ST-560a": "DONE 7b6126ed: gate PASS, smoke 138/138, diff 100k lech=0",
        "ST-561": "DONE: web 26/40/12 + 351; don-thu-muc.vis; cookbook; doc-python 25/25, docs-check 220",
        "ST-562": "DONE: Iceman+Muse đối chiếu R147; invariant khớp; đã vá smoke 138 + QUEUE thiếu hàng",
        "ST-563": "DONE: Muse đo lại mapbench −68,8%, map_lookup −41,2%, opt-bench −47,1%; trim/fib_rec 0%",
        "ST-564": "DONE: API 349 (list.stdev); không thêm list.get vì trùng method lõi",
        "ST-564a": "DONE 5c1fb648: parity xs.get + stdev; gate PASS, smoke 138/138, diff 100k lech=0",
        "ST-565": "DONE: API 350 (time.format); 7 ca parity; host-parity 86",
        "ST-565a": "DONE 0cf018cd: gate PASS, smoke 138/138, diff 100k lech=0",
        "ST-566": "DONE: API 351 (fs.modified epoch ms, openat); parity 3 ca; host-parity 87",
        "ST-566a": "DONE 2f2164b6: gate PASS, smoke 138/138, diff 100k lech=0",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại ST-560/564/565/566; smoke 138/138; host-parity 13/13; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 ×4: ST-560 72,1 s; ST-564 69,5 s; ST-565 71,8 s; ST-566 71,4 s.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 590,
        "note": "st560 2 ca; st564/st565/st566 mỗi 1 ca; doc-python 25/25; smoke 138/138; API-STD 351 khớp registry.",
    },
    "perf": {
        "baseline": "Muse đo lại F3..F7: mapbench 16→5 ms; map_lookup 17→10 ms; opt-bench 17→9 ms; trim 8 ms; fib_rec 20 ms.",
        "host": "ps (Linux x86_64), release",
        "linux_gate": "PASS: F5 −68,8%; F6 −41,2%; F7 −47,1%; F3/F4 control 0%; fib_rec 0%.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Không đổi VBC1; API 351.",
    },
    "license": "# R148 — ViScript, vòng 148 (thư viện thường dùng + docs sâu + kiểm chứng) — sinh bởi gen_report_json.py\n",
}
# **R147**: fs.remove_dir/remove_all + F3..F7 FastOp + parity/docs.
ROUNDS[147] = {
    "head": "cb1e4b8b",
    "build_id": "R147-viscript-2026-12-12",
    "commits": {
        "ST-553b": ["9201ca5d"],
        "ST-555a": ["3cd12e9c"],
        "ST-554a": ["6b7fabb6"],
        "ST-556a": ["0e38bec7"],
        "ST-557a": ["627f4f49"],
        "ST-558a": ["ac2ebbc7"],
        "ST-559a": ["9d95d806"],
        "ST-559b": ["cb1e4b8b"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-553b": "DONE 9201ca5d: parity method first/last/get trong st553_common",
        "ST-555a": "DONE 3cd12e9c: đồng bộ 340/VD-634 + docs-check 220 liên kết",
        "ST-554a": "DONE 6b7fabb6: bitmap BMP trim_matches; trim-matches VM 22→8 ms (−63,6%); 0 hồi quy; gate PASS, diff 100k lech=0",
        "ST-556a": "DONE 0e38bec7: FastOp UnwrapOrConstInt; opt-bench 20→17 ms (−15%); 3 unit test; gate PASS, diff 100k lech=0",
        "ST-557a": "DONE 627f4f49: fs.remove_dir/remove_all API 342 + openat/mock/symlink; 2 ca interp≡VM; host-parity 85; gate PASS, diff 100k lech=0",
        "ST-558a": "DONE ac2ebbc7: FastOp gộp 10 lệnh mapbench 16→5 ms (−68,8%); 3 unit test; gate PASS, diff 100k lech=0",
        "ST-559a": "DONE 9d95d806: FastOp gộp 18 lệnh map_lookup 21→12 ms (−42,9%); 2 test; gate PASS, diff 100k lech=0",
        "ST-559b": "DONE cb1e4b8b: FastOp gộp 13 lệnh opt-bench 17→9 ms (−47,1%); 2 test; gate PASS, diff 100k lech=0",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại ST-556/557/558/559/559b; smoke 132/132; host-parity 13/13; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 ×6: F3 72,7 s, F4 71,0 s, ST-557 69,9 s, F5 69,4 s, F6 70,6 s, F7 69,0 s.",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 590,
        "note": "trim 27 ca; st557_fs_remove 2 ca; fast_* 7 ca; API-STD 342 khớp registry; SO-NO 252 = 6 mở / 241 đóng.",
    },
    "perf": {
        "baseline": "Release ps, taskset -c 2, median 7–9: mapbench 16→5 ms; map_lookup 21→12 ms; opt-bench 17→9 ms; trim-matches 22→8 ms.",
        "host": "ps (Linux x86_64), release",
        "linux_gate": "PASS: F3 −63,6%; F4 −15%; F5 −68,8%; F6 −42,9%; F7 −47,1%; các bench control 0,0%.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Bốn FastOp chỉ trong RAM, VBC1=2; API 342.",
    },
    "license": "# R147 — ViScript, vòng 147 (fs.remove_dir/remove_all + F3..F7 FastOp) — sinh bởi gen_report_json.py\n",
}
# **R145**: docs SQLite/Net/FS + ST-543 perf + ST-546/549 soundness + ST-538 VM fusion.
ROUNDS[145] = {
    "head": "29261027",
    "build_id": "R145-viscript-2026-12-12",
    "commits": {
        "ST-545": ["b851f43e"],
        "ST-547": ["b851f43e"],
        "ST-548": ["b851f43e"],
        "ST-543a": ["d270593c"],
        "ST-546a": ["209db10e"],
        "ST-549a": ["072ec820"],
        "ST-534a": ["88bc9dd1"],
        "ST-541a": ["6c25d83e"],
        "ST-538a": ["29261027"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-545": "DONE b851f43e: §4.10 SQLite + CHEAT-SHEET 11 hàm lõi + bẫy SqlValue.Null(); chạy thật interp≡VM",
        "ST-547": "DONE b851f43e: §4.11 Net/HTTP (timeout, EOF, trần 8 MiB, redirect get vs get_resp); mock chạy thật",
        "ST-548": "DONE b851f43e: mở rộng §4.4 FS/path + bảng module; cây demo-fs chạy thật interp≡VM",
        "ST-543": "DONE: fast-path HashIndex xoá-cuối; map 371→21 ms, set 353→13 ms; control ~0%",
        "ST-543a": "DONE d270593c: 2 unit test; gate PASS; diff 100k lech=0",
        "ST-543b": "DONE: R145",
        "ST-546": "DONE: generic_family chặn Box[M]→Box[dyn]",
        "ST-546a": "DONE 209db10e: 4 test st546_generic_sound; lang_it 640; gate PASS; diff 100k lech=0",
        "ST-546b": "DONE: R145",
        "ST-549": "DONE: thi công ở ST-549a; #252 đóng",
        "ST-549a": "DONE 072ec820: suy instantiation ctor generic (lồng/enum/int-float), first-wins; lang_it 649; gate PASS; diff 100k lech=0",
        "ST-534": "DONE 88bc9dd1: 4 test Tier B #250; lang_it 644",
        "ST-541": "DONE 6c25d83e: doc-python-smoke 25/25; hook vis-dev check",
        "ST-538": "DONE: F1 FastOp IncGlobalListIndexLocalConst; listbench VM −48,3% (×20), 13→6 ms canonical",
        "ST-538a": "DONE 29261027: 4 unit test; gate PASS; diff 100k lech=0; không bump VBC1",
        "ST-536b": "DONE 0ad8123d: R144",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại 29261027; check PASS (doc-python-smoke 25/25, readme 11/11); psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 cho ST-543/546/549/538 (68,0–71,7 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 586,
        "note": "lang_it 649; stdlib_it 351; types_it 221; test/std 80; smoke 126/126; doc-python-smoke 25/25; SO-NO 252 = 6 mở / 241 đóng.",
    },
    "perf": {
        "baseline": "set drain 20k map 371 ms/set 353 ms; listbench VM ×20 259 ms, canonical 13 ms.",
        "host": "ps (Linux x86_64), release, taskset -c 2, median 5–9 lần",
        "linux_gate": "PASS: map −94,3%, set −96,3%; listbench −48,3% (×20)/−53,8% canonical; control ±2%.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "Hai tối ưu độc lập: HashIndex xoá-cuối (hash drain) và FastOp fusion listbench; 0 đổi VBC1/Value 32 B/ABI.",
    },
    "license": "# R145 — ViScript, vòng 145 (docs + HashIndex + soundness generic + VM fusion) — sinh bởi gen_report_json.py\n",
}

# **R144**: ST-532 perf interp set.add/remove + ST-533 docs + ST-536 6 math.
ROUNDS[144] = {
    "head": "d0fc2d7def3cb848e9695932d7eed57a0626596f",
    "build_id": "R144-viscript-2026-12-12",
    "commits": {
        "ST-533": ["6bf1783c"],
        "ST-532a": ["59d28edd"],
        "ST-536a": ["d0fc2d7d"],
    },
    "overrides": {},
    "blocked_mode": "raw",
    "notes": {
        "ST-532": "DONE: tách ô đích set.add/remove ở interp; micro 8k 332→3 ms, set_ops 10,53→2,93 ms; VM 0 đổi",
        "ST-532a": "DONE 59d28edd: guard goi_ham.rs + 5 test st532_set_cow; lang_it 636; diff 100k lech=0",
        "ST-532b": "DONE: R144; report-check 1075 hàng QUEUE",
        "ST-533": "DONE 6bf1783c: vá signum/from_hex/NDJSON/§5; docs-check OK; check PASS",
        "ST-536": "DONE: 6 hàm math.sinh/cosh/asinh/acosh/atanh/exp2; API 331→337",
        "ST-536a": "DONE d0fc2d7d: registry append + dispatch + 20 assert; stdlib_it 351; types_it 221; check PASS; diff 100k lech=0",
        "ST-536b": "DONE: R144; report-check 1075 hàng QUEUE",
        "ST-526b": "BLOCKED: chuyển nợ #251 — đã đóng ở ST-530a; giữ dòng lịch sử BLOCKED",
    },
    "blocked_q": {
        "ST-526b": "Hoãn kỹ thuật: chuyển nợ #251 — đã đóng ở ST-530a; dòng giữ trạng thái lịch sử BLOCKED.",
    },
    "gates": {
        "fast": "PASS",
        "full": "—",
        "nightly": "—",
        "note": "Gate --fast PASS trên ps tại d0fc2d7d; check PASS sau vá docs; psvn hoãn theo VD-618.",
    },
    "sim": {
        "seeds": 0,
        "failures": 0,
        "diff_seeds": [3523158054],
        "note": "vis-diff 100000 lech=0 sau ST-532a (68,3 s) và ST-536a (68,4 s).",
    },
    "coverage": {
        "tokens": 0,
        "fixtures": 581,
        "note": "lang_it 636 (+5 st532_set_cow); stdlib_it 351 (+1 math hyperbolic); types_it 221; test/std 80; smoke 126/126; SO-NO 251 = 6 mở / 240 đóng.",
    },
    "perf": {
        "baseline": "interp set.add 8k 332 ms; add+remove 636 ms; set_ops 10,53 ms.",
        "host": "ps (Linux x86_64), release, 5 lần",
        "linux_gate": "PASS: set.add 8k 332→3 ms; set_ops 10,53→2,93 ms; gate --fast; diff 100k lech=0.",
        "windows_gate": "—: psvn hoãn theo VD-618.",
        "tags": "v0.4.0 vẫn Latest; không tag mới (PAUSED).",
        "note": "ST-532 −72% interp set_ops; ST-536 API 331→337; 0 đổi VBC1/Value 32 B/ABI.",
    },
    "license": "# R144 — ViScript, vòng 144 (ST-532 perf + ST-533 docs + ST-536 math) — sinh bởi gen_report_json.py\n",
}

def split_row(line: str) -> list[str]:
    out, cur, i = [], "", 0
    line = line.strip()
    body = line[1:] if line.startswith("|") else line
    body = body[:-1] if body.endswith("|") else body
    while i < len(body):
        if body[i] == "\\" and i + 1 < len(body) and body[i + 1] == "|":
            cur += "|"; i += 2
        elif body[i] == "|":
            out.append(cur.strip()); cur = ""; i += 1
        else:
            cur += body[i]; i += 1
    out.append(cur.strip())
    return out

from rounds_late import register as _dang_ky_muon
_dang_ky_muon(ROUNDS)

def queue_rows(head: str) -> dict[str, str]:
    text = subprocess.check_output(
        ["git", "show", f"{head}:agent/QUEUE.md"], cwd=ROOT, text=True
    )
    rows: dict[str, str] = {}
    for line in text.splitlines():
        t = line.strip()
        if t.startswith("| ST-") or t.startswith("| KT-"):
            c = split_row(t)
            if len(c) >= 6:
                rows[c[0]] = c[4].strip("`* ")
    return rows

def chuan(raw: str) -> str:
    if raw.startswith("BLOCKED"):
        return "BLOCKED"
    if raw.startswith("REVIEW"):
        return "REVIEW"
    if raw.startswith("READY"):
        return "READY"
    return "DONE"

def main() -> None:
    ap = argparse.ArgumentParser(description="Sinh JSON báo cáo vòng ViScript từ QUEUE@head")
    ap.add_argument("--round", type=int, choices=sorted(ROUNDS), required=True)
    ap.add_argument("--head", help="ghi đè head đã chốt trong ROUNDS")
    args = ap.parse_args()

    cfg = ROUNDS[args.round]
    head = args.head or cfg["head"]
    rows = queue_rows(head)
    tasks = []
    blocked = []
    for tid, raw in rows.items():
        st = cfg["overrides"].get(tid, chuan(raw))
        task = {
            "id": tid,
            "status": st,
            "commits": cfg["commits"].get(tid, []),
            "gates": ["fast"],
        }
        co_queue = st != raw
        if co_queue and tid not in cfg.get("note_truoc_queue", set()):
            task["queue"] = raw
        task["note"] = cfg["notes"].get(tid, f"QUEUE@{head[:7]}: {raw}")
        if co_queue and tid in cfg.get("note_truoc_queue", set()):
            task["queue"] = raw
        tasks.append(task)
        la_blocked = (
            raw.startswith("BLOCKED") or raw.startswith("REVIEW")
            if cfg["blocked_mode"] == "raw"
            else st in {"BLOCKED", "REVIEW"}
        )
        if la_blocked:
            blocked.append({
                "id": tid,
                "question": cfg["blocked_q"].get(
                    tid, f"QUEUE@{head[:7]} đang {raw}; xem QUEUE/ACTIVE"
                ),
            })

    data = {
        "project": "viscript",
        "round": args.round,
        "head": head,
        "build_id": cfg["build_id"].format(head7=head[:7]),
        "tasks": tasks,
        "gates": cfg["gates"],
        "sim": cfg["sim"],
        "coverage": cfg["coverage"],
        "mutants": {"measured": False, "killed": None, "alive": None},
        "perf": {"head_do": head, **cfg["perf"]},
        "blocked": blocked,
    }

    out = ROOT / f"agent/reports/R{args.round}-viscript.json"
    out.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    license = ROOT / f"agent/reports/R{args.round}-viscript.json.license"
    license.write_text(
        "# SPDX-License-Identifier: MIT OR Apache-2.0\n" + cfg["license"],
        encoding="utf-8",
    )
    print(f"R{args.round} JSON: {len(tasks)} tasks, {len(blocked)} blocked, head={head}")

if __name__ == "__main__":
    main()
