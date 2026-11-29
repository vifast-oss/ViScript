<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-376b — Repro-first audit VS3 `#30`/`#82` — registry `yanked` (journal-only, giữ nợ, đề xuất A0)

- **Nhánh** `plan/st376b`, worktree `/home/ps/viswt/st376b`, HEAD
  `c90c85eb9186280c410276e7657290089bf93597`. Nền giao `main` `71820f2b`
  (`[ST-00] QUEUE: them 4 hang ST-376a..d` (VD-414)) là **1 commit sau** HEAD;
  `git merge-base main HEAD` = HEAD ⇒ worktree bám đúng mốc, khác biệt duy nhất là 4 dòng QUEUE
  (không đụng lane này). **Không** đụng repo chính, **không** merge/push/tag, **không** diff.
- **Lane**: journal này + log **ngoài repo** (R7):
  `/home/ps/vislogs/st376b-repro-yanked.log`, `/home/ps/vislogs/st376b-gate-fast.log`,
  `TMPDIR=/home/ps/vislogs/st376b-tmp` (đĩa riêng, không tmpfs). `CARGO_BUILD_JOBS=2`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng `agent/SO-NO.md`
  (`§5`/`§6` A0-owned), `DECISIONS.md`, `QUEUE.md`, `SPEC*`, hay báo cáo `R<n>`.
- **Nguồn sự thật**: `agent/SO-NO.md` dòng 117 (`#30`), 169 (`#82`), 206 (`#118`), 375 (`#111`);
  `agent/reports/R23-viscript.md` §6 dòng 124; `agent/archive/journal-pre-v040/st128-resolver.md`
  §8 **#111** (gốc); `agent/JOURNAL/st371b-audit-vs3-st126-129.md` (predecessor); mã hiện hành tại HEAD.
- **Disk trước cổng**: `/` **13G** avail (> 5G) ⇒ không dừng.

## 1. Ánh xạ số (tên gọi trong brief ← nợ thực)

| Brief | SO-NO | Nội dung | Trạng thái sổ |
|---|---|---|---|
| `#30` | 30 | "Chưa resolver dải ... phần còn lại — ký số, registry HTTP — chuyển #118" | **đóng ở ST-128** |
| `#82` | 82 | "`pkg update` chưa đủ resolver/blob ... registry cục bộ" | **đóng ở ST-349b** (VD-360; ghi rõ VD-271 registry HTTP/S + `pkg gc`) |
| yanked | **118** (← journal-local `#111`) | "yanked, registry mạng, chữ ký (VS3)" | **chuyển VS3** (chưa đóng) |
| (trùng) | 111 | "yanked/registry mạng/chữ ký (`JOURNAL/st128` §8)" → **#118** | redirect |

`#30`/`#82` là các dòng đã đóng; phần registry/signature của chúng được A0 ghi nhận là xong ở
VD-271/VD-360. Nợ `yanked` sống ở **#118** (gốc `st128-resolver.md` §8 #111: "Resolver chưa xét
yanked/phiên bản rút; chưa có registry mạng/chữ ký (VS3 theo VD-125)").

## 2. Repro-first — kết quả kiểm chứng

| Phần của #118 | Kết luận | Bằng chứng mã hiện hành |
|---|---|---|
| `registry mạng` | **Đã xong** | `crates/vis-pkg/src/pkg/registry_http.rs` header "VS3-5a/VS3-5b (VD-271) — registry HTTP/HTTPS"; `vispkg-http1` index+tarball, `https://` TLS, VS0707/VS0704/VS0708. |
| `chữ ký` | **Đã xong** | `crates/vis-pkg/src/pkg_sig.rs` header "VS3-5b (VD-271) — chữ ký Ed25519"; hợp đồng `vispkg-sig1`, `--registry-key`/`VIS_REGISTRY_KEY`, key rotation, VS0708 (ST-288/VD-273). Test `crates/vis-pkg/tests/sig_it/vs3_registry_{https,sig}.rs`. |
| `yanked` | **Còn / chưa có** | `grep -rinE 'yank' crates/` = **0 hit**. Grep cả tên khác (`thu hồi`/`retract`/`withdraw`/`unpublish`/`rút`) trong `crates/` chỉ thấy nghĩa "thu hồi task/thread" ở `vis-runtime`/`vis-interp`/`vis-host-native` — **không** liên quan gói/phên bản. Không có VD nào đóng, không có mã nào xử lý. |

→ Xác nhận lại độc lập kết luận ST-371b: **#118 stale 2/3, chỉ còn `yanked`**. Không có repro nào
cho thấy `yanked` đã được xử lý (khác với registry/signature).

### Nuance cần A0 (không tự quyết)
`agent/DECISIONS.md:1093` (sửa `vs3-qd-6` theo VD-180) và `docs/ViScript-thiet-ke.md:1604` đều ghi
**"Ngoài phạm vi VS3: ... yank/thu hồi phiên bản"**. Such rằng nhãn "(VS3)" trên `#118` ở SO-NO cho
phần `yanked` có thể cần đính chính. Dù giải thích phạm vi thế nào, **mã chưa có + chưa có VD đóng**
⇒ nợ vẫn còn mở; lane này giữ nguyên sổ.

## 3. Kết luận nhánh

**`CON`** (không stale) — `yanked` vẫn là nợ còn, GIỮ VS3, không tự đổi sổ (A0-owned).
Commit `[ST-376b] journal: VS3 #30-82 con`.

## 4. Đề xuất A0 (chỉ đề xuất — sổ giữ nguyên)

1. **#118**: đính chính mô tả thành dạng **thu hẹp "chỉ còn `yanked`/phiên bản rút"**, registry
   HTTP(S) + Ed25519/VS0708 đã xong (VD-271/273, #30/#82). **Không mở lại** việc đã làm.
   Chọn một trong: (a) giữ VS3 ở mức hẹp `yanked`; (b) **cấp số nợ mới** riêng cho `yanked` rồi
   đóng #118 kèm caveat; (c) nếu theo VD-180/thiết kế coi yank là **ngoài VS3**, ghi rõ điều đó trong
   SO-NO thay vì giữ nhãn "(VS3)" — A0 quyết, Builder không tự sửa.
2. **`#30`/`#82`**: giữ nguyên đã đóng; không mở lại.
3. Ngoài phạm vi lane: `#115`, `#119`, `#116` (ST-371b) không đề xuất đổi ở đây.
4. `agent/SO-NO.md` §5/§6, `DECISIONS.md`, `QUEUE.md`, `SPEC*`, `R<n>` **không bị sửa** trong lane này.

## 5. Cổng + phạm vi

- `TMPDIR=/home/ps/vislogs/st376b-tmp CARGO_BUILD_JOBS=2 ./vis-dev gate --fast`
  ⇒ **EXIT 0 / PASS**; `L0 summary: 3973 tests run: 3973 passed, 4 skipped` (khớp baseline);
  `vis-dev check: PASS`, `report-check: PASS` (37 báo cáo, 600 hàng QUEUE), self-test case âm OK.
- Log `/home/ps/vislogs/st376b-gate-fast.log`, sha256
  `99a36f3da3bae790567596f63a2c8c14d35a565d29d50f4be21d792c55745076`.
- **R8 39/40** (self-test "R8: > 15 test binary vis-cli" + "R8: tổng > 40" đều bị bắt = OK;
  39 tệp `.rs` cấp 1, `vis-cli/tests` cấp 1 = 8); **không** tạo tệp `.rs` cấp 1 mới; **không** chạy
  `vis-diff` (không đụng compiler/runtime/VM).
- Tóm tắt repro `/home/ps/vislogs/st376b-repro-yanked.log`.
- HEAD sau lane: `45110ad7` (`[ST-376b] journal: VS3 #30-82 con`), chỉ 1 tệp journal, repo sạch.
