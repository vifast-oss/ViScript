<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R199: Sóng 0.11-1 — Chốt tài liệu Việt-first giữ 5 ngữ, cấu trúc docs/vi|en|ja|zh|ko + archive, phát hành cuối `v0.11.0`

- **Round:** R199 (nối R198)
- **Mốc mã:** `504e63aeb` (`[ST-1280]` website Việt-first 5 ngữ + giữ bỏ pipeline Markdown trùng lặp), `17a5d5d9` (`[ST-1281]` tài liệu Việt-first 5 ngữ + cấu trúc docs + archive), `[ST-00]` `538e1abba` chốt sổ VD-942/943
- **Ngày:** 2026-12-18
- **Trạng thái:** `ST-1280`..`ST-1283` **DONE**; `v0.11.0` phát hành local (tag annotated `v0.11.0` dời sang commit cuối); `blocked: []`.

## 1. Bối cảnh & phạm vi

Theo chốt của chủ dự án (vai trò A0 + A2, `VD-942`): giữ **tiếng Việt là ngôn ngữ gốc/chuẩn** vì
code, test, tài liệu, đội ngũ và người dùng hiện tại đều tiếng Việt; **vẫn giữ tiếng Nhật, Trung, Hàn**
cùng bản tiếng Anh lõi; cấu trúc lại tài liệu cho gọn; giữ các tối ưu kiến trúc web của Sóng 0.11-0.
Không đổi bề mặt công khai: `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`,
`VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 4`, `Value 32B`, 0 `unsafe`, 0 dep Cargo mới, không
`vis migrate`. Chẩn đoán compiler vẫn mặc định `vi`.

## 2. Kết quả

- **`ST-1281` (`17a5d5d9`)** — `README.md` trở lại tiếng Việt; `README.en.md` là bản tiếng Anh; giữ
  `README.ja.md`/`README.zh.md`/`README.ko.md`. `docs/README.md` là mục lục chuẩn tiếng Việt; toàn
  bộ hướng dẫn tiếng Việt gom vào `docs/vi/`; bộ lõi 4 tài liệu mỗi ngữ ở `docs/en/`, `docs/ja/`,
  `docs/zh/`, `docs/ko/`; tài liệu lịch sử (nâng cấp cũ, runbook phát hành cũ, launch) vào
  `docs/archive/`; viết lại `docs/vi/nang-cap-0.10-len-0.11.md` bằng tiếng Việt; cập nhật toàn bộ
  liên kết nội bộ, `CHANGELOG.md`, `COMPATIBILITY.md` §4.4, `SPEC.md`, `VISUP.md`, VS Code/web README.
- **`ST-1280` (`504e63aeb`)** — website trở lại mặc định tiếng Việt: `/` tiếng Việt, `/en/`, `/ja/`,
  `/zh/`, `/ko/` giữ đủ 5 bản dịch; đoán ngôn ngữ cookie > IP > trình duyệt, mặc định cuối `vi`;
  giữ bản vá deploy kiểm wasm HTTP 200 + magic `0061736d`; giữ phân tích kiến trúc 0.11.0:
  xoá `web/server/lib/markdown.vis`, `content.vis`, `markdown-smoke.vis` và 15 tệp
  `content/<lang>/guide/*.md`; `ssr.vis` chỉ chèn code + JSON-LD + i18n; `test/web-sync-check.py`
  kiểm trực tiếp HTML tĩnh 5 ngữ.
- **`ST-1282` (`17a5d5d9`)** — đồng bộ tài liệu phát hành `0.11.0` Việt-first 5 ngữ;
  `bin/vis-state-check` cập nhật anchor mới (`docs/vi/*`, `docs/en/*`, `docs/README`, web paths 5 ngữ);
  `test/doc-examples/doc_examples.py` quét `docs/*.md` + `docs/vi/*.md` (37 khối), bỏ 11 fixture
  của bản English-first; `readme-examples` trở lại danh sách `README.md` + `README.en.md` + ja/zh/ko.
- **`ST-1283`** — Pre-Freeze local lại, cổng xanh (bằng chứng §3), dời tag annotated local `v0.11.0`
  sang commit cuối; không push remote; giữ lịch sử `v0.1.0..v0.10.0`.

## 3. Bằng chứng cổng

- Các kiểm nhẹ trên cây cuối: `vis-docs-check` **PASS** (1252 liên kết/173 tệp);
  `web-sync-check` **PASS** (5 ngữ, reference 461 hàm); `doc-examples` **PASS** (37 khối);
  `readme-examples` **PASS** 55/55; `vis test web/server/lib` **PASS** 10/10;
  `report-check --all` **PASS** (196 báo cáo, 1681 hàng QUEUE phủ đủ); `vis-vscode-check` OK.
- `./vis-dev gate --fast`: **PASS** `EXIT=0` (`/home/ps/vislogs/gate-v011-vi.log`, sha256 `48e22c3bbf9996b5887acc62736a6dd6b3c35ecf6e6bc9b2a0a018880eb65b02`; doc-examples 37 khối, readme-examples 55/55, L0 test OK, examples-smoke OK, web-lessons 145/145).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **PASS** `lech=0` (100000 chương trình, 94611 chạy, 80,2s; `/home/ps/vislogs/visdiff-v011-vi.log`, sha256 `51a53408b490a7b001429dbf719c0c2779b1f5af996b219a1ec6398bcb6c695e`).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** `EXIT=0` (`/home/ps/vislogs/clippy-v011-vi.log`, sha256 `babbba4e94a0a092e9c54359b303c8aeeb4fa8447a0bdd100a19903d5e74e9d6`).
- `bin/vis-targets`: **PASS** `EXIT=0` (`/home/ps/vislogs/targets-v011-vi.log`, sha256 `3d0379364aa6b0e8632ba9f5e568f8d083b97f0588a19e487e997cf6b0dfb91a`).
- WASI: `bin/vis-wasm-suite --build --runtime node` **30/30** (`/home/ps/vislogs/wasi-suite-v011-vi.log`, sha256 `1b0e94f0de6e8e0f9bfc8ce8c29d1efeab388798b8819665254b14e6a94dab0b`); `bin/vis-wasm-sem --runtime node` **390/390 coverage 100%** (`/home/ps/vislogs/wasi-sem-v011-vi.log`, sha256 `3df4ce362cae5e755afe2e0f60b98bebc71bbfdf718ba49462b3c4086a4812a9`).
- `bin/vis-web-build --apply`: **PASS** `EXIT=0` (`/home/ps/vislogs/web-build-v011-vi.log`, sha256 `d84d657292c13c3dee293aef72e7371d7c6f5058c0892628897c4e69f48d17e0`; wasm `a7cf1cece8c5b815ddc52edc7af8cdd115326229d3a35e7a4307e697f222afab`, gzip-9 `2.013.263 B`, 5 ngữ × 108 khoá, 29 bài, link nội bộ đạt, `node --check` đạt).

## 4. Phát hành, tag & kiểm chứng

- Tag annotated local `v0.11.0` trỏ commit cuối của `R199` (dời từ tag tạm của Sóng 0.11-0, chưa từng
  push); giữ lịch sử `v0.10.0` và các tag cũ, không retag `v0.1.0..v0.10.0`.
- `vis --version` = `vis 0.11.0`; `visup --version` = `visup 0.11.0`; cache bytecode nhãn
  `0.11.0+v011-2026-12-18-0.11-docs-en-cleanup`, khoá `37b605fd…`.
- Web `dist` build lại theo bố cục Việt-first 5 ngữ; không push remote trong phiên này; không tuyên bố
  tạo GitHub Release/asset nếu không thực hiện.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `Value 32B`, `VBC1 VERSION = 2`, `LOCK_PHIEN_BAN = 4`,
`API-STD = 461/29`, `API-CODES = 59`, R8 `37/40`, max `src/` 883 dòng (`vis-up/src/self_cmd.rs`),
`1681` hàng QUEUE (cuối `ST-1283` DONE), `VD-01..VD-943` (932 mục), tag local `v0.11.0`.
Báo cáo `R199-viscript.{md,json}` + license, journal `2026-12-18-v0.11.0-release.md`.

## 6. Còn lại & bước kế

- Tiếp tục giữ 5 bộ tài liệu lõi đồng bộ (`vi` chuẩn, `en`, `ja`, `zh`, `ko`); khi thêm hướng dẫn
  Việt mới đặt trong `docs/vi/` và trỏ từ `docs/README.md`.
- Các nợ cũ ngoài phạm vi 0.11.0 vẫn mở: MEDIUM TOCTOU symlink đọc fsio, NIT top-level HIR LSP,
  VSIX pack/verify cần `vscode-languageclient` node_modules.
- Đích kế tiếp: `1.0.0` khi có kế hoạch/duyệt A0 tiếp theo; giữ nguyên hợp đồng công khai đã đóng băng.
