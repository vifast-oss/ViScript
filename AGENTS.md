# AGENTS.md — luật gốc repo ViScript

**ST-171 (VD-165/VD-179 §4)**: repo này là bản tách của cây `viScript/` + `docs/` khỏi ViFastOs.
Gốc repo là cây ViScript (`crates/`, `bin/`, `test/`, `agent/`, `docs/`, `Cargo.toml`), không còn tiền tố
`viscript/`. Luật chung của ViFastOs (`AGENTS.md` gốc, `docs/QUYET-DINH-sau-review.md`) vẫn áp nhưng
phần ViScript tự chứa nằm ở tệp này.

## 1. Thứ tự nguồn sự thật

1. **Code + test** trong repo: crate biên dịch được, golden, fuzz, TAP.
2. **SPEC**: [`docs/SPEC-lex.md`](docs/SPEC-lex.md) và [`docs/SPEC.md`](docs/SPEC.md); sửa **chỉ** qua Agent 0.
3. [`agent/DECISIONS.md`](agent/DECISIONS.md) — `VD-01` trở đi (chỉ đọc phần liên quan/đuôi; tệp rất lớn).
4. Tài liệu thiết kế [`docs/ViScript-thiet-ke.md`](docs/ViScript-thiet-ke.md) — tham chiếu.

QD thắng tài liệu thiết kế; khi mâu thuẫn ưu tiên code + test đã xanh.

## 2. Quy trình hiện hành: Agent 0 + Agent 2 (`VD-279` tinh gọn bởi `VD-944`, chốt `VD-945`)

- **Agent 0 (Architect)**: chủ dự án/agent chỉ tư duy, **không cần đọc repo**. Chốt SPEC, ngữ nghĩa, API,
  phạm vi, phát hành; nhận **một tệp bàn giao tự chứa** (dán vào chat):
  [`agent/BOI-CANH-NHANH.md`](agent/BOI-CANH-NHANH.md) cho bối cảnh hiện hành, hoặc
  [`agent/MAU-BAN-GIAO-A0.md`](agent/MAU-BAN-GIAO-A0.md) cho một đợt việc. Agent 0 chỉ trả lời quyết định/
  phiếu chọn; không tự sửa repo. Khi Agent 0 có repo ghi trực tiếp, vẫn tách commit `[ST-00]` khỏi `[ST-###]`.
- **Agent 2 (Builder)**: phiên thực thi đọc repo, viết mã/test/tài liệu, chạy cổng thật, tách commit, cập nhật
  sổ và báo cáo. Một phiên kiêm nhiệm cả hai vai vẫn phải tách commit `[ST-00]` (docs/sổ/agent) khỏi
  `[ST-###]` (mã/test) và nghiệm thu bằng cổng máy tái lập được.
- **Agent 1 (Gatekeeper) đã nghỉ.** Không còn bước duyệt tay Agent 1; cổng máy thay thế (mục 4).
- **Agent 0 chỉ nhận chat-only handoff một tệp** (`agent/BOI-CANH-NHANH.md` cho bối cảnh hiện hành,
  `agent/MAU-BAN-GIAO-A0.md` cho một đợt việc). **`antigravity-planner`/`agy` không phải Agent 0**
  (`VD-945`): chỉ gọi `agy` khi chủ dự án yêu cầu rõ, mặc định `helium-xhigh`/`gemini-helium-xhigh`, bắt buộc ghi model thực tế, kết quả
  chỉ là ý kiến tham khảo không được ghi thành quyết định; không có mặc định/fallback ngầm cho vai Agent 0.
- **Subagent**: fleet Beam/Iceman đã bỏ (model free không còn; cấm `opencode-go/iceman-contributor-free`).
  Task cơ học phiên chính tự làm; task kiến trúc nhạy cảm có thể nhờ 1–2 subagent đọc-only nếu có model
  phù hợp, nhưng **không bắt buộc** và kết luận cuối luôn dựa trên A/B + cổng do phiên chính chạy.
- **Commit**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) viết **tiếng Việt có dấu UTF-8**,
  rõ nghĩa, không viết tiếng Việt không dấu. Nhánh làm việc `plan/<ten>`; merge `--ff-only` rồi xoá nhánh
  theo `VD-288`. Không retag tag đã phát hành `v0.1.0..v0.10.0`; tag chưa push chỉ dời khi Agent 0 chốt.

## 3. Tài liệu, website và cấu trúc nguồn

- **Ngôn ngữ**: tiếng Việt là ngôn ngữ gốc/chuẩn (`README.md`, `docs/README.md`, `docs/vi/`); giữ đủ
  tiếng Anh (`README.en.md`, `docs/en/`), Nhật (`docs/ja/`), Trung (`docs/zh/`), Hàn (`docs/ko/`).
  Lịch sử nằm ở `docs/archive/`.
- **Website một nguồn**: guide web (`tour`, `getting-started`, `common-errors`) là Markdown tại
  `docs/<lang>/guide/<slug>.md` — nguồn duy nhất cho GitHub và website. Server render động bằng
  `web/server/lib/{content,markdown,ssr}.vis` vào shell `web/server/static/templates/guide.html`, fallback
  `vi` khi thiếu bản dịch. **Không** tạo lại HTML nội dung guide tĩnh hay `static/content/<lang>/guide/*.md`.
- **HTML chỉ cho layout/app**: trang chủ, `playground`, `guide/mini-game`, `guide/reference` (sinh từ API).
- **Chỉ thị Markdown thân thiện GitHub**: dùng `<!-- vis:example id="..." -->`,
  `<!-- vis:embed title="..." -->` hoặc fence `vis embed`; không dùng `:::example{...}`.
- **Thêm ngôn ngữ tài liệu**: thêm `docs/<lang>/guide/*.md`, `web/server/i18n/<lang>.json` cùng tập khóa,
  và một mục trong `web/server/i18n/languages.json` — không sửa renderer. Build sinh
  `dist/languages.json` + `dist/i18n.json`; deploy chép `docs/` (`DOCS_DIR=/app/docs`).
- **Tài liệu điều khiển**: đọc [`agent/ACTIVE.md`](agent/ACTIVE.md) → [`agent/ROADMAP.md`](agent/ROADMAP.md)
  → [`agent/BOI-CANH-NHANH.md`](agent/BOI-CANH-NHANH.md) → báo cáo mới nhất trong `agent/reports/`.
  **Luật đọc sổ lớn (`VD-945` Q4): KHÔNG nạp toàn bộ `agent/QUEUE.md`, `agent/DECISIONS.md`,
  `agent/SO-NO.md`**; chỉ đọc phần đuôi hoặc tra theo ID liên quan. Lịch sử tra `agent/archive/INDEX.md`;
  không sửa `agent/archive/**` (`VD-142`).
- **Mọi khối mã `vis`** trong tài liệu thiết kế phải parse được (kiểm bằng `./vis-dev doc-examples`), trừ
  danh sách trong [`docs/doc-examples-allow.txt`](docs/doc-examples-allow.txt).

## 4. Lệnh và cổng

```bash
./vis-dev check             # fmt + clippy + luật R1..R11 + self-test + build + doc-examples/readme/web-sync
./vis-dev gate --fast       # cổng bắt buộc cuối mỗi task (check + L0 test + smoke + web-lessons)
./vis-dev nightly           # gate --fast + fuzz parser + vòng tròn fmt
./vis                     # chạy `vis` từ workspace
```

- Mỗi lát: `./vis-dev gate --fast`; chạm compiler/runtime/VM/loader/run-path: thêm
  `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`).
- Cuối sóng/lớp kiến trúc: `cargo clippy --workspace --all-targets -- -D warnings`, `bin/vis-targets`,
  WASI smoke; cổng web gồm `bin/vis-web-build --apply`, `test/web-sync-check.py`, `bin/vis-docs-check`,
  `bin/vis-state-check`, `test/report/check_report.py --all`.
- Chế độ phát triển kiến trúc (`VD-289`): **không** chạy soak 4h/24h, fuzz 8h hay lặp 3× full gate.
  Khi mở Pha Phát hành mới phải chạy Pre-Freeze 3-OS/clippy/soak theo `VD-288` trước khi tuyên bố phát hành đủ.
- `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `docs/README.md` và web anchors được máy kiểm
  bởi `bin/vis-state-check`; cập nhật đồng bộ khi đổi số liệu/bản phát hành.

## 5. Bất biến & kỷ luật kỹ thuật

- **Không** thêm/xoá/đổi chữ ký `std/<module>` nếu chưa có VD: `API-STD = 565/34`, `API-CODES = 59` (5 ngữ),
  catalog `MsgId::Catalog` 631 mẫu 5 ngữ, `VBC1 VERSION = 2`, `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`),
  `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `size_of::<Value>() == 32`; **không `vis migrate`**.
- **0 `unsafe`**, **0 dependency Cargo ngoài mới** (ngoại lệ lịch sử `regex-lite` — ADR; và `signal-hook-registry` kéo bắc cầu bởi feature `tokio/signal` theo `ADR-043`/`VD-1032`).
- **R1**: tệp nguồn viết tay ≤ 1500 dòng; hiện 0 tệp `src/` > 1.000 dòng (max 971 dòng `time_json.rs`). **R8**: `crates/vis-cli/tests` ≤ 15,
  tổng tệp `.rs` cấp 1 trong `crates/*/tests/` ≤ 40 (hiện 37/40); ca tích hợp mới đặt trong `tests/<domain>/` + `#[path]`
  ở aggregator sẵn có, không tạo tệp cấp 1 mới nếu chưa được duyệt.
- **R7**: không commit log/txt > 50 KB trong `agent/JOURNAL/`; log nặng ghi ra ngoài repo (`/home/ps/vislogs/`).
- Không sửa lịch sử/tag đã phát hành; không push khi chưa đủ điều kiện phát hành. Uỷ quyền push hiện hành
  (chủ dự án, 2026-12-18): sau khi bản phát hành đạt đủ cổng Pre-Freeze/điều kiện Q0-B, phiên chính được
  push `main` + tag annotated của bản đó (push thường, không `--force`; chỉ bổ sung tag phát hành chưa đẩy
  còn thiếu, không retag `v0.1.0..v0.10.0`), ghi quyết định vào sổ và báo cáo.

## 6. Điều phối chi phí & giờ (ngắn)

- Ưu tiên làm việc/refactor vào giờ thấp điểm DeepSeek; giờ cao điểm chỉ giữ chạy nặng 0-LLM (soak/fuzz/
  full gate) và không mở vòng lặp LLM polling trạng thái nền.
- Nạp tài liệu vừa đủ: `ACTIVE.md` + `BOI-CANH-NHANH.md` + đuôi `QUEUE`/`DECISIONS` liên quan; tránh nạp
  toàn tệp lớn để tiết kiệm ngữ cảnh và giữ prompt cache ổn định.
- Task cơ học (sửa link, checker, format, gom bảng) dùng model nhanh/rẻ; bài toán kiến trúc/hệ kiểu/VM/
  bảo mật cần suy luận sâu hơn.

## 7. Khi bắt đầu việc mới

1. Đọc `agent/ACTIVE.md` + `agent/BOI-CANH-NHANH.md` + phần cuối `agent/QUEUE.md`/`agent/DECISIONS.md` liên quan.
2. Xác định có cần Agent 0 quyết không; nếu có, tạo/cập nhật gói bàn giao theo `agent/MAU-BAN-GIAO-A0.md`.
3. Tạo nhánh `plan/<việc>`, làm thay đổi nhỏ nhất, viết/cập nhật test và tài liệu tương ứng.
4. Chạy `./vis-dev gate --fast` (và `vis-diff` nếu chạm lõi), tách commit `[ST-###]`/`[ST-00]`, cập nhật sổ,
   merge `--ff-only`, xoá nhánh; báo cáo ngắn gọn kèm bằng chứng đo được.
