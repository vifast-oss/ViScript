<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-373a — Repro + blast radius `#115` ("điền 0" semver) — **HOLD**, giữ VS3

- **Nhánh** `plan/st373a`, worktree `/home/ps/viswt/st373a`, HEAD
  `514d382afdbe6a8bbda0e68e355dd2180253ba11` (`[ST-00] VD-407 chốt Sóng 61 + VD-408 mở Sóng 62`).
  Nền giao ghi `main` `d05aa349`, nhưng `main` hiện **là 1 commit sau HEAD**
  (`d05aa349 [ST-00] QUEUE: thêm 4 hàng ST-373a..d` (VD-408)); `merge-base(main, HEAD) = HEAD`
  ⇒ worktree bám đúng mốc trước khi A0 thêm hàng QUEUE. **Không** đụng repo chính, **không**
  merge/push/tag, **không** đụng `QUEUE.md`, `DECISIONS.md`, `SO-NO.md`, `docs/`, `SPEC*`, `R<n>`.
- **Lane**: journal này + log ngoài repo (R7)
  `/home/ps/vislogs/st373a-repro-115-20261129T021111Z.log`. **0 dòng mã sản phẩm**, **0 tệp
  `crates/`**, **0 tệp `.rs` cấp 1 mới** (R8), **không** `#![allow]`. Không build nặng: mã tĩnh +
  4 journal/sổ đủ để kết luận (VD-408 "KHÔNG build nặng nếu mã tĩnh đủ").
- **Đĩa** `/` 12G avail (> 5G) ⇒ không dừng vì đĩa. Không chạy `gate`/`vis-diff` vì **không sửa**
  (điều kiện point 3 của task chỉ áp dụng "Nếu sửa").

## 1. "Điền 0" là gì

Quy ước **do Agent 2 tự chọn ở ST-127**, **không phải VD-125**: với `=`/`>`/`>=`/`<`/`<=` và
phiên bản ràng buộc thiếu thành phần, điền `0` rồi so sánh. `Khoang::san()`
(`crates/vis-loader/src/semver.rs:174-176`) trả `Version::moi(major, minor, patch)` ⇒
`>1.2` = `>1.2.0`, `=1.2` = `=1.2.0`, `=1` = `=1.0.0`, `<2` = `<2.0.0`; các ca khoá tại
`:511-527`. Riêng `^`/`~` giữ `n` = số thành phần đã ghi để chặn trên theo Cargo (`:178-201`).

## 2. Repro: có gap thật hay đã thu hẹp

- `agent/archive/journal-pre-v040/st127-semver.md` §7.1: VD-125 chỉ chốt luật `^`; Agent 2
  chọn "điền 0" và viết rõ *"Cargo dùng biểu diễn khác cho `>1.2` (nới thành `>=1.3.0`);
  **không** chép ... Ghi ở đây để Agent 0 quyết nếu muốn đổi"*. §8 **#108** ghi mức **VS3**.
- `agent/SO-NO.md:203` (#115 = "quy ước điền 0", **chuyển VS3**); `:324` (§5), `:369` (ánh xạ
  `#108 → #115`), `:390` (ủng hộ #115 nghĩa R23 §6, không phải nghĩa cũ VD-133).
- Mã hiện hành **khớp đúng** quy ước đã ghi (19 ca ST-127, `:511-527` xanh theo "điền 0");
  `git log -- crates/vis-loader/src/semver.rs` chỉ 1 commit (`80976e01` rebase v0.4.0) —
  **không** có sửa ngữ nghĩa từ ST-127 ⇒ **không thu hẹp**.
- `DECISIONS.md` VD-125 (`:922-923`) không chốt cách xử lý thành phần thiếu cho 5 toán tử so
  sánh; grep `điền 0|1.3.0|Khoang::san` cho **0 VD** đổi quy ước (chỉ dòng `5378` = chính
  VD-408 giao task này).
- `agent/JOURNAL/st371b-audit-vs3-st126-129.md` §2/§3.4 audit độc lập: **#115 còn VS3 (đúng)**,
  đề xuất **giữ nguyên chuyển VS3**.

⇒ Không có lỗi kỹ thuật để fix; "gap" duy nhất là **quyết định A0 đang chờ** (chấp nhận
"điền 0" hay đổi theo Cargo) — nợ A0-owned, task cấm tự đóng.

## 3. Blast radius — vượt ngưỡng bounded ⇒ HOLD

| Tiêu chí VD-408 | Kết quả |
|---|---|
| `0 API công khai đổi` | **Vi phạm.** `pub struct Khoang` / `pub struct VersionReq` / `pub fn Khoang::khop` / `pub fn VersionReq::khop` (`semver.rs:203,282`) là API công khai của `vis-loader`. §8 #108 chi đích danh "sửa `Khoang::san()` + 6 ca" = đổi **hành vi** các hàm `pub`. VD-129 cấm đổi nghĩa cam kết khi chưa có VD mới. |
| Không đụng registry | **Vi phạm.** `khop()` được gọi ở `crates/vis-pkg/src/pkg/khoa.rs:120` (lock còn thoả ràng buộc) và `crates/vis-pkg/src/pkg/resolver.rs:259,294` (chọn bản cao nhất/MVS). Đổi `>1.2 → >=1.3.0` đổi tập phiên bản resolver chọn ⇒ hành vi registry/`vis.lock`. |
| `≤ 6 tệp` | "Fix" kéo `semver.rs` + ca liên quan + `khoa.rs`/`resolver.rs` + `SO-NO.md`/`QUEUE.md`/`DECISIONS.md` (A0-owned, cấm đụng) ⇒ vượt. |
| Không tự đóng nợ | #115 là VS3/A0-owned; ST-371b §3.4 xác nhận giữ VS3. |

Kích hoạt đúng nhánh điều kiện của VD-408: *"nếu đòi đổi API công khai/SPEC/registry hoặc
>6 tệp ⇒ KHÔNG sửa, DỪNG HOLD, journal giữ VS3 (hợp lệ)"*.

## 4. Kết luận + đề xuất A0

**HOLD — giữ VS3 #115, không sửa code, không đóng nợ.** Không gate, không `vis-diff`, không
commit mã; chỉ journal + log repro.

Để A0 quyết (chỉ đề xuất): **(a)** chốt giữ "điền 0" ⇒ có thể đóng #115 kèm caveat "*khác
Cargo ở `>1.2`*" (A0 sửa sổ; **không** cần đổi code); hoặc **(b)** chốt theo Cargo `>1.2 =
>=1.3.0` ⇒ A0 ra VD mới (sửa/bổ sung VD-125) rồi Builder mới sửa `san()` + 6 ca + kiểm
lại `khoa.rs`/`resolver.rs` + A0 cập nhật `SO-NO.md` §5/§6. Trước khi có VD, mọi thay đổi
đều là tự sửa nghĩa API công khai — không được phép.

## 5. Bằng chứng

- Log repro: `/home/ps/vislogs/st373a-repro-115-20261129T021111Z.log`.
- `sha256(crates/vis-loader/src/semver.rs)` =
  `23d0ed271f5fda1eb51f70a06d9d86aec41f553d7ece229af3aa3402a30a8030` (không đổi).
- Gate/diff: **không chạy** (điều kiện "Nếu sửa" không kích hoạt); baseline kế thừa VD-407
  3973/3973, không phải số đo của lane này.
