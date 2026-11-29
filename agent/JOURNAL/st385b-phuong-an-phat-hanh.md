<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-385b — Phương án phát hành `v0.6.0` (tag đầu) → `v1.0.0-rc1` — **CHỈ ĐỀ XUẤT**

> **Vai trò**: Builder Agent 2, lane **docs-only**, worktree `/home/ps/viswt/st385b`, nhánh
> `plan/st385b`. Nền brief `main` = commit `[ST-00] QUEUE: them 4 hang ST-385a..d (Song 74)`
> (xác định bằng `git rev-parse`, **không gõ hash cứng** vào bất kỳ kết luận hay lệnh nào).
> Worktree ban đầu ở commit cha `[ST-00] VD-431: chot Song 73 … + VD-432 mo Song 74`; lane đã
> `git merge --ff-only` lên đúng nền brief (chỉ đổi `agent/QUEUE.md`, docs-only) để chạy cổng
> trên cùng nền và để `check_report.py --all` in đủ **640** hàng. Disjoint với `ST-385a/c/d`
> — **0 dòng** `crates/`, `bin/`, `test/`, docs sản phẩm, sổ nợ hay `QUEUE.md` của lane khác.
> Không đụng repo chính, **không merge/push/tag**, **không mở `ST-309`**.

> **Giới hạn quyền (`VD-432 §2`, `VD-431 §5`, `VD-419 §2.3/§4/§5`, `VD-289`)**: Builder
> **chỉ lập phương án và đề xuất**. **KHÔNG tự tag**, **KHÔNG tự mở `ST-309`**, **KHÔNG tự
> tuyên bố thoát `VD-289` / phát hành**, **KHÔNG tự bump version**, **KHÔNG đuổi hash HEAD**
> (`git rev-parse --short HEAD` là nguồn sự thật). Mọi lệnh dưới đây là **mẫu trình A0**, không
> phải lệnh đã chạy. Quyết định cuối thuộc **A0 / người dùng** (§5).

> **Căn cứ**: `VD-431` (4/4 tiêu chí thoát `VD-289` đạt trên bằng chứng), `VD-432 §2` (mở Sóng
> 74, `ST-385b` = phương án phát hành, chỉ đề xuất), `VD-419 §4` (tiêu chí thoát + chu kỳ ngắn
> cắt rc1), `VD-419 §5` (hoãn 16 mục VS3 sang `v1.1+`/VS4), `VD-288/VD-289` (chế độ cổng),
> `Cargo.toml` (`workspace.package.version = 0.6.0`), `git tag --list`, `agent/QUEUE.md`
> (`ST-309 = BLOCKED`), `agent/JOURNAL/tag-v050.md` (tiền lệ tag annotated + checklist),
> `SO-NO.md §8`.

## 1. Trạng thái hiện hành — nền của phương án

| Hạng mục | Số thật / trạng thái | Nguồn |
|---|---|---|
| Tiêu chí thoát `VD-289` | **4/4 ĐẠT trên bằng chứng** | `VD-431 §4` (xem bảng dưới) |
| Sổ nợ | **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** | `SO-NO.md §8`, `VD-431` |
| Baseline gate | **3989 passed / 4 skipped**, `GATE_RC=0`, `rustdoc: OK`, `release: OK` | `VD-431` (cây gộp fresh) |
| Full gate 3-OS tươi | `ps` **3989/4**, `mps` **3960/3**, `psvn` **3903/3** — exit thật từ tệp `.exit`, cùng `H_code` | `VD-431 §1–2/§4` |
| Bench | `ST-383b`: 10 ca, **0 ca > +1%**, load phẳng **1.43** — "không hồi quy", **không tuyên bố cải thiện** | `VD-431 §4`, `ST-383b` |
| Phiên bản nguồn | `Cargo.toml` `version = "0.6.0"`; crate dùng `version.workspace = true` (không chép số) | `Cargo.toml` |
| Tag hiện có | `pha1-rc1`, `v0.1.0` … `v0.5.5` (**gần nhất `v0.5.5`**); **chưa có** `v0.6.0` hay `v1.0.0-rc1` | `git tag --list` |
| `ST-309` | **BLOCKED** ("tạm dừng vô thời hạn" theo `VD-289`; chỉ mở lại khi A0/người dùng quyết) | `QUEUE.md`, `VD-419 §4` |
| Chế độ cổng | **Phát triển Kiến trúc (`VD-289`)**: không soak 4h/24h, không fuzz 8h, không lặp 3× full gate | `AGENTS.md §6`, `VD-419` |

**Bảng 4 tiêu chí thoát (tóm tắt trung thực từ `VD-431 §4` — không tự đếm lại để thuận lợi cho Go)**:

| # | Tiêu chí `VD-419 §4` | Kết luận | Bằng chứng |
|---|---|---|---|
| 1 | Sổ giữ `0 mở` | ĐẠT ✅ | 215 = 0 + 195 + 16 + 3 + 1 |
| 2 | `≥3/4` luồng mã thật 2 sóng liên tiếp | ĐẠT ✅ | Sóng 68 3/4, 69 4/4, 70/71/72 ≥3/4, 73 = 2 fix mã + 2 journal |
| 3 | Full gate 3-OS tươi, exit 0 thật cùng `H_code` | ĐẠT ✅ | 2 fix harness `ST-384a/b` landed; `ps`/`mps`/`psvn` exit thật |
| 4 | Bench không hồi quy | ĐẠT ✅ | 10 ca, 0 ca > +1%, độc lập 2 fix script cổng |

## 2. Phương án phát hành — 2 bước, **Builder không thực hiện bước nào**

### Bước 1 — Tag đầu `v0.6.0` (khớp `Cargo.toml = 0.6.0`)

**Tiền đề (phải có trước khi A0 ký Go)**:

1. A0 / người dùng ký quyết định Go theo `VD-432` / phiếu của `ST-385c` (Q1–Q6).
2. A0 commit riêng `[ST-00]` tách biệt commit `[ST-###]` (`VD-279`); HEAD đích lấy bằng
   `git rev-parse --short HEAD` — **không gõ hash cứng**.
3. `check_report.py --all` vẫn **PASS (38 báo cáo / 640 hàng QUEUE)**; `./vis-dev rules` OK;
   `git diff --check` OK; cây sạch, không có tiến trình đang sửa mã.
4. Soạn tag message annotated theo tiền lệ `agent/JOURNAL/tag-v050.md`: nêu 4/4 bằng chứng,
   2 fix harness đa nền, baseline 3989, AND **caveat ranh giới `v1.0` vs `v1.1+`** (§3/R1).

**Lệnh mẫu (CHỈ ĐỂ A0 THAM KHẢO — KHÔNG CHẠY, KHÔNG PUSH khi chưa được phép)**:

```bash
# HEAD đích do A0 chốt bằng git rev-parse; KHÔNG gõ hash cứng vào lệnh/kết luận
head=$(git rev-parse HEAD)
git tag -a v0.6.0 -F <tag-message-da-A0-duyet> "$head"
git tag -l -n99 v0.6.0      # kiểm message annotated
# git push origin v0.6.0   # CHỈ khi A0/người dùng cấp phép riêng
```

**Sau Bước 1**: `ST-309` **vẫn `BLOCKED`** — việc chuyển `BLOCKED → DONE` và cập nhật
sổ/`QUEUE.md`/`ACTIVE.md`/`STATE.md`/`ROADMAP.md` chỉ làm **sau khi tag xong** và chỉ do A0
(`VD-431 §5`, `VD-419 §4`). Builder không tự đổi.

### Bước 2 — `v1.0.0-rc1` (**chỉ sau khi Bước 1 xong + A0 xác nhận riêng**)

- **Chu kỳ ngắn cắt rc1** theo `VD-419 §4`: 1 chu kỳ `gate --fast` + `vis-targets` + WASI
  trên cùng `H_code`, exit code đọc từ tệp `.exit` thật; **không** soak 4h/24h, **không** fuzz
  8h, **không** lặp 3× full gate (chế độ `VD-289`). Nếu A0 muốn mở lại Pha Phát hành
  (`Pre-Freeze 3-OS`, `VD-288`/`VD-289 §2`) thì đó là quyết định riêng, không phải mặc định.
- **Điểm cần A0 chốt trước khi tag rc1**: có bump `Cargo.toml` (và mọi nơi ghi phiên bản /
  cache `PHIEN_BAN` theo quy trình tag hiện hành) lên `1.0.0-rc1` hay giữ `0.6.0` và chỉ gắn
  nhãn rc1? `Cargo.toml` hiện `0.6.0`; Builder **không tự bump**, để ngỏ cho A0 (§5/Q3).
  Tiền lệ đặt tên rc đã có (`v0.1.0-rc1`, `pha1-rc1`) — không cần phát minh quy ước mới.
- Tag annotated `v1.0.0-rc1`, message nêu rõ đây là **release candidate**, không phải bản cuối,
  và liệt kê nợ hoãn `v1.1+` (§3/R1). **Không push** nếu chưa được phép.
- Chỉ **sau khi rc1 tag xong** A0 mới chuyển `ST-309` sang `DONE` nếu A0 thấy phù hợp; Builder
  không tự mở.

> **Thứ tự không được đảo**: Go → Bước 1 `v0.6.0` → xác nhận riêng → Bước 2 `v1.0.0-rc1` →
> (tuỳ A0) đóng `ST-309`. Không gộp 2 tag vào một lượt, không tag trước khi có phiếu ký.

## 3. Rủi ro & cách giảm thiểu

| # | Rủi ro | Tác động | Giảm thiểu (đều cần A0 ký) |
|---|---|---|---|
| **R1** | **16 mục VS3 hoãn `v1.1+`/VS4** (`VD-419 §5`): `#12`, `#33`, `#43`, `#71`, `#72`, `#83`, `#109a`, `#113`–`#120`, `#127`, `#143`; cộng `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`, `vis.lock` parent-walk (`#31`) | Người dùng có thể hiểu nhầm "1.0.0-rc1" = đã đầy đủ tính năng; kỳ vọng sai khi phát hành | Ghi rõ ranh giới `v1.0` vs `v1.1+` vào tag message, `CHANGELOG.md`/`README.md` (SPEC.md §12 đã đồng bộ ở `ST-379d`); không tự đóng/add nợ VS3 |
| **R2** | **`ST-309` vẫn `BLOCKED`** — tổng nghiệm thu, `docs/SPEC.md`, kiểm toán bảo mật chưa được đóng chính thức bởi quyết định phát hành | Tag không tự động hợp thức hoá việc đóng sổ; trạng thái sổ lệch nếu tự đổi | Giữ `BLOCKED`; chỉ A0 chuyển sau khi tag xong; Builder không mở `ST-309` (`VD-432`, `VD-431 §5`) |
| **R3** | **3-OS đã xanh tươi tại `VD-431`** — nhưng là bằng chứng tại thời điểm chốt; nếu mã/HEAD đổi giữa chốt và tag thì bằng chứng cũ không còn tươi | Có thể tag trên nền không còn đúng log | Tag đúng HEAD do A0 chốt bằng `git rev-parse`; nếu đổi mã thì chạy lại 1 chu kỳ gate 3-OS, exit thật từ `.exit`; **không** dùng doc-only thay full gate |
| **R4** | **Bench "không hồi quy" ≠ "cải thiện"** — 10 ca, 0 ca > +1%, 8 ca `\|Δ\| ≤ 1%`, 2 ca −1,4%/−2,3% (1 ms ≈ độ phân giải) | Tuyên bố hiệu năng quá đà nếu ghi "nhanh hơn" | Giữ nguyên ngôn ngữ trung thực của `ST-383b`/`VD-431 §4`; 2 fix harness (`ST-384a/b`) độc lập runtime nên không đổi số đo — ghi rõ điều kiện đó |
| **R5** | **Nhảy từ `0.6.0` thẳng `1.0.0-rc1`** trong khi `Cargo.toml` đang `0.6.0`; chưa chốt bump version / cache | Tag rc1 không khớp số phiên bản trong mã; cần quyết định A0 | Để ngỏ Q3 (§5); Builder **không tự bump** `Cargo.toml` hay cache; tiền lệ rc đã có trong lịch sử tag |
| **R6** | Tag trên HEAD đang sửa dở / push trái phép | Mốc phát hành không tái lập được | Yêu cầu cây sạch + `[ST-00]` riêng (`VD-279`); **không push** nếu chưa cấp phép; mọi HEAD lấy bằng `git rev-parse` (`VD-419 §2.3`) |
| **R7** | Chế độ `VD-289` bị hiểu nhầm là phải soak/fuzz/3× full gate trước rc1 | Tốn tài nguyên, vượt đề bài, chậm mốc | Dùng 1 chu kỳ ngắn; nếu muốn Pre-Freeze 3-OS thì mở quyết định riêng (`VD-288`/`VD-289 §2`) |

## 4. Khuyến nghị trung thực

> **Khuyến nghị: Go có điều kiện cho Bước 1 (`v0.6.0`) khi A0/người dùng ký; Bước 2
> (`v1.0.0-rc1`) chỉ sau xác nhận riêng và chốt xong Q3 (bump version).** Builder không tự
> thực hiện bước nào.

- 4/4 tiêu chí thoát `VD-289` đã đạt **trên bằng chứng tươi** (`VD-431`), sổ 0 mở, 3-OS exit
  thật, bench không hồi quy — nên không còn lý do kỹ thuật để giữ No-Go như các Sóng 70–73.
- Tuy nhiên **quyền tag/release thuộc A0/người dùng** (`VD-289`, `VD-431 §5`, `VD-432 §2`):
  Builder chỉ trình phương án + rủi ro + điều kiện, không tự tag, không tự mở `ST-309`, không
  tự tuyên bố phát hành.
- Đây là **đề xuất, không phải quyết định**. Không phải từ chối phát hành vĩnh viễn.

## 5. Điều kiện cần A0 / người dùng ký (phiếu để trống)

> Khoanh một ô mỗi câu; mỗi câu là quyết định độc lập. Builder không tự điền, không tự tag,
> không tự mở `ST-309`, không gõ hash cứng.

- **Q1 — Ký Go cho Bước 1 (`v0.6.0`)**: [ ] **A. Go** (đủ 4/4, tag đầu) · [ ] **B. Giữ nguyên** (`ST-309 = BLOCKED`, chờ) · [ ] **C. Hoãn tới mốc khác**: ........................
- **Q2 — Xác nhận Bước 2 (`v1.0.0-rc1`)**: [ ] **A. Có, sau Bước 1 + xác nhận riêng** *(khuyến nghị)* · [ ] **B. Chỉ `v0.6.0`, chưa rc1** · [ ] **C. Khác**: ........................
- **Q3 — Phiên bản cho rc1**: [ ] **A. Bump `Cargo.toml`/cache lên `1.0.0-rc1` trước khi tag** · [ ] **B. Giữ `0.6.0`, chỉ gắn nhãn rc1** · [ ] **C. Khác**: ........................
- **Q4 — Người thực hiện tag**: [ ] **A. A0 tự tag** · [ ] **B. Uỷ quyền (cần `VD` mới)** · [ ] **C. Khác**: ........................
- **Q5 — Chuyển `ST-309` sau tag**: [ ] **A. `BLOCKED → DONE` sau khi tag xong** · [ ] **B. Giữ `BLOCKED` thêm** · [ ] **C. Khác**: ........................
- **Q6 — Phạm vi chu kỳ cắt rc1**: [ ] **A. 1 chu kỳ ngắn theo `VD-289`** *(khuyến nghị)* · [ ] **B. Mở Pre-Freeze 3-OS riêng (`VD-288`)** · [ ] **C. Khác**: ........................

## 6. Cổng của lane này (docs-only)

| Cổng | Kết quả | Log |
|---|---|---|
| `./vis-dev rules` | **OK** | `/home/ps/vislogs/st385b-rules.log` |
| `check_report.py --all` | **PASS (38 báo cáo / 640 hàng QUEUE phủ đủ)** | `/home/ps/vislogs/st385b-report-check.log` |
| `git diff --check` | **OK** (0 lỗi whitespace) | `/home/ps/vislogs/st385b-diff-check.log` |

> Lane **không** chạy `cargo`/`gate --fast`/`vis-diff` (docs-only, `VD-419 §2.4` — luồng `d`
> không phải luồng mã). Baseline **3989** giữ nguyên, không đổi mã, không đổi sổ. HEAD lấy bằng
> `git rev-parse --short HEAD` tại thời điểm viết; **không đuổi HEAD**, **không gõ hash cứng**.
