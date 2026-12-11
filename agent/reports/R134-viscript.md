<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R134 — Báo cáo ViScript (Sóng ST-519: regex.escape, json.decode_lines, tài liệu CLI/web)

- **Round:** R134
- **HEAD:** `268c04c7` (tip mã/docs trước báo cáo; sóng mở ở `cddfa22f`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-519a (`regex.escape` + `json.decode_lines`, API 320→322), ST-519b
  (tài liệu + web 322 hàm, bổ sung `slice` còn thiếu), ST-519c (`docs/cli.md`).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  1 dependency ngoài duy nhất `regex-lite`; tag/release **PAUSED** (`v0.4.0` vẫn Latest).

## 1. Tóm tắt

Sóng ST-519 bổ sung hai tiện ích dữ liệu phổ biến và hoàn thiện tài liệu sau ST-518:

- **`std.regex.escape(s) -> str`**: escape 19 ký tự meta của `regex-lite` để dùng chuỗi
  người dùng làm literal; 0 dependency mới, không `Result`, rỗng ⇒ rỗng, Unicode giữ nguyên.
- **`std.json.decode_lines(s) -> Result[list[Json], Error]`**: NDJSON strict, mỗi dòng một
  JSON; bỏ dòng trắng; lỗi nêu **dòng vật lý 1-based**; **all-or-nothing**; BOM bị từ chối
  cho nhất quán `json.decode`. Cần `Ty::ResultListJsonErr` mới.
- **API-STD 320 → 322**, vẫn 26 module; `test/std` 76 → **78**; freeze regen
  `agent/API-STD.txt`.
- **Tài liệu**: `SPEC`/`CHEAT-SHEET`/`COMPATIBILITY`/`README`/`CHANGELOG` +
  `docs/thu-vien-chuan.md` cập nhật 322 hàm; web `guide/tra-cuu.html` và `index.html`
  đồng bộ 322, bổ sung `str.slice`/`list.slice` từng thiếu; thêm **`docs/cli.md`** sổ tay
  CLI thực hành (run/check/test/fmt/doc/repl/pkg/plugin/cache/CI).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `268c04c7` (fmt, clippy, R1..R10, DAG, docs, L0, smoke 126/126) |
| `gate --fast` trên `psvn` | **PASS** tại `268c04c7`; smoke 126/126; `git pull --ff-only` sạch |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 70,7 s |
| `test/std` / `stdlib_it` | **78 ca**; `stdlib_it` **345 passed**; `lang_it` **606**; `types_it` **221** |
| API freeze | `lib_api_it` 3/3; `agent/API-STD.txt` regen đúng 322 dòng API |
| Tài liệu | `vis-docs-check` 210 liên kết / 57 tệp; `doc-examples` 31 khối |
| Web | `tra-cuu.html` đếm động **322** `<li>`; tổng `<small>` cũng 322; `web/index.html` 322 |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; R8=37/40; R1 max 1465 dòng |

## 3. Việc đã xong theo lát

### 3.1 ST-519a — `regex.escape` + `json.decode_lines` (API 320→322)

- `registry.rs`: thêm `RegexEscape => "regex.escape": [Ty::Str] -> Ty::Str` và
  `JsonDecodeLines => "json.decode_lines": [Ty::Str] -> Ty::ResultListJsonErr`.
- `ty.rs`: thêm `ResultListJsonErr` + `sang_type` = `Result[list[Json], Error]` + `ten`.
- `dispatch/regex.rs`: `regex_lite::escape` (public, `regex-lite 0.1.9`);
  `dispatch/time_json.rs`: tách `lines()`, `trim()`, bỏ dòng trắng, `decode_strict_boc`
  từng dòng, lỗi `dòng N`; `helper.rs` thêm biến thể vào nhóm kiểu-trả.
- Test `test/std/regex_escape.vis` (rỗng, không meta, đủ meta, round-trip, Unicode) và
  `test/std/json_decode_lines.vis` (rỗng/whitespace, 6 kiểu Json, CRLF, lỗi dòng 2,
  hai giá trị cùng dòng, BOM). Sửa đếm `test/std` 76→78 và `stdlib_ty`/`stdid_tests`
  320→322 kèm lý do.
- Docs/count: `agent/API-STD.txt`, `docs/SPEC.md`, `COMPATIBILITY`, `CHEAT-SHEET`,
  `README`, `CHANGELOG`, `docs/thu-vien-chuan.md`, web.

### 3.2 ST-519b — tài liệu và web 322 hàm

- `docs/thu-vien-chuan.md`: mốc 322, bảng json/regex, mục NDJSON và `escape` có ví dụ.
- `web/guide/tra-cuu.html`: thêm 4 hàng còn thiếu (`json.decode_lines`, `list.slice`,
  `regex.escape`, `str.slice`), sửa count nhóm (json 14, list 33, regex 10, str 53),
  tổng 322; meta/lede/initial pill cập nhật. `web/index.html` 322.
- `SPEC` §8.3 mô tả biên `decode_lines` (dòng vật lý, all-or-nothing, BOM) và `escape`
  (19 meta); `COMPATIBILITY` ghi rõ 322 là main sau v0.4.0, release PAUSED.

### 3.3 ST-519c — `docs/cli.md`

- Sổ tay thực hành 12 mục: chạy, check JSON cho CI, test (filter/shard/jobs/repeat),
  fmt, doc, REPL, pkg, plugin WASI, cache/doctor/version, mã lỗi, mẫu CI tối thiểu.
- Trỏ từ `docs/README.md` và `docs/getting-started.md`; không thêm khối `vis` nên
  `doc-examples` giữ 31 khối.

## 4. Sổ nợ

- **Không đổi**: **250 = 11 mở / 234 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Sóng này không đóng nợ nào; các nợ hẹp #245/#248/#249/#250 giữ nguyên từ R132.
- Việc mới ghi nhận, chưa mở nợ: i18n chẩn đoán vẫn chờ quyết định mở sóng riêng;
  `fs.remove_all`/`http.get_json`/`map.entries` tiếp tục không làm (lý do ở VD-612).

## 5. Bất biến và quy trình

- 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 322` trên `main` (bản phát hành v0.4.0 vẫn 318); 1 dependency ngoài.
- Mỗi lát: `gate --fast` `ps`; `vis-diff` 100000 `lech=0` khi chạm runtime; gate `psvn`
  trước khi chốt sóng. Commit `[ST-00]` tách khỏi `[ST-519x]`; thông điệp tiếng Việt có dấu.
- Cây sạch sau commit báo cáo; không tiến trình nền.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới. Điều kiện mở lại
  Pha Phát hành (`VD-288`) vẫn cần clippy `--all-targets -D warnings` 3 OS + smoke soak
  1 chu kỳ 3 OS trước khi đóng băng mốc.
- **Tiếp theo gợi ý**:
  1. Nếu chủ dự án duyệt, mở sóng i18n chẩn đoán theo 3 pha ở `docs/chan-doan-da-ngu.md`.
  2. Tiếp tục nợ hẹp #245/#248/#249/#250 nếu ưu tiên soundness hơn tiện ích.
  3. Cân nhắc `json.decode_lines` bản streaming nếu có dữ liệu lớn (hiện all-or-nothing).
