// SPDX-License-Identifier: MIT OR Apache-2.0
//! **`vis test`** (ST-30) — chạy bộ `test/sem/**` (và mọi thư mục được trỏ) in **TAP**.
//!
//! Quy ước bộ ca (giống harness `crates/vis-cli/tests/sem.rs`):
//! - `<tên>.vis`/`.vish` **không** có `<tên>.err` ⇒ phải chạy **exit 0** và `stdout` **byte-khớp** `.out`
//!   (bỏ dòng SPDX đầu của `.out`).
//! - có `<tên>.err` ⇒ phải **đỏ** đúng mã trong `.err` (`VS05xx` ⇒ exit **101**, còn lại ⇒ exit 2).
//!
//! **ST-880b**: VM là mặc định (`--no-cache`); `--interp` chọn đường thông dịch HIR.
//!
//! **VD-267**:
//! - `--filter <từ khoá>` — chỉ chọn ca có **tên `test fn`** hoặc **đường dẫn hiển thị** của fixture
//!   khớp từ khoá: **không phân biệt hoa/thường**, nhiều từ cách nhau bởi khoảng trắng là **AND**
//!   (mỗi từ khớp tên hoặc đường dẫn; `ST-1337`). Lọc **trước khi chạy** nên ca bị loại không có tác
//!   dụng phụ. Chuỗi rỗng/không khớp ⇒ TAP hợp lệ `1..0`, exit **0**.
//! - `--fail-fast` — dừng ngay sau ca `not ok` **đầu tiên**. Kế hoạch TAP đếm **ca đã chạy**
//!   (`1..<đã chạy>`), không phải số ca đã chọn; `--json` cũng đếm ca đã chạy. Exit vẫn **1**.
//!
//! **VD-270**:
//! - `--repeat <N>` — chạy mỗi ca **đã chọn** N lần (`N ≥ 1`, mặc định **1**), thứ tự
//!   ca-trước-lặp-sau. `N = 1` giữ **nguyên byte** TAP/JSON cũ; `N > 1` ⇒ mỗi lần lặp là một ca
//!   riêng, tên `"<tên> [k/N]"` (k 1-based), đánh số TAP liên tục, plan `1..<số lần đã chạy>`.
//! - Đỏ ở **bất kỳ** lần lặp nào ⇒ exit **1**; không `--fail-fast` thì giữ **mọi** kết quả lặp.
//!   `--fail-fast` dừng ngay sau lần lặp đỏ đầu tiên (`--json` đếm cùng tập đã chạy).
//! - `--list` bỏ qua `--repeat` (liệt kê ca đã chọn **một lần**) nhưng vẫn kiểm N; `--timeout`
//!   áp **mỗi lần lặp** của **mọi ca** — `test fn` **và** fixture `.out/.err` (mở rộng ST-105:
//!   fixture quá hạn ⇒ kill, `not ok` + `# <tên>: quá hạn <ms> ms`, đếm là đỏ).
//! - `--shuffle [--seed <u64>]` — xáo thứ tự ca **đã chọn**, **sau `--filter`** và **trước**
//!   `--repeat` (vẫn ca-trước-lặp-sau) lẫn `--list` (liệt kê theo thứ tự đã xáo). Cùng seed +
//!   cùng tập chọn ⇒ cùng thứ tự; thiếu `--seed` ⇒ seed **0**; `--seed` không kèm `--shuffle`
//!   ⇒ exit **2**. PRNG **SplitMix64** + Fisher–Yates, không thêm phụ thuộc; không cờ ⇒
//!   nguyên byte thứ tự/TAP/JSON cũ.
//! - `--shard <I>/<N>` — chia ca **đã chọn** (sau `--filter`, sau `--shuffle`) thành `N` phần
//!   rời nhau theo chỉ số 0-based: phần `I` giữ các ca có `chỉ_số % N == I-1` (1 ≤ I ≤ N).
//!   Hợp `N` phần = đúng tập đã chọn, không trùng; `--list`/`--repeat`/`--json` áp **sau** shard.
//!   Cú pháp sai (`0/2`, `3/2`, `1/0`, thiếu `/`, thừa `/`, không nguyên, thiếu giá trị, lặp cờ)
//!   ⇒ exit **2** + usage nêu `--shard`.
//! - `--jobs <N>` — chạy **song song** `N` **đơn vị** (ca đã chọn × lần lặp `k` của `--repeat`;
//!   `N ≥ 1`, mặc định **1**). Kết quả in theo **đúng thứ tự cũ** (chỉ số ca, rồi k) dù worker
//!   xong lệch thứ tự; `--json`/`--json-out` cùng shape/thứ tự. `N = 1` giữ **nguyên byte**
//!   TAP/JSON. `--list` bỏ qua `--jobs` (vẫn kiểm N). Thiếu/`0`/âm/không nguyên/lặp cờ ⇒ exit
//!   **2** + usage nêu `--jobs`.
//! - `--fail-fast` + `--jobs > 1`: ngừng **lập lịch** đơn vị mới ngay sau lần đỏ đầu tiên; đơn
//!   vị **đang chạy** được hoàn tất; in theo thứ tự gốc; plan/cases đếm **đơn vị đã chạy**.
//!   Khác bản tuần tự: vài ca có chỉ số **sau** ca đỏ có thể đã kịp chạy (đã lập lịch trước khi
//!   thấy đỏ) nên plan có thể lớn hơn vị trí ca đỏ.
//! - `--slowest <N>` — đo **thời gian tường** từng **đơn vị đã chạy** (ca × lần lặp; `--fail-fast`
//!   chỉ đơn vị đã chạy), sau TAP/JSON (stdout **không đổi**) in tối đa `N` dòng ra **stderr**,
//!   **giảm dần**, hoà giữ **thứ tự gốc**: `# slowest: <ms> ms - <tên>`, dưới 1 ms dùng
//!   `# slowest: <us> us - <tên>`. `N` nguyên ≥ 1; thiếu/`0`/âm/không nguyên/lặp cờ ⇒ exit **2**
//!   và usage nêu `--slowest`; `--slowest` + `--list` ⇒ exit **2** (không có thời gian chạy).
//!   `--jobs`/`--repeat`/`--shard`/`--filter`/`--shuffle` compose; `--slowest` áp **sau** khi đã
//!   có danh sách đơn vị.
//!
//! **ST-1383 (0.13-6d, ADR-040)** — snapshot test cho fixture:
//! - `<tên>.snap` cùng thư mục fixture (không có `.err`/`.trap`/`.out_prefix`) là kỳ vọng **stdout
//!   thô byte-chính-xác** (không bỏ SPDX, kể cả newline cuối) và **ưu tiên hơn** `<tên>.out`;
//!   `.exit` vẫn áp (mặc định 0). Không `.snap` + không cờ ⇒ nguyên hành vi/byte cũ.
//! - `--update-snapshots` (bí danh `--snapshot-update`): ghi đè `.snap` đã có (chỉ khi exit khớp),
//!   hoặc tạo `.snap` mới cho fixture không có `.out/.snap/.err/.trap/.out_prefix`; báo
//!   `# snapshots: đã ghi <N> tệp .snap` ra stderr; không đi với `--list`/`--jobs > 1`.

use std::path::{Path, PathBuf};

use vis_syntax::{Kind, Mode, NodeKind, Span};

mod ca;
mod run;
mod ten;
mod tien_trinh;

use ca::*;
use ten::*;
use tien_trinh::*;

pub use run::run;
pub(crate) use run::usage_ok;

/// **ST-1082** — đọc tệp test/fixture qua helper chung có trần 16 MiB + kiểm tệp thường
/// (FIFO/quá trần không treo; lỗi → semantics `unwrap_or_default`/`.ok()?` tại caller).
pub(super) fn doc_tep_test(p: &Path) -> std::io::Result<String> {
    crate::cli::fmt::doc_tep_chuoi(p, crate::cli::fmt::TRAN_STDIN_BYTES)
}

/// **ST-1383 (0.13-6d, ADR-040)** — đọc tệp kỳ vọng theo **byte thô** (cùng trần 16 MiB + kiểm
/// tệp thường như [`doc_tep_test`]); snapshot `.snap` so chính xác từng byte nên không đi qua
/// `String` và không bỏ dòng SPDX.
pub(super) fn doc_tep_byte_test(p: &Path) -> std::io::Result<Vec<u8>> {
    vis_core::host::fsio::doc_tep_thuong_co_tran(p, crate::cli::fmt::TRAN_STDIN_BYTES as u64, false)
}

/// **ST-101b (tạm)**: escape JSON hiện tại — tách để đo đỏ (sau thay bằng `json_esc`).
fn esc_json(s: &str) -> String {
    crate::json_esc::esc(s)
}

/// **ST-101**: thông điệp JSON **một dòng**, cắt ≤200 **ký tự** (char, không byte).
fn mot_dong(m: &str) -> String {
    let s = m.replace(['\n', '\r', '\t'], " ");
    // ≤200 **kể cả** dấu “…” khi cắt.
    if s.chars().count() <= 200 {
        return s;
    }
    let mut o: String = s.chars().take(199).collect();
    o.push('…');
    o
}

/// **ST-101**: ca cho `--json`.
struct CaJson {
    ten: String,
    ok: bool,
    msg: String,
}

/// Bỏ dòng SPDX đầu của tệp kỳ vọng (QD §9.3 — fixture `.out` có header).
fn bo_spdx(s: &str) -> &str {
    match s.split_once('\n') {
        Some((d, rest)) if d.trim_start().starts_with('#') && d.contains("SPDX") => rest,
        _ => s,
    }
}

/// Tìm `test/sem` từ cwd leo lên (chạy được cả trong `crates/vis-cli` và ở gốc repo).
fn tim_mac_dinh() -> Option<PathBuf> {
    let mut d = std::env::current_dir().ok()?;
    loop {
        for ten in ["test/sem", "viscript/test/sem"] {
            let p = d.join(ten);
            if p.is_dir() {
                return Some(p);
            }
        }
        if !d.pop() {
            return None;
        }
    }
}

fn gom(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ds: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    ds.sort();
    for p in ds {
        // **ST-1017**: bỏ qua symlink dưới gốc (tránh chạy ca ngoài cây / vòng lặp).
        let Some(ft) = std::fs::symlink_metadata(&p).map(|m| m.file_type()).ok() else {
            continue;
        };
        if ft.is_dir() && !ft.is_symlink() {
            // **VD-258** — cấu hình core không có host `std.sqlite`; bỏ nhóm này thay vì
            // chạy 38 ca chắc chắn đỏ. Cấu hình mặc định (`sqlite`) không đổi.
            #[cfg(not(feature = "sqlite"))]
            if p.file_name().is_some_and(|n| n == "sqlite") {
                continue;
            }
            gom(&p, out);
        } else if ft.is_file()
            && matches!(
                p.extension().and_then(|x| x.to_str()),
                Some("vis") | Some("vish")
            )
        {
            out.push(p);
        }
    }
}

/// **ST-79 (VD-108)**: tên + span của mọi `test fn` trong tệp, theo thứ tự khai báo (CST).
fn ds_test(text: &str) -> Vec<(String, Span, Span)> {
    let out = vis_syntax::parse(text, Mode::Script);
    let cst = &out.cst;
    let mut ds = Vec::new();
    for n in cst.root.children() {
        if n.kind != NodeKind::TestDecl {
            continue;
        }
        let toks: Vec<&vis_syntax::Token> = n.tokens(&cst.tokens).collect();
        let mut idents = toks.iter().filter(|t| t.kind == Kind::Ident);
        let Some(test_tok) = idents.next() else {
            continue;
        };
        let Some(name_tok) = idents.next() else {
            continue;
        };
        ds.push((name_tok.text.clone(), test_tok.span, name_tok.span));
    }
    ds
}

/// **ST-869 (VD-894)**: biến `test fn <tên_chon>` thành `fn main` trong **bộ đệm**, đổi tên
/// `fn main` sẵn có thành `__vis_test_main_goc` để không trùng `VS0302`; giữ nguyên đường dẫn
/// tệp gốc khi nạp (`use ./`, `use ../`, `vis.lock`).
///
/// **ST-1402 (fixture MVP)**: nếu tệp khai `fn before_each()` / `fn after_each()` (hàm thường
/// cấp tệp, không `async`, khớp đúng tên) thì test được đổi tên thành hàm nội bộ
/// `__vis_fixture_test_than` và sinh `fn main()` gọi hook theo thứ tự
/// `before_each` → test → `after_each`. Không có hook ⇒ nguyên văn đường cũ (byte-identical).
pub(crate) fn bien_doi_test_thanh_main(text: &str, ten_chon: &str) -> Option<String> {
    let norm = vis_syntax::lex::normalize_source(text);
    let parsed = vis_syntax::parse(&norm, Mode::Script);
    let cst = &parsed.cst;
    let mut chon: Option<(Span, Span)> = None;
    let mut main_span: Option<Span> = None;
    let mut has_before = false;
    let mut has_after = false;
    for n in cst.root.children() {
        if n.kind == NodeKind::TestDecl && chon.is_none() {
            let toks: Vec<&vis_syntax::Token> = n.tokens(&cst.tokens).collect();
            let mut idents = toks.iter().filter(|t| t.kind == Kind::Ident);
            if let (Some(test_tok), Some(name_tok)) = (idents.next(), idents.next()) {
                if name_tok.text == ten_chon {
                    chon = Some((test_tok.span, name_tok.span));
                }
            }
        } else if n.kind == NodeKind::FnDecl {
            let mut sau_fn = false;
            let mut ten_ham: Option<&str> = None;
            let mut la_async = false;
            for t in n.tokens(&cst.tokens) {
                if !sau_fn {
                    if t.kind == Kind::Kw && t.text == "async" {
                        la_async = true;
                    } else if t.kind == Kind::Kw && t.text == "fn" {
                        sau_fn = true;
                    }
                } else if t.kind == Kind::Ident {
                    ten_ham = Some(t.text.as_str());
                    if t.text == "main" && main_span.is_none() {
                        main_span = Some(t.span);
                    }
                    break;
                }
            }
            if !la_async {
                match ten_ham {
                    Some("before_each") => has_before = true,
                    Some("after_each") => has_after = true,
                    _ => {}
                }
            }
        }
    }
    let (test_span, name_span) = chon?;
    let co_hook = has_before || has_after;
    let ten_than = if co_hook {
        "fn __vis_fixture_test_than"
    } else {
        "fn main"
    };
    let mut edits: Vec<(usize, usize, &str)> = vec![(test_span.start, name_span.end, ten_than)];
    if let Some(sp) = main_span {
        edits.push((sp.start, sp.end, "__vis_test_main_goc"));
    }
    edits.sort_by_key(|e| e.0);
    let mut s = String::with_capacity(norm.len() + 96);
    let mut pos = 0usize;
    for (start, end, rep) in edits {
        if start < pos || end > norm.len() {
            continue;
        }
        s.push_str(&norm[pos..start]);
        s.push_str(rep);
        pos = end;
    }
    s.push_str(&norm[pos..]);
    if co_hook {
        if !s.ends_with('\n') {
            s.push('\n');
        }
        s.push('\n');
        s.push_str("fn main():\n");
        if has_before {
            s.push_str("    before_each()\n");
        }
        if has_after {
            // **ST-1426**: `defer` chạy cả khi test trap/`panic` (ST-1416); `before_each`
            // trap thì teardown không chạy.
            s.push_str("    defer after_each()\n");
        }
        s.push_str("    __vis_fixture_test_than()\n");
    }
    Some(s)
}

/// **VD-270**: object JSON của `--json`/`--json-out` (một dòng + `\n`).
fn json_body(cases: &[CaJson], hong: usize) -> String {
    let mut ds = String::new();
    for (i, c) in cases.iter().enumerate() {
        if i > 0 {
            ds.push(',');
        }
        ds.push_str(&format!(
            "{{\"name\":\"{}\",\"ok\":{},\"message\":\"{}\"}}",
            esc_json(&c.ten),
            c.ok,
            esc_json(&c.msg)
        ));
    }
    format!(
        "{{\"total\":{},\"ok\":{},\"failed\":{},\"cases\":[{ds}]}}\n",
        cases.len(),
        cases.len().saturating_sub(hong),
        hong
    )
}

/// **ST-1377 (0.13-6d)** — escape chuỗi cho XML 1.0 (attribute + text): năm thực thể chuẩn;
/// ký tự điều khiển C0 không hợp lệ trong XML 1.0 (trừ tab/xuống dòng/về dòng) thay bằng khoảng
/// trắng để báo cáo JUnit luôn parse được dù thông điệp lỗi có byte điều khiển.
fn esc_xml(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// **ST-1377 (0.13-6d)** — một `testsuite` JUnit XML cho `vis test`: mỗi ca `cases` là một
/// `testcase`; ca đỏ có `<failure message="...">...</failure>`; `time` theo giây (3 chữ số lẻ),
/// tổng thời gian ở thuộc tính `time` của `testsuite`. Tất định theo thứ tự `cases`.
fn junit_body(
    cases: &[CaJson],
    hong: usize,
    durations: &[(String, std::time::Duration)],
) -> String {
    let tong: f64 = durations.iter().map(|(_, d)| d.as_secs_f64()).sum();
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    s.push_str(&format!(
        "<testsuite name=\"viscript\" tests=\"{}\" failures=\"{}\" errors=\"0\" skipped=\"0\" time=\"{:.3}\">\n",
        cases.len(),
        hong,
        tong
    ));
    for (i, c) in cases.iter().enumerate() {
        let t = durations.get(i).map_or(0.0, |(_, d)| d.as_secs_f64());
        let ten = esc_xml(&c.ten);
        if c.ok {
            s.push_str(&format!("  <testcase name=\"{ten}\" time=\"{t:.3}\"/>\n"));
        } else {
            let msg = if c.msg.is_empty() {
                "failed".to_string()
            } else {
                esc_xml(&c.msg)
            };
            s.push_str(&format!(
                "  <testcase name=\"{ten}\" time=\"{t:.3}\">\n    <failure message=\"{msg}\">{msg}</failure>\n  </testcase>\n"
            ));
        }
    }
    s.push_str("</testsuite>\n");
    s
}

#[cfg(test)]
mod tests;
