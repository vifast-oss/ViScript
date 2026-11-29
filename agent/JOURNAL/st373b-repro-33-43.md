<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-373b · repro-first nợ #33/#43 (VD-124) — **CÒN VS3**

Agent 2 (Builder) · **2026-11-29** · Sóng 62 / `VD-408` §2 · lane **journal-only**, disjoint với
`ST-373a/c/d` · worktree `/home/ps/viswt/st373b`, nhánh `plan/st373b`, HEAD `514d382a`
(`[ST-00] VD-407`, nền `main` `d05aa349`). **Không** đụng repo chính, **không** merge/push, **không**
đổi sổ (`agent/SO-NO.md`, `QUEUE.md`, `DECISIONS.md`), **không** đổi `docs/SPEC*`, **không** đổi mã.

## 1. Câu hỏi cần trả lời

`agent/SO-NO.md` §5 (Nợ chuyển VS3) hàng **33** và **43**:

| # | Lý do chuyển VS3 | Nguồn |
|---|---|---|
| 33 | VD-124: siết mặc định toàn cục là nợ VS3 | R11 §5 + R12 §5 · R23 §4 hàng 4 · VD-124 |
| 43 | VD-124: như #33; ST-130 chỉ siết mặc định khi chương trình dùng gói | R12 §5 · VD-124 |

Cần kiểm: nợ **đã xử lý/thu hẹp** hay **còn VS3**.

## 2. Nguồn sự thật đã đọc

1. [`agent/archive/journal-pre-v040/st130-siet-caps.md`](../archive/journal-pre-v040/st130-siet-caps.md):
   - §1: "Đồ thị import có ít nhất một module `pkg.*` ⇒ strict-caps bật **mặc định**"; chương trình
     **không** dùng gói giữ nguyên hành vi.
   - §8.5 (nguyên văn): "**Siết mặc định toàn cục** vẫn là **nợ VS3** — không làm (đúng VD-124)".
   - §9: nợ mới **114** (`NamePolicy::Strict` bật cho mọi tệp có `use`) và **115** (`vis test`/host suite
     chưa siết mặc định) — **không phải** #33/#43; #115 đã được `VD-133` xử lý (xem `SO-NO.md` hàng 120).
2. [`agent/reports/R12-viscript.md`](../reports/R12-viscript.md) §5:
   - mục **33**: "`--strict-caps` **đã có** (ST-81) nhưng **mặc định không cờ ⇒ không hạn chế**; muốn
     siết mặc định phải chuyển **toàn bộ** fixture/host suite sang khai `cap`";
   - mục **43**: "cờ `--strict-caps` là **opt-in**; không cờ ⇒ hành vi cũ ... — xem nợ 33";
   - §1.4 / §8(6): "**Mặc định vẫn chưa siết** (nợ 33/43)", "**quyền chưa siết mặc định**".
3. Mã hiện hành (không đổi):
   - `crates/vis-cli/src/cli/run_cmd.rs:326-335` —
     `let co_pkg = loaded.files.iter().any(|f| f.rel.starts_with("pkg/"));`
     `let siet = strict_caps || (co_pkg && !no_strict_caps);` + một dòng cảnh báo khi
     `co_pkg && --no-strict-caps`. **Đúng ST-130**: chỉ siết mặc định khi có gói, hoặc khi cờ tường minh.
     Không có nhánh nào bật `siet` cho mọi chương trình.
   - `crates/vis-loader/src/modules/nap.rs:324-326` — `trong_module = !con.is_empty() ||
     self.mod_cua_rel.len() > 1` ⇒ `NamePolicy::Strict` (đây là nợ **#143**, đã chuyển VS3 ở
     `VD-154(b)`, **không** phải #33/#43; không nhầm lẫn).
   - `crates/vis-cli/tests/net_pkg_it/siet_caps_pkg.rs` — 7 ca ST-130 vẫn nguyên vẹn; tệp test
     `crates/vis-cli/tests/cli_it/modules.rs` chỉ là test module, **không** chứa chính sách caps.

## 3. Repro-first (chạy thật, trước khi kết luận)

Dùng binary vừa build từ HEAD này (`cargo build -p vis-cli --bin vis`, cargo **1.100.0** theo
`bin/_vis-toolchain.sh`; cargo hệ thống 1.93.1 bị từ chối do `rust-version = 1.100.0`).

Log: `/home/ps/vislogs/st373b-repro-caps.log` · sha256
`31db0353631a1226cffb7c82a156e3d1622119092c343e0ccafa2672b0d4fc13`
Build log: `/home/ps/vislogs/st373b-repro-build.log` · sha256
`aebec613e8ee4872366504c6016b77c440927946e3694d57f7177fc991eac46a`

Chương trình mẫu: `use std.fs` + `fs.exists("a.txt")` với `a.txt` có trên đĩa, **không** khai `cap`.
Gói `http@1.0.0` cài từ `test/pkg/registry` cho các ca có gói.

| Ca | Điều kiện | Lệnh | exit | stdout | stderr | Ý nghĩa |
|---|---|---|---|---|---|---|
| **A** | **không pkg**, không cờ | `vis run f.vis` | **0** | `true` | rỗng | **KHÔNG siết mặc định toàn cục** — dấu hiệu quyết định |
| **B** | không pkg, `--strict-caps` | `vis run --strict-caps f.vis` | 2 | rỗng | `VS0604` + `cap[Dir]` | opt-in ST-81 vẫn hoạt động |
| **C** | **có pkg**, không cờ | `vis run f.vis` | 2 | rỗng | `VS0604` + `cap[Dir]` | ST-130 vẫn siết khi dùng gói |
| **D** | có pkg, `--no-strict-caps` | `vis run --no-strict-caps f.vis` | 0 | `true\n100\n` | đúng 1 dòng cảnh báo | đường thoát tường minh vẫn hoạt động |

Nếu VD-124 "siết mặc định toàn cục" đã làm, ca **A** phải ra `exit 2 / VS0604`. Thực tế ca A ra
`exit 0 / true` ⇒ giả thuyết "đã xử lý" bị **bác bỏ bằng thực nghiệm**.

## 4. Kết luận

**#33/#43 CÒN VS3.** Không có bằng chứng xử lý hay thu hẹp thêm:

- Hành vi hiện hành vẫn đúng thông điệp R12 §5 / `st130-siet-caps.md` §8.5: mặc định **không** siết;
  chỉ siết khi dùng gói (ST-130) hoặc khi truyền `--strict-caps` (ST-81).
- `SO-NO.md` §5 vẫn liệt kê 33 và 43 trong **21 mục chuyển VS3**; không có hàng đóng nào cho hai số
  này (đã grep toàn `agent/`).
- ST-130 **thu hẹp phạm vi đúng thiết kế VD-124** (siết khi dùng gói) nhưng **không** đóng nợ toàn cục
  (siết mặc định toàn cục). Đây là lý do #43 tồn tại riêng bên cạnh #33 — không nên gộp/gỡ nhầm.
- #114/#115/#143 là các nợ VS3 khác, đã có mã riêng trong sổ; **không** gán vào #33/#43.

## 5. Cổng & vệ sinh

- `./vis-dev gate --fast` = **PASS**, **3973 passed / 4 skipped** (khớp baseline VD-407/408),
  `GATE_RC=0`, không retry. Log `/home/ps/vislogs/st373b-gate-fast.log` · sha256
  `71b63b919127bbf291353817cab608c630648fc79cb4042c1d6661f326dee096`.
- Điều kiện chạy: `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st373b-tmp` (đĩa riêng),
  `CARGO_PROFILE_DEV_DEBUG=0`. Disk trước/sau ≈ **12 GB** (> ngưỡng dừng 5 GB). **Không** chạy `vis-diff`.
- **R8: 39/40** tệp `.rs` cấp 1 (`crates/*/tests/` + `vis-host-linux/tests/`); `crates/vis-cli/tests`
  cấp 1 = **8/15** — không thêm tệp test binary nào.
- `git status` sạch trước khi commit; chỉ thêm đúng 1 tệp journal này.

## 6. Đề xuất Agent 0 (không tự sửa sổ)

1. **Giữ #33/#43 ở VS3**, không đóng, không gộp. Builder không đụng `SO-NO.md`/`QUEUE.md`.
2. Nếu A0 muốn đóng: cần **VD riêng** cho phép bật `siet` mặc định toàn cục — hậu quả là chuyển
   **toàn bộ** fixture + 54 ca host sang khai `cap`, đo lại sem **447/22**, parity, gate và
   `vis-diff 100k lech=0`; vượt phạm vi journal-only của `ST-373b`.
3. Không nhầm với #143 (`NamePolicy::Strict` theo cây module) — mục đó đã chốt VS3 tại `VD-154(b)`.

## 7. Tệp đổi

`agent/JOURNAL/st373b-repro-33-43.md` (mới, journal-only) + commit `[ST-373b] journal: #33-43 con VS3`.
