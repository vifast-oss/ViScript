<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-378b — Repro-first audit VS3 `#83` (TLS / HTTP2 / keep-alive / nén) — CÒN, thu hẹp

- **Người làm**: Builder Agent 2 (lane **journal-only**), 2026-11-29.
- **Worktree** `/home/ps/viswt/st378b`, nhánh `plan/st378b`, HEAD sau journal `#71` = `13b3495d`;
  nền `main` `f899b6a3` (+1 dòng `QUEUE` `ST-378a..d`). **Không** merge/push, không đụng repo
  chính hay lane a/c/d.
- **Phạm vi**: 0 dòng mã sản phẩm, **KHÔNG** tự đổi sổ (`SO-NO.md` §4/§5/§8 A0-owned),
  `DECISIONS.md`, `QUEUE.md`, `SPEC*`, báo cáo `R<n>`. **Không** chạy `vis-diff` (VD-289).
- **Log ngoài repo (R7)**: repro `/home/ps/vislogs/st378b-audit-20261129T025729Z.log` (dòng 51–89);
  gate `/home/ps/vislogs/st378b-gate-fast.log`, sha256
  `72f29eff60736e2d380808cdeb34abd4fe345254901ccab3298355e54e24f1dc`.
- **Đĩa**: 13 G trước, 8,2 G sau gate (> 5 G) ⇒ không dừng.

## 1. Câu hỏi

`#83` nằm ở `SO-NO.md:170` (dòng chính) và `:319` (§5): *"Chưa TLS/HTTP2/keep-alive: `http.get`
chỉ `http://`, một request/kết nối, không nén."* Mục này **không** nằm trong danh sách đã audit
ở các sóng 60–66 (đã audit `#21` gián tiếp qua VD-282 nhưng không phải lane repro gần đây).
Cần kiểm từng vế của mô tả trước khi đề xuất A0 đóng/thu hẹp.

## 2. Repro-first — bằng chứng (file:line / grep hit)

| Vế của `#83` | Hiện trạng | Bằng chứng |
|---|---|---|
| "`http.get` chỉ `http://`" | **Hết hạn** | `crates/vis-http/src/url.rs:174` tách `http\|https`, `:187` nhánh `strip_prefix("https://")`, `:191` thông báo chỉ nhận 2 scheme; `:221` host ngoài loopback dùng `https://`; `crates/vis-http/src/client.rs:231` "`https://` đi qua TLS của host". |
| TLS | **Đã xong** | `crates/vis-host-native/src/net/tls.rs:2` header `VS3-4a (VD-271) — TLS client ... rustls + webpki-roots`; test `crates/vis-host-native/tests/tls_it/vs3_tls.rs:2/391` (server TLS thật, keep-alive HTTPS). VD-282 (`DECISIONS.md:3895`) đóng `#21` với `vs3_tls` **21/21**. |
| HTTP/2 | **Đã xong** | `crates/vis-host-native/src/net/h2.rs:2-8` header `VS3-4b2/4b3`, ALPN `["h2","http/1.1"]`, tái dùng phiên theo authority; test `tests/http2_it/vs3_http2.rs:2`; VD-282 ghi `vs3_http2` **33/33** (`SO-NO.md:108`). |
| keep-alive / "một request/kết nối" | **Đã xong** | `crates/vis-host-native/src/net.rs:13` header `VS3-4b (VD-271): pool HTTP keep-alive theo scheme\|host:port`; `:387-392` `connect_http` lấy kết nối idle, `:411` log `connect_http_reuse`, `:423-430` `tra_http` trả vào `self.ho` khi `giu_lai`; `tests/net_it.rs:2` test tái dùng kết nối thật; VD-282 ghi `vs3_keepalive` **8/8** (`SO-NO.md:108`). |
| "không nén" | **CÒN** | `grep -rniE 'gzip\|deflate\|content.encoding' crates/vis-http/src crates/vis-host-native/src crates/vis-cli/src` ⇒ **0 hit** (log dòng 88–89). Không có VD nào đóng/nén HTTP; `DECISIONS.md` chỉ nhắc "nén `Value`" ở ST-317a (không liên quan body HTTP). |

## 3. Phán quyết

**CÒN (con), thu hẹp** — 3 vế tiêu đề (TLS / HTTP2 / keep-alive) và vế scheme đã được giao hàng
tại VS3-4a/4b/4b2/4b3 (VD-271, VD-282), nhưng vế *"không nén"* vẫn đúng và chưa có VD đóng.
Theo nguyên tắc repro-first, **giữ VS3**, không tự đổi sổ.

## 4. Đề xuất Agent 0 (không tự thực hiện)

1. Viết lại `SO-NO.md:170` theo dạng thu hẹp: *"chỉ còn nén nội dung HTTP (`Content-Encoding`);
   TLS/HTTP2/keep-alive/`https://` đã xong ở VS3-4a/4b/4b2/4b3 (VD-271/VD-282)"* — giữ nguyên
   số `#83` (R5), không tuyên bố đã fix nén.
2. Nếu A0 coi nén là **ngoài phạm vi** (tương tự xử lý `#27`/`#93`/`#149`), ghi rõ lý do trong
   VD riêng rồi đóng `#83`; Builder không tự quyết thay.
3. `#21` đã đóng (`SO-NO.md:108`) — **không mở lại**; `#84`/`#85` đã đóng — không đề xuất đổi.
4. `SO-NO.md`, `DECISIONS.md`, `QUEUE.md`, `SPEC*`, `R<n>` **không bị sửa** trong lane này.

## 5. Cổng

`TMPDIR=/home/ps/vislogs/st378b-tmp CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 ./vis-dev gate --fast`
⇒ **EXIT 0 / PASS**; `L0 summary: 3973 tests run: 3973 passed, 4 skipped` (khớp baseline);
`vis-dev check: PASS`, `report-check: PASS` (37 báo cáo, 608 hàng QUEUE), self-test R1..R10 OK;
R8 self-test (`> 15 test binary vis-cli`, `> 40 tổng`) xanh — **R8 39/40**, không tạo tệp `.rs`
cấp 1 mới. Không chạy diff/nightly/soak.

## 6. Trạng thái

Journal-only, 1 commit `[ST-378b] journal: VS3 #83 con`. Không merge, không push.
