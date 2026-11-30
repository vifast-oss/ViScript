<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Tag `v1.0.0-rc1` — message đề xuất & hồ sơ trình A0 (`VD-434`/`VD-437`, 2026-11-30)

> **Trạng thái: CHỜ A0 KÝ CHỐT — Builder KHÔNG tự tag, KHÔNG đóng `ST-309`, KHÔNG push, KHÔNG merge.**
> Hồ sơ này chỉ đề xuất message và nêu điều kiện. Căn cứ: `VD-434` (A0 ký Phiếu Go Q1–Q6,
> cắt & đẩy tag annotated `v0.6.0` trên commit `[ST-00]`, 4/4 tiêu chí thoát `VD-289` đã đạt tại
> Sóng 73–74 — `VD-431`/`VD-433`, checklist [`tag-v060.md`](tag-v060.md) §2), `VD-435` (mở Sóng 75),
> `VD-436` (chốt Sóng 75, `1.0.0-rc1` sẵn sàng, baseline **3997**), `VD-437` (mở Sóng 76, **dừng
> trước tag rc1 & đóng `ST-309`**). Nền lấy bằng `git rev-parse HEAD`, **không gõ hash cứng**
> (`VD-419` §2.3). Tag trước: `v0.6.0`. Mốc kế tiếp: `v1.0.0` GA (Sóng 77–78).

## 1. Tag message đề xuất (nguyên văn, chỉ A0 dùng cho `git tag -a v1.0.0-rc1`)

```text
ViScript v1.0.0-rc1 — 2026-11-30 (Release Candidate dòng 1.x, 0 Nợ Mở, Hợp đồng Ổn định 1.x)

- Phiên bản & cache: workspace 0.6.0 -> 1.0.0-rc1 (Cargo.toml + 2 Cargo.lock);
  cache::PHIEN_BAN bat dau bang "1.0.0-rc1+" (+v100-rc1-2026-11-30), re-pin
  khoa_cache_ghim de cache 0.6.0 tu vo hieu. Khong doi API-STD 167 ham,
  API-CODES 56 ma, API-VBC1 53 opcode + 2 phan mo rong, VIS_PLUGIN_ABI_V1,
  LOCK_PHIEN_BAN = 2, exit CLI 0/1/2/101/130, cap[Dir/Net/Env/Proc].
- Song 75 (VD-435/VD-436) 4/4 luong that: bump version + cache; +8 ca VBC1
  Span.file_id/diff int(x)/float(x)/Shape.Circle(r) (interp == VM); docs nguoi
  dung README/CHEAT-SHEET/VS Code; docs/COMPATIBILITY-v1.md hop dong on dinh 1.x.
  Baseline nextest 3997 passed / 4 skipped (3989 + 8); gate fresh rustdoc OK,
  release OK, GATE_RC=0; vis-diff 100k lech=0; R8 39/40; 23/23 crate rustdoc sach.
- So no SO-NO.md: 215 = 0 mo / 195 dong / 16 VS3 / 3 khong lam / 1 dieu huong
  (VD-403). 16 muc VS3 + ref/weak, dyn Trait, stream/Future, vis.toml/MVS,
  #31 parent-walk va worker P2b-4b hoan chinh thuc sang v1.1+/VS4
  (VD-419 §5 / VD-434 Q4). Luat cam VS3-HOLD lap / rustdoc tay / HEAD-chase
  (VD-419 §2) co hieu luc vinh vien.
- Co so ky go: VD-434 A0 ky Go Q1-Q6, tag annotated v0.6.0 tren commit [ST-00]
  (H_code dong nhat 100% voi cay 3-OS da verify); 4/4 tieu chi thoat VD-289
  dat tren bang chung tuoi (VD-431/VD-433, tag-v060.md §2).
- Song 76 (VD-437): ST-387a 3-OS full gate (ps/mps/psvn, exit that tu .exit) +
  WASI 400x2 + bin/vis-release packaging/SHA256SUMS; ST-387b security/resilience
  smoke ~15p (st309_fuzz_verify, fuzz_mutate 5p, worker_leak_it); ST-387c bench
  yen tinh A/B 1.0.0-rc1 vs v0.6.0 (0 hoi quy > +1%, khong tuyen bo cai thien)
  + CHANGELOG.md muc rc1; ST-387d bao cao R41 + ho so tag nay. CHI tag sau khi
  3-OS xanh va bench khong hoi quy tren cung H_code.
- Bao cao: R41-viscript.{md,json,.json.license} phu 648/648 hang QUEUE@HEAD;
  check_report.py --all PASS; ./vis-dev rules OK; git diff --check sach
  (chi tiet agent/reports/R41-viscript.md §5, log /home/ps/vislogs/st387d-*.log).
- ST-309: giu BLOCKED suot Song 75-76; A0 chuyen BLOCKED -> DONE cung luc ky
  tag rc1 (VD-434 Q3b). Tiep theo Song 77-78 feature-freeze, rc2 neu P0/P1,
  roi 1 luot Pre-Freeze 3-OS cho v1.0.0 GA.
- Tag truoc: v0.6.0 (VD-434). Khong push neu chua duoc phep.
```

## 2. Cơ sở — 4/4 tiêu chí thoát `VD-289` (VD-434 đã ký Go cho `v0.6.0`)

| # | Tiêu chí (`VD-419` §4) | Bằng chứng | Tại nền R41 |
|---|---|---|---|
| 1 | Sổ `SO-NO.md` = `0 mở` | `215 = 0/195/16/3/1` (`VD-403`), `agent/SO-NO.md` §8 | **ĐẠT** |
| 2 | `≥3/4` luồng mã thật liên tiếp | Sóng 75 **4/4** (`VD-436`); Sóng 76 `a`/`b`/`c` kiểm chứng thật + `d` báo cáo (`VD-437`) | **ĐẠT** (Sóng 75) / Sóng 76 đang chạy |
| 3 | Full gate 3-OS tươi, exit `0` thật từ `.exit` | `ST-387a` (`ps` 3997/4 · `mps` · `psvn` · WASI 400×2 · packaging), log + sha | **CHỜ** — không tự tuyên bố |
| 4 | Bench yên tĩnh không hồi quy | `ST-387c` A/B rc1 vs v0.6.0 (0 ca `>+1%`); `vis-diff 100k lech=0` kế thừa `ST-386b` | **CHỜ** — không tự tuyên bố |

> `VD-434` ký Go Q1–Q6 và đã cắt `v0.6.0` khi 4/4 đạt tại Sóng 73–74 (`VD-431`/`VD-433`).
> Với `v1.0.0-rc1`, **phải kiểm chứng lại 4/4 trên `H_code` rc1**: mục 1–2 đã đạt, mục 3–4
> thuộc `ST-387a/c` và chưa có log tươi trong lane báo cáo này. Builder **không** tự nâng mục
> 3–4 lên "đạt" và **không** tự cắt tag.

## 3. Điều kiện cắt tag `v1.0.0-rc1` (tất cả phải hội đủ trước khi A0 ký)

1. **R41 đủ**: `R41-viscript.{md,json,.json.license}` phủ **648/648** hàng QUEUE,
   `check_report.py --all` **PASS (39 báo cáo, 648 hàng QUEUE phủ đủ)**, `./vis-dev rules` **OK**,
   `git diff --check` sạch. → **CÓ**
   (xem `agent/reports/R41-viscript.md` §2/§5; log `/home/ps/vislogs/st387d-*.log`).
2. **3-OS xanh**: `ST-387a` nộp full gate `ps`/`mps`/`psvn` với **exit thật đọc từ `.exit`**,
   WASI `400×2`, packaging dry-run + SHA256SUMS, log ngoài repo kèm `sha256sum` (R7). → **CHỜ**.
3. **Bench không hồi quy**: `ST-387c` nộp A/B `1.0.0-rc1` vs `v0.6.0` (pin CPU, **0 ca
   `>+1%`**, kết luận trung thực "không hồi quy", **không** tuyên bố cải thiện) + mục
   `CHANGELOG.md` `v1.0.0-rc1`. → **CHỜ** (lane này **không đụng** `CHANGELOG.md`).
4. **A0 ký chốt**: A0 ra VD chốt cuối, quyết ngày giờ cắt tag và head được tag; commit `[ST-00]`
   tách riêng khỏi commit `[ST-###]` (`VD-279`), tag annotated trên đúng head đó, **không push**
   nếu chưa được phép; `ST-309: BLOCKED → DONE` do **A0** thực hiện (`VD-434` Q3b).

> **Builder KHÔNG tự tag `v1.0.0-rc1`, KHÔNG đóng `ST-309`, KHÔNG merge/push/tag nào khác.**
> Mọi quyết định cắt tag, đóng `ST-309`,hay mở Sóng 77 thuộc **A0 / người dùng** (phiếu §5).

## 4. Lệnh tạo tag (chỉ A0 chạy sau khi đủ §2 + §3 và đã ký VD chốt)

```bash
# Tách đúng khối message ở §1 (bỏ dòng ``` đầu/cuối)
sed -n '/^```text$/,/^```$/p' agent/JOURNAL/tag-v100-rc1.md | sed '1d;$d' > /tmp/tag-v100-rc1.msg
git tag -a v1.0.0-rc1 -F /tmp/tag-v100-rc1.msg --cleanup=verbatim <head-da-chot>
git tag -l -n99 v1.0.0-rc1   # kiểm message; KHÔNG push nếu chưa được phép
```

## 5. Phiếu trả lời A0 / người dùng (để trống — tự điền)

> Khoanh vào một ô mỗi câu; mỗi câu là quyết định độc lập. Builder không tự điền thay.

- **Q1 — Cắt tag `v1.0.0-rc1`**: [ ] **A. GO** (chỉ sau §3 đủ: R41 PASS + 3-OS exit thật + bench không hồi quy + 4/4) · [ ] **B. NO-GO / hoãn**, giữ `ST-309 = BLOCKED` · [ ] **C. Hoãn tới mốc khác**: ........................................
- **Q2 — Đánh giá 4/4 tiêu chí (`VD-434`)**: [ ] **A. Đồng ý** 1–2 đạt, 3–4 chờ `ST-387a/c` · [ ] **B. Điều chỉnh**: ........................................
- **Q3 — Bằng chứng 3-OS (`ST-387a`)**: [ ] **A. Chấp nhận** log `.exit` thật + sha từ `ps`/`mps`/`psvn` + WASI 400×2 *(khuyến nghị)* · [ ] **B. Chấp nhận bằng chứng khác**: ........................................
- **Q4 — Bench (`ST-387c`)**: [ ] **A. Chấp nhận** "0 hồi quy `>+1%`", không tuyên bố cải thiện *(khuyến nghị)* · [ ] **B. Điều chỉnh ngưỡng**: ........................................
- **Q5 — `ST-309` / sổ nợ**: [ ] **A. Chuyển `BLOCKED → DONE`** cùng lúc tag rc1, sổ giữ `215 = 0/195/16/3/1` *(theo `VD-434` Q3b)* · [ ] **B. Giữ `BLOCKED`** · [ ] **C. Khác**: ........................................
- **Q6 — Head được tag & người thực hiện**: [ ] **A. A0 tự tag** trên commit `[ST-00]` riêng (`VD-279`), head do A0 chốt · [ ] **B. Uỷ quyền** (cần VD mới): ........................ · [ ] **C. Khác**: ........................
- **Q7 — Ghi chú / điều kiện kèm của A0**: ..................................................................................
- **Ngày chốt**: ........................  · **Người chốt**: ........................

## 6. Phạm vi lane & bất biến

| Lệnh / hạng mục | Kết quả | Log / nguồn |
|---|---|---|
| `python3 test/report/check_report.py --all` | **PASS (39 báo cáo, 648 hàng QUEUE phủ đủ)** | `/home/ps/vislogs/st387d-report-check.log` |
| `./vis-dev rules` | **OK** (`--- rules: OK`) | `/home/ps/vislogs/st387d-rules.log` |
| `git diff --check` | sạch (exit 0, không output) | `/home/ps/vislogs/st387d-diff-check.log` |
| Disk `/home/ps` | **16 G** (> ngưỡng dừng 5 G) | `df -h` |
| Lane disjoint | 0 dòng `README.md`/`CHANGELOG.md`, `crates/`, code, `agent/{ACTIVE,STATE,ROADMAP,QUEUE,DECISIONS}.md`, `SO-NO.md` | `git diff --name-only` |

**Bất biến**: `ST-309` giữ **BLOCKED**; `SO-NO.md` giữ `215 = 0/195/16/3/1`; R8 **39/40**;
0 `unsafe`; luật `VD-419` §2 vĩnh viễn; `VD-289` chế độ cổng gọn (không soak 4h/24h, không fuzz
8h, không lặp 3× full gate); không chạy `cargo`/gate/vis-diff trong lane docs-only này; không tự
tag, không đóng `ST-309`, không merge/push.
