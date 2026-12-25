<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R229: `v0.39.0` — `bytes.is_ascii_*` lớp phân loại và phát hành `0.x`

- **Round:** R229 (nối R228)
- **Mốc mã**: `78dc6bd52` (`[ST-00]` `VD-1102`/`ADR-070`, `QUEUE ST-1550..1552`); `7fa33b7e4` (`[ST-1550]` 6 vị từ ASCII lớp phân loại); `868216969` (`[ST-1551]` tài liệu 5 ngữ/reference 5 ngữ 654/35 + upgrade guide `0.38→0.39`); `78942aa6d`, `764b48e469ca585837eff503d67a99c19404bac9` (`[ST-1552]` chuẩn bị + chốt tài liệu phát hành = tag `v0.39.0`).
- **Ngày:** 2026-12-25
- **Trạng thái:** **`v0.39.0` ĐÃ PHÁT HÀNH HOÀN TẤT** (`VD-1056`/`VD-1102`/`VD-1103`): tag annotated `v0.39.0` object `c4b4f2d0fc24c2992802aa92003ea4b8358fddfe` trỏ `764b48e469ca585837eff503d67a99c19404bac9`; GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.39.0 14 asset ký Ed25519 (`SHA256SUMS` `1ce17194…`); tải lại verify 13/13 + E2E live PASS; web `build-20261226084218` healthy + live check 5 ngữ/reference 654/`bytes.is_ascii`/`std/time`/wasm `5a490ed9…`/`/healthz` PASS. Bản **additive**, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.39.0`**, không tag `1.0.0`; không retag `v0.1.0..v0.38.0`. Chuỗi phát hành `0.x` tiếp tục tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`).

## 1. Bối cảnh & phạm vi

Theo `VD-1102`/`ADR-070`, `v0.39.0` là bản additive trên nền `v0.38.0` (`API-STD = 648/35`): thêm 6 vị từ phân loại ASCII vào `std/bytes`, cùng quy ước bốn vị từ nhóm `v0.38.0` (không rỗng, mọi byte thuộc nhóm; rỗng ⇒ `false`; byte `>= 0x80` ⇒ `false`):

- `bytes.is_ascii_hexdigit(data: bytes) -> bool` — `0-9`, `A-F`, `a-f`.
- `bytes.is_ascii_lowercase(data: bytes) -> bool` — `a-z`.
- `bytes.is_ascii_uppercase(data: bytes) -> bool` — `A-Z`.
- `bytes.is_ascii_control(data: bytes) -> bool` — `0x00..=0x1F` hoặc `0x7F`.
- `bytes.is_ascii_graphic(data: bytes) -> bool` — `0x21..=0x7E` (không gồm space `0x20`).
- `bytes.is_ascii_punctuation(data: bytes) -> bool` — byte in được không phải chữ/số (`is_ascii_graphic && !is_ascii_alphanumeric`).
- Khớp Rust `u8::is_ascii_*`; nhị phân thật, không kênh lỗi, không trần mới; `API-STD = 654/35` (`273 Result + 68 Option + 313 không kênh`); bất biến khác giữ nguyên (`API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, dependency ngoại lệ ADR-043, giữ ghim `rusqlite =0.37.0`). Mở rộng `crates/vis-runtime/src/stdlib/dispatch/bytes/ascii_pred.rs` (46 dòng), `bytes.rs` 995 dòng, unit test `bytes/tests/st1550.rs` (49 dòng); max `src/` hiện tại `crates/vis-loader/src/cache.rs` 996 dòng (0 tệp >1000). Minh bạch sổ: ở commit tag `764b48e46`, `QUEUE` của `ST-1550..ST-1552` có `READY`; R229 ghi `status DONE` kèm `"queue": "READY"`, sổ lật `DONE` sau phát hành.

## 2. Kết quả theo lát

- **ST-1550** (`VD-1102`, `ADR-070`): triển khai 6 `BytesIsAscii*` trong `registry.rs`/`stdlib.rs`/`dispatch/bytes.rs` + mở rộng `ascii_pred.rs`, `API-STD = 654/35`; unit `dispatch::bytes` 25/25 (`st1550_is_ascii_class_predicates`: đối chiếu toàn bộ 256 byte cho 6 vị từ với `u8::is_ascii_*`, rỗng, mẫu trộn, biên `0x20`/`0x21`/`0x7E`/`0x7F`/`0x80`), E2E `stdlib_it::bytes` `st1550_bytes_is_ascii_class_parity` parity interp≡VM, `stdid_tests` 5/5 (`654/273/68/313`), `types_it` 66/66, `fmt_doc_v13` 23/23, `api_dong_bang` 3/3.
- **ST-1551** (`VD-1102`): README/docs overview 5 ngữ, `thu-vien-chuan`/`xu-ly-bytes-va-ma-hoa`, SPEC/COMPATIBILITY/CHANGELOG/VISUP, reference 5 ngữ + static web 654/35, upgrade guide `docs/vi/nang-cap-0.38-len-0.39.md`; `./vis-dev check` PASS.
- **ST-1552** (`VD-1056`/`VD-1102`/`VD-1103`): bump `0.39.0` (giữ ghim `rusqlite =0.37.0`), cache `0.39.0+v039-2026-12-25-0.39-bytes-is-ascii-class` + khoá ghim `5b02aec7a810743d6aaa898dfa3ea552c57ad9a57470b244c1676588bb1b03eb`, Pre-Freeze trên đúng commit phát hành, tag/push/Release/E2E, deploy web + live check; sổ/journal/báo cáo.

## 3. Bằng chứng cổng & phát hành

- **Pre-Freeze trên đúng commit phát hành `764b48e46`** (`/home/ps/vislogs/release-v0.39.0/`): `./vis-dev gate --fast` PASS ngay lần đầu (`gate-tag.log` `3b87a985…`); clippy `-D warnings` PASS (`clippy-tag.log` `4bb6c4b6…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`visdiff-100k.log` `5fa0c349…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `17e09bdd…`); `bin/vis-targets` PASS (`targets-wasm.log` `a78c20d5…`); `bin/vis-web-build --apply` PASS (wasm `5a490ed90ab96025b9e1c984a1bb65341d5e228692fa294c3907bda5270a4a00`, thô 4.691.878 B → sau strip 3.976.422 B, gzip-9 đóng gói 1.385.121 B, search-index `3.080.891 B` 215 tài liệu sha `eab0dee1…`; `web-build-tag.log` `1c1d02ce…`); `bin/vis-release-assets --self-test` PASS (`release-assets-selftest.log` `b8e82d09…`). **Chưa chạy soak 24h**; chưa fuzz HTTP/2/TLS.
- **3-OS full trên `764b48e46`**: Linux local PASS (gate/clippy/vis-diff/workspace/targets/web-build); macOS `mps` `bin/vis-gate-macos --full` PASS ngay lần đầu 5932/5932 (3 skipped), 227,6 s (`gate-macos-full.log` `6f021b74…`; đã dọn `/Users/mps/tmp/vis-*` trước khi chạy); Windows `psvn` full PASS (91 suite `test result: ok`, `WINDOWS_RC=0`; `gate-windows-full.log` `cf4429d6…`, `psvn` còn 50G trống).
- **Soak 10 vòng**: lần 1 (`soak-10.log` `18e06196…`, `SOAK_RC=1`) dừng ở gate-2 do flake `http_server::resp_bytes_nhi_phan_parity_hai_engine` (`http_server.rs:485`, `vm=false: server phải thoát 0`, left -1 right 0); giữ nguyên log; chạy riêng test **3/3 PASS** (`flake-resp-bytes-isolated.log` `9d4a7d96…`); chạy lại soak từ đầu **PASS 10/10 OK 1015 s** (`soak-10-rerun.log` `d4435e1d…`, `soak-10-rerun-stdout.log` `4110c96f…`; gate-1/2/3 + diff-1/2/3 `lech=0`, host 2/2, cache 2/2). Chưa có bản sửa gốc flake.
- **Fuzz ngắn**: parser 60 s 7.641.696 ca / 172.698.306 token 0 vi phạm (`fuzz-parse-60s.log` `3b24bef2…`), lex 30 s 3.084.288 ca / 55.526.183 token 0 hỏng (`fuzz-lex-30s.log` `ab52f94a…`), HTTP parser 60 s 3.988.562 ca, 0 vi phạm (`fuzz-http-60s.log` `62dab454…`). **Chưa chạy soak 24h**, chưa fuzz HTTP/2/TLS.
- **Asset & Release**: tag annotated `v0.39.0` object `c4b4f2d0fc24c2992802aa92003ea4b8358fddfe` trỏ `764b48e46`; build 4 host + VSIX `14fc0c03…`; ký Ed25519 14 asset (`release-assets.log` `20362114…`, `SHA256SUMS` `1ce17194…`, `channel-stable.json` `e85f7d85…`, `.sig` `257d21f8…`; archive Linux `5381374d…` 9.333.804 B, macOS arm `9d2bcb82…` 8.311.720 B, macOS x64 `fe1eb211…` 8.956.902 B, Windows `9aedaf2b…` 8.988.605 B); `sha256sum -c` 13/13 PASS (`release-check.log` `f5f04bb9…`); GitHub Release `Latest` 14 asset (`isDraft=false`, `isPrerelease=false`, `publishedAt 2026-12-25T23:41:57Z`), tải lại verify 13/13 + khớp local (`dl-verify.log` `f5f04bb9…`, `dl-diff.log` rỗng); E2E live cài `visup 0.39.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.39.0`, chạy thử `is_ascii_*` → `true`/`false`/`true`/`true`/`true`/`true`/`true`, `release e2e ok` (`live-release-e2e.log` `f5d30121…`).
- **Web**: deploy `build-20261226084218` (`web-deploy.log` `7c588e84…`), live check PASS (`web-live-check-0390.log` `cceac8ae…`): 5 ngữ home 200/23 chỗ `0.39.0`/0 chỗ `0.38.0`/có `is_ascii`, reference 5 ngữ `ViScript 0.39.0`/654/`bytes.is_ascii`/`std/time`, `/healthz {"ok":true}`, wasm sha `5a490ed9…` khớp local, search-index `3.080.891 B` sha `eab0dee1…` khớp local, docs/guide 5 ngữ 200 gồm `/docs/nang-cap-0.38-len-0.39` 200, redirect `/en/` + `/ko/`.

## 4. Non-goal & giới hạn trung thực

Chưa chạy soak 24h; fuzz dài 2–8h tham chiếu mã 0.16 (R206); chưa fuzz HTTP/2/TLS server. `std/bytes` không thêm charset/chuẩn hoá Unicode; `std/base64` không streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.38.0` giữ nguyên. Không tag `1.0.0` (`VD-1054`). Flake `resp_bytes_nhi_phan_parity_hai_engine` chưa có bản sửa gốc; đã lưu log + isolated 3/3 + rerun 10/10 PASS.

## 5. Tệp thay đổi chính

`crates/vis-hir/src/stdlib/registry.rs`; `crates/vis-runtime/src/stdlib/{stdlib.rs,dispatch/bytes.rs,dispatch/bytes/ascii_pred.rs,dispatch/bytes/tests.rs,dispatch/bytes/tests/st1550.rs,stdid_tests.rs}`; `crates/vis-types/tests/types_it/stdlib_ty.rs`; `crates/vis-cli/tests/{cli_it/fmt_doc_v13.rs,cli_it/st289_version.rs,stdlib_it/bytes.rs}`; `crates/vis-conformance/tests/misc_api_it/version_workspace.rs`; `crates/vis-loader/src/cache.rs`; `agent/API-STD.txt`; `docs/adr/ADR-070-bytes-is-ascii-class.md`; docs 5 ngữ/reference 5 ngữ/SPEC/COMPATIBILITY/CHANGELOG/VISUP/upgrade guide `docs/vi/nang-cap-0.38-len-0.39.md`; `web/server/static/*/{index.html,guide/reference.html,guide/mini-game.html}`; `README*.md`; `agent/{ACTIVE,STATE,ROADMAP,BOI-CANH-NHANH,QUEUE,DECISIONS,DECISIONS-INDEX}.md`; journal `2026-12-25-v0.39.0-release.md`.

## 6. Việc tiếp theo

Chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28** (`VD-1056`): nếu còn thời gian, tiếp tục chu kỳ `v0.40.0` với lát nhỏ an toàn; chốt `VD`/ADR trước khi làm, chạy Pre-Freeze đầy đủ rồi phát hành; không tag `1.0.0`, không retag tag cũ, không tuyên bố khống. Trước mốc dừng phải tổng kết trung thực và dừng.
