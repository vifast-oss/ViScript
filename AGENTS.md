# AGENTS.md — repo ViScript (luật gốc)

**ST-171 (VD-165/VD-179 §4)**: repo này là **bản tách** của cây `viscript/` + `docs/` khỏi
`ViFastOs`. Gốc repo **là** cây ViScript (`crates/`, `bin/`, `test/`, `agent/`, `docs/`,
`Cargo.toml`), không còn tiền tố `viscript/`.
Luật chung của `ViFastOs` (`AGENTS.md` gốc, `docs/QUYET-DINH-sau-review.md` — **QD**) **vẫn áp** nhưng
nay nằm ở repo `ViFastOs`; tệp này giữ phần ViScript tự chứa.

## 1. Thứ tự nguồn sự thật (áp cho ViScript)

1. **Code + test** trong repo này: crate biên dịch được, golden, fuzz, TAP.
2. **`SPEC`** — [`docs/SPEC-lex.md`](docs/SPEC-lex.md) (từ vựng + EBNF tự chứa) và `SPEC.md` (do ST-02a/ST-02b sinh); sửa **chỉ** qua Agent 0.
3. [`agent/DECISIONS.md`](agent/DECISIONS.md) — VD-01 trở đi; số mới nhất: `grep -o 'VD-[0-9]\+' agent/DECISIONS.md | sort -t- -k2 -n | tail -1` (QD §7, các câu Q1..Q5 của SPEC-lex, và các chỗ văn phạm chế độ lệnh/vis-fmt/vis-diag cần chốt).
4. Tài liệu thiết kế [`docs/ViScript-thiet-ke.md`](docs/ViScript-thiet-ke.md) — tham chiếu.

QD thắng tài liệu thiết kế.

## 2. Tài liệu và điều khiển

| Tệp | Vai trò |
|---|---|
| [`docs/ViScript-thiet-ke.md`](docs/ViScript-thiet-ke.md) | thiết kế đầy đủ (9.4 bảng xung đột chế độ lệnh, 14 cấu trúc crate, 20 quy trình, 22 quyết định) |
| [`docs/SPEC-lex.md`](docs/SPEC-lex.md) | đặc tả từ vựng + EBNF tự chứa — sản phẩm của **ST-02a** |
| [`agent/QUEUE.md`](agent/QUEUE.md) | mọi vòng; trạng thái từng task là nguồn duy nhất về tiến độ |
| [`agent/DECISIONS.md`](agent/DECISIONS.md) | VD-01 trở đi; số mới nhất: `grep -o 'VD-[0-9]\+' agent/DECISIONS.md | sort -t- -k2 -n | tail -1` |
| [`agent/STATE.md`](agent/STATE.md), [`agent/BLOCKED.md`](agent/BLOCKED.md) | trạng thái + chặn (Agent 2 ghi) |
| `agent/JOURNAL/`, `agent/reports/` | nhật ký ngày, `R<n>-viscript.md` + `.json` |

## 3. Trạng thái duyệt hiện tại

**Trạng thái dòng ViScript**: không ghi ở tệp này. Đọc theo thứ tự: `agent/ROADMAP.md` (8 hạng mục × mức thật), báo cáo mới nhất `ls agent/reports/ | sort -V | tail -1`, rồi `agent/QUEUE.md`. Tệp luật không chứa số đếm (số vòng, số test, VD mới nhất) để không lỗi thời.
**Uỷ quyền push phát hành (chủ dự án, 2026-12-18; áp dụng từ `v0.10.0` trở đi)**: sau khi **bất kỳ** bản phát hành nào đạt đủ cổng Pre-Freeze/điều kiện Q0-B, phiên chính được phép **push ngay** `main` + tag annotated của bản phát hành đó (và mọi tag phát hành chưa đẩy còn thiếu như `v0.9.0`/`v0.10.0`) lên `origin` trong cùng đợt (push thường, không `--force`, không retag `v0.1.0..v0.9.0`); ghi quyết định vào `agent/DECISIONS.md` và báo cáo `R<n>`.
**Quy trình hiện hành**: **VD-279** (mở rộng VD-119/VD-137) — phân vai theo quyền hạn (`Architect`/`Agent 0`, `Builder`/`Agent 2`, `Gatekeeper`/`Agent 1`), độc lập môi trường: Agent 0 có repo ghi trực tiếp commit `[ST-00]` và đẩy lên `origin`; Agent 0 chỉ trò chuyện dùng khuôn dán nguyên văn `VD-119`; một tác nhân kiêm nhiệm cả 3 vai vẫn phải tách riêng commit `[ST-00]` khỏi `[ST-###]` và nghiệm thu bằng cổng máy tái lập được.
**Quy ước thông điệp commit**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), rõ nghĩa, không viết tiếng Việt không dấu.

## 4. Lệnh

```bash
./vis-dev check             # fmt + clippy + luật R1..R4 + self-test + build + doc-examples
./vis-dev gate --fast       # cổng bắt buộc cuối mỗi task ViScript (check + L0 test)
./vis-dev nightly           # gate --fast + fuzz parser + vòng tròn fmt
./vis                   # chạy `vis` từ workspace
```

`bin/vis-linux` (đồng bộ + chạy trên host Linux) và `bin/vis-remote` (chạy một lệnh trên
`mps`/`psvn`; máy chủ đạo **`ps`** chạy tại chỗ — ST-259) vẫn dùng được; danh sách đồng bộ là
`SYNC_DIRS`/`SYNC_FILES` ở đầu `bin/vis-linux`.

## 5. Điều độ Công việc theo Khung giờ DeepSeek (`VD-287`)

Mục tiêu: **tối ưu 50% chi phí token** và giữ thông lượng máy 24/7 bằng cách tách tuyệt đối
**chạy nặng tự trị (0 token LLM)** vào giờ cao điểm và **phát triển / refactor** vào giờ thấp điểm.

### Khung giờ chuẩn (theo lịch chính thức DeepSeek API — nguồn gốc là **UTC**)

| Chế độ | Khung giờ **UTC** | Quy đổi **JST (UTC+9)** | Quy đổi **ICT / VN (UTC+7)** | Giá token | Loại việc bắt buộc |
|---|---|---|---|---|---|
| **Cao điểm 1** *(3h, T2–T6)* | `01:00–04:00` | `10:00–13:00` | `08:00–11:00` | **2×** | **Chỉ chạy nặng 0-LLM**: `vis-gate-macos`/`windows --full` ×3, VM watchdog 2h (`fuzz_mutate`), fuzz parser 3h, verifier 100M, `vis-diff` 5×100k |
| **Thấp điểm trưa** *(2h, T2–T6)* | `04:00–06:00` | `13:00–15:00` | `11:00–13:00` | **0,5×** | Đọc kết quả log Khung 1, vá lỗi ngắn / refactor gọn, chuẩn bị commit sạch & xếp job 4h cho Cao điểm 2 |
| **Cao điểm 2** *(4h, T2–T6)* | `06:00–10:00` | `15:00–19:00` | `13:00–17:00` | **2×** | **Chỉ chạy nặng 0-LLM**: soak **4h** `psvn` (Windows) & `mps` (macOS), fuzz parser **4h** (`ps`), duy trì soak **24h** nền trên `ps` |
| **Thấp điểm chính** *(15h, T2–T6)* | `10:00–01:00` | `19:00–10:00` | `17:00–08:00` | **0,5×** | **Phát triển tính năng, refactor kiến trúc đa luồng (`W1..W4`)**, viết test mới, code review, tổng hợp báo cáo `R<n>` |
| **Cuối tuần & lễ TQ** *(63h liên tục)* | T6 `10:00` → T2 `01:00` | T6 `19:00` → T2 `10:00` | T6 `17:00` → T2 `08:00` | **0,5×** | Toàn thời gian thấp điểm — ưu tiên phát triển tính năng & refactor lớn, kết hợp soak 24h chạy nền song song |

*(Lưu ý: ngày lễ công cộng Trung Quốc cả ngày là thấp điểm theo quy định DeepSeek API; mốc giờ trên tính theo UTC, không đổi theo mùa.)*

### Quy tắc vận hành bắt buộc cho Agent 2

1. **T−5 phút trước giờ Cao điểm** (`00:55` / `05:55 UTC`): hoàn tất chỉnh sửa hiện tại, commit gọn (không bỏ dở biên dịch, **không** kill tiến trình nền đang chạy), kích hoạt **một** chuỗi lệnh nặng tự trị (`nohup`/`tmux`, ghi log ra ngoài repo `/home/ps/vislogs/` kèm `sha256sum` ở cuối), rồi **dừng gọi LLM** cho đến đầu khung thấp điểm kế tiếp.
2. **Trong giờ Cao điểm**: **cấm** mở phát triển tính năng/refactor mới bằng LLM và **cấm** vòng lặp LLM polling trạng thái tiến trình nền (`sleep` + gọi lại đốt token). Nếu đang dở tác vụ code lúc chạm giờ cao điểm ⇒ commit checkpoint sạch vào nhánh làm việc, ghi ngắn vào `agent/JOURNAL/`, chuyển máy sang chạy tải nặng không LLM.
3. **Trong giờ Thấp điểm**: tập trung tối đa cho thiết kế, viết mã, sửa lỗi, refactor và tổng hợp báo cáo. Khi đọc log từ đợt chạy nặng, chỉ đọc dòng kết luận cuối + `sha256` để tiết kiệm ngữ cảnh.
4. **Tối ưu Prompt Cache & Chọn tầng mô hình**:
   - Chỉ nạp `agent/ACTIVE.md` + phần đuôi liên quan của `agent/QUEUE.md`/`agent/DECISIONS.md` (**không** đọc toàn tệp > 350 KB mỗi lượt) để giữ prefix ổn định và đạt tỷ lệ cache-hit tối đa.
   - Tác vụ cơ học (chia tệp, sửa import, `fmt`/clippy, gom bảng báo cáo, kiểm R1..R9) ưu tiên mô hình nhanh/rẻ (`deepseek-flash`); chỉ dùng mô hình suy luận sâu (`deepseek-v4-pro`) cho bài toán kiến trúc, hệ kiểu, VM/async và bảo mật (`openat2`/`statat`).

## 6. Quản trị Nhánh, Worktree & Đóng băng Mốc Nghiệm thu (`VD-288`)

1. **Vòng đời Nhánh & Worktree (chống phình nhánh/đĩa)**:
   - Ngay sau khi nhánh `plan/*` đã merge vào `main` (hoặc ngay sau khi Agent 0 duyệt `DONE`), **bắt buộc dọn trong vòng 24h**: kiểm tra không còn tiến trình chạy & `status` sạch → `git worktree remove <wt>` → `git branch -d <branch>` (dùng `-d` thường) → `git push origin --delete <branch>` → `git fetch --prune` & `git worktree prune`.
   - **Trần thường trực**: tối đa **≤ 8 worktree** hoạt động cùng lúc (`W1..W4` + QA/soak); **0 nhánh `plan/*` đã merge** tồn đọng trên `origin` quá 24h; chạy `bin/vis-gc-targets` định kỳ giữ đĩa trống > 10 GB.
   - **Không tạo/push nhánh dài ngày chỉ cho 1 tệp journal trung gian**: nhật ký QA sau khi merge/cherry-pick vào `main` thì xóa nhánh ngay; nháp chưa chốt lưu tại `/home/ps/vislogs/` (luật R7). Nhánh chưa merge chỉ được xóa sau khi kiểm `git cherry -v main` + `git diff --name-only main...<branch>` xác nhận không mất mã sản phẩm và không cắt đứt tham chiếu trong `agent/reports/R<n>-viscript.{md,json}`.
2. **Chế độ Cổng theo Giai đoạn (`VD-289` — Phát triển Kiến trúc vs Phát hành)**:
   - **Chế độ hiện hành — Phát triển Kiến trúc (`VD-289`)**: ưu tiên tối ưu kiến trúc, **không** chạy soak 4h/24h, **không** chạy fuzz 8h, **không** lặp 3× full gate. Cổng bắt buộc mỗi lát là `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0` nếu chạm compiler/runtime/VM); cuối mỗi Sóng chạy 1× `cargo clippy --workspace --all-targets -- -D warnings` (3 OS) + `bin/vis-targets` + WASI smoke.
   - **Khi mở lại Pha Phát hành (`Pre-Freeze 3-OS`, `VD-288`)**: trước khi đóng băng mốc `H` cho soak dài mới bắt buộc `clippy --all-targets -D warnings` 3 OS + **smoke soak 1 chu kỳ** 3 OS + tách `[ST-00]` docs-only khỏi `H_code`.
3. **Luật R8 chống phình Test Binary (`VD-290`)**:
   - Giữ trần cứng `crates/vis-cli/tests ≤ 15` và tổng số tệp `.rs` cấp 1 trong toàn workspace (`crates/*/tests/`) `≤ 40`.
   - **Mọi ca test tích hợp mới bắt buộc đặt vào thư mục con `tests/<domain>/` + khai `#[path]` trong aggregator cấp 1 đã có**; cấm tạo tệp `.rs` cấp 1 mới trừ khi bắt buộc cách ly process đo tài nguyên (như `worker_leak_it.rs`) kèm lý do rõ ở đầu tệp và được Agent 0 duyệt (hoặc gộp 1 binary cũ tương ứng).

## 7. Cơ chế Subagent Cặp đôi Beam + Iceman (`VD-511`, cập nhật fallback `VD-929`)

> **Fallback 2026-12-17 (`VD-929`)**: **cấm dùng `opencode-go/iceman-contributor-free`** (lỗi, chủ dự án đã huỷ); provider `opencode-go` hiện không còn `muse-ember-1.1-free` và chỉ còn `opencode-go/subq-savant-1.4-free` là model free dùng được. Khi đó: task cơ học (sửa docs/link/checker, tách tệp thường) do phiên chính tự làm; task kiến trúc/nhạy cảm (`vis-core::parse`, di trú `vis-host-native`, tách `vis-vm`/`fast_ops`/`fast_exec`) giao **1–2 subagent đọc-only `subq-savant-1.4-free`** khảo sát call-site/rủi ro biên, **phiên chính đóng vai đối chiếu độc lập thứ 2** bằng A/B + `vis-diff 100k` + bộ test biên R185; không nhân bản 2 subagent cùng model cùng prompt chỉ để đủ số lượng. Các quy định cặp đôi/Beam/Iceman dưới đây giữ làm lịch sử khi provider hồi phục đủ model.

Mỗi **task tối ưu hiệu năng / kiến trúc** trong một sóng dùng **2 subagent free khác loại**, chạy song song, chỉ đọc:

| Vai | Model | Nhiệm vụ |
|---|---|---|
| **Beam Contributor** | `opencode-go/beam-contributor#max` | Thiết kế blueprint: đọc code, đo/profile, đề xuất patch tối thiểu, chỉ rõ `file:line`, fallback, ước tính % và rủi ro |
| **Iceman Contributor Free** | `opencode-go/iceman-contributor-free` | Đối chiếu độc lập: đo lại baseline, bác bỏ giả định sai, kiểm ngữ nghĩa/biên, nêu test cần thêm và ước tính trung thực (kể cả `<5%`) |

Quy trình bắt buộc:

1. **Chốt danh sách task** của sóng (2–4 task), ghi `QUEUE` + `VD` mở sóng.
2. **Launch đồng thời 2 subagent/task** (tổng `2N`), không chờ từng cặp; prompt phải có: repo/nhánh/HEAD, baseline đo được, workload `test/bench/compare/...`, danh sách tệp liên quan, bất biến của repo, yêu cầu **chỉ đọc – không sửa repo**, thư mục tạm `/tmp/opencode/...`, định dạng đầu ra (số liệu + `file:line` + test + ước tính %).
3. **Tổng hợp cặp**: giữ phương án cả hai cùng ủng hộ; loại phương án bị Iceman bác bỏ bằng đo đạc; nếu Beam/Iceman mâu thuẫn, phiên chính tự đo A/B để quyết.
4. **Phiên chính implement tuần tự** (không để subagent sửa mã, tránh xung đột), ưu tiên patch nhỏ/an toàn trước; mỗi patch phải có test đích + A/B + stdout sha256.
5. **Cổng + docs**: `gate --fast`, `VIS_DIFF_N=100000 ./bin/vis-diff`, test đích; cập nhật `VD`/`QUEUE`/`R<n>`; merge `--ff-only` rồi xoá nhánh theo `VD-288`.

Quy ước vận hành:

- **Chi phí**: Beam/Iceman là model **free** (0đ input/output). Chủ dự án chốt 2026-12-09: **không cần điều độ subagent theo khung giờ cao/thấp điểm DeepSeek**; có thể chạy nhiều subagent song song bất cứ lúc nào. Phiên chính vẫn ưu tiên low-peak cho refactor lớn, nhưng được phép chạy liên tục khi có việc.
- **Không dùng 2 subagent cùng loại** cho một task; nếu một model không khả dụng, báo rõ và dùng model free khác có vai tương đương, không hạ chuẩn đối chiếu.
- **Cặp đôi bắt buộc với Muse Ember 1.1 (chủ dự án, 2026-12-10)**: mỗi việc giao cho subagent thuộc model **khác** `opencode-go/muse-ember-1.1-free` (vd Iceman, SubQ) đều phải có thêm **một subagent Muse Ember 1.1 chạy cùng một prompt y hệt** (chỉ đổi tên tệp kết quả để tránh ghi đè) làm đối chiếu song song và bổ sung thông tin. Việc của chính Muse Ember 1.1 không cần bản sao. Khi một session của fleet kết thúc, giao việc mới ngay trong lượt xử lý kết quả đó — không để fleet hụt dưới 4 session chạy song song.
- **Task cơ học nhỏ** (sửa import, chạy `fmt`, gom bảng) không cần cặp subagent; dùng trực tiếp phiên chính.
- **Bằng chứng**: báo cáo subagent chỉ là đầu vào; kết luận cuối phải dựa trên A/B + test/cổng do phiên chính chạy và ghi vào `agent/reports/R<n>-viscript.{md,json}`.
