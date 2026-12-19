// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-303/ST-310b** — `vis repl`: phiên nhỏ dùng `vis-loader` + `vis-interp`.
//!
//! Mỗi dòng nhập được thử trên **bản nháp** gồm các dòng đã commit; chỉ commit khi nạp +
//! kiểm kiểu + chạy sạch. Lượt lỗi in chẩn đoán ra stderr và **không** làm mất trạng thái trước.
//! Lệnh phiên: `:help`, `:type <expr>`, `:doc`, `:env`, `:load <tệp>`, `:reset`, `:quit`.
//!
//! **ST-824 (REPL v2)**:
//! - Nhập **đa dòng** tự động: dòng kết thúc `:` hoặc còn ngoặc chưa đóng (lexer quyết,
//!   bỏ qua chuỗi/comment) ⇒ chờ tới dòng trống; `do_sau > 0` chờ tới khi đóng ngoặc.
//! - Biểu thức trần in `=> <giá trị> : <kiểu>` (không in `()`).
//! - Prefix phiên chỉ giữ **khai báo + `let`/`var`/gán**; câu lệnh biểu thức (`print`, I/O)
//!   chạy **một lần**, không lặp lại ở lượt sau.
//! - `:env` liệt kê tên/kiểu tĩnh; `:load <tệp>` nộp cả tệp như một khối nguyên tử.
//!
//! **ST-310b (VD-285)**:
//! - TTY thật ⇒ mặc định dùng `vish-edit` (`read_line_from`) để soạn dòng; Ctrl-C thoát **130**.
//! - Non-TTY ⇒ đọc dòng từ ống, **không** prompt/không ANSI — pipe sạch cho script.
//! - `--format viterm` ⇒ mọi đầu ra trên stdout là khung JSON Lines `vish-term/1`
//!   (`vish_term::ViTermFramed`), kể cả chẩn đoán (`diag`), mở bằng `hello` và đóng bằng `bye`.
//! - Mọi ghi văn bản đi qua `vish-term`; module này không tự phát SGR/CSI.
mod than;
use than::*;

use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use vis_diag::{lookup_str, render_chi_tiet, Lang};
use vis_hir::Type;

mod completion;
use vis_loader::modules;
use vis_syntax::Diagnostic;
use vis_types::check;
use vish_edit::{doc_dong_ong, read_line_from_with, CompletionContext, History, LineOng, Outcome};
use vish_term::{AnsiPosix, ColorMode, Severity, Terminal, ViTermFramed};

/// **ST-893** — trần buffer chờ đa dòng của REPL (chống treo khi dán khối khổng lồ).
use vis_core::limits::REPL_MAX_PENDING_BYTES as MAX_PENDING_BYTES;

/// **ST-1064** — trần tệp `:load` (16 MiB, cùng trần nạp nguồn CLI/loader).
use vis_core::limits::REPL_MAX_LOAD_BYTES as MAX_LOAD_BYTES;

/// Định dạng đầu ra của `vis repl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    /// Văn bản thuần: stdout = kết quả chương trình, stderr = chẩn đoán/prompt.
    #[default]
    Text,
    /// Khung JSON Lines `vish-term/1` trên stdout.
    ViTerm,
}

impl Format {
    /// Phân tích `--format text|viterm`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "text" => Some(Self::Text),
            "viterm" => Some(Self::ViTerm),
            _ => None,
        }
    }
}

/// Một chẩn đoán đã tách khỏi nguồn (`vis-syntax`) để render theo `Format`.
#[derive(Debug, Clone)]
struct ChanDoan {
    path: Option<String>,
    line: u32,
    col: u32,
    code: String,
    message: String,
    /// **ST-1216**: mẫu câu + tham số để `--lang`/VIS_LANG/vis.toml dịch được chẩn đoán.
    msg_id: Option<vis_diag::MsgId>,
    args: Vec<String>,
}

/// Việc cần ghi ra đầu ra, do phiên sinh ra (không tự ghi) để test được bằng ống nhớ.
#[derive(Debug, Clone)]
enum SuKien {
    /// Ghi nguyên văn stdout.
    Ra(String),
    /// Ghi một dòng stdout.
    RaDong(String),
    /// Chẩn đoán (text ⇒ stderr; viterm ⇒ khung `diag` stdout).
    ChanDoan(ChanDoan),
    /// Lỗi dùng/phiên — luôn ra stderr, prefix `vis repl:`.
    Loi(String),
}

#[derive(Default)]
struct Phien {
    /// Chỉ khai báo + ràng buộc (`let`/`var`/gán) — **không** chứa câu lệnh dùng một lần.
    prefix: String,
    /// `(Loaded, CheckOutput)` của `prefix` cho `:env` (không chạy lại mỗi lượt).
    cache: Option<(modules::Loaded, vis_types::CheckOutput)>,
    /// **ST-839 (`ST-824b`)** — env cấp tệp sống của phiên, khoá theo **tên** (sym thay đổi
    /// khi lượt sau thêm item). Lượt sau khôi phục đúng map này nên đột biến trong
    /// hàm/vòng lặp (`inc()`, `for …: c = c + 1`) không mất.
    env: Option<std::collections::HashMap<String, vis_core::Value>>,
}

/// **ST-1399** — vị trí dòng:cột (1-based) của chẩn đoán trên văn bản nguồn REPL.
/// `check()` trả `Diagnostic` chỉ có `span` (line/col = 0) nên tính lại bằng `vi_tri` giống
/// `vis check`; chẩn đoán đã có vị trí (syntax/loader) giữ nguyên.
fn vi_tri_chan_doan(src: &str, d: &Diagnostic) -> (u32, u32) {
    if d.line > 0 && d.col > 0 {
        return (d.line, d.col);
    }
    modules::vi_tri(src, d.span)
}

/// Nạp + kiểm kiểu bản nháp; lỗi trả về dưới dạng sự kiện (không tự in).
fn nap_va_kiem(src: &str) -> Result<(modules::Loaded, vis_types::CheckOutput), Vec<SuKien>> {
    let loaded = match modules::load_full_stdin(src, true, false) {
        Ok(l) => l,
        Err(e) => return Err(vec![SuKien::Loi(format!("vis repl: {e}"))]),
    };
    if !loaded.diags.is_empty() {
        let norm = vis_syntax::lex::normalize_source(src);
        return Err(loaded
            .diags
            .iter()
            .map(|(f, d)| {
                let (line, col) = vi_tri_chan_doan(&norm, d);
                SuKien::ChanDoan(ChanDoan {
                    path: Some(f.clone()),
                    line,
                    col,
                    code: d.code.short.to_string(),
                    message: d.message.clone(),
                    msg_id: d.msg_id,
                    args: d.args.clone(),
                })
            })
            .collect());
    }
    let checked = check(&loaded.hir, &loaded.symbols, &loaded.types);
    if !checked.is_clean() {
        let norm = vis_syntax::lex::normalize_source(src);
        return Err(checked
            .diags
            .iter()
            .map(|d| {
                let (line, col) = vi_tri_chan_doan(&norm, d);
                SuKien::ChanDoan(ChanDoan {
                    path: Some("-".to_string()),
                    line,
                    col,
                    code: d.code.short.to_string(),
                    message: d.message.clone(),
                    msg_id: d.msg_id,
                    args: d.args.clone(),
                })
            })
            .collect());
    }
    Ok((loaded, checked))
}

/// **ST-824** — trạng thái gom khối từ buffer chờ (lexer quyết, không tự đếm tay).
struct TrangThaiKhoi {
    /// Độ sâu ngoặc `([{` còn mở (`set{` tính là `{`).
    do_sau: i32,
    /// Còn chuỗi ba nháy (`"""`/`r"""`) chưa đóng.
    chuoi_nhieu_dong: bool,
    /// Dòng vừa đọc mở/đang trong khối thụt (`fn …:` …) — chờ dòng trống.
    trong_khoi: bool,
}

fn phan_tich_khoi(pending: &str, dang_trong_khoi: bool) -> TrangThaiKhoi {
    let out = vis_syntax::lex(pending, vis_syntax::Mode::Script);
    let mut do_sau: i32 = 0;
    let mut cuoi: Option<&vis_syntax::Token> = None;
    for t in &out.tokens {
        if t.kind == vis_syntax::Kind::SetLbrace
            || t.is_punct("(")
            || t.is_punct("[")
            || t.is_punct("{")
        {
            do_sau += 1;
        } else if t.is_punct(")") || t.is_punct("]") || t.is_punct("}") {
            do_sau -= 1;
        }
        if !matches!(
            t.kind,
            vis_syntax::Kind::Comment
                | vis_syntax::Kind::DocComment
                | vis_syntax::Kind::Newline
                | vis_syntax::Kind::Indent
                | vis_syntax::Kind::Dedent
                | vis_syntax::Kind::Eof
        ) {
            cuoi = Some(t);
        }
    }
    // **ST-1258**: chỉ coi là chuỗi ba nháy chưa đóng khi lỗi VS0101/VS0108 mở tại chính
    // `"""`/`r"""`; chuỗi một dòng hở hoặc interpolation hở phải nộp ngay, không nuốt dòng sau.
    let chuoi_nhieu_dong = out.diagnostics.iter().any(|d| {
        matches!(d.code.short, "VS0101" | "VS0108")
            && out
                .text
                .get(d.span.start..)
                .is_some_and(|s| s.starts_with("\"\"\"") || s.starts_with("r\"\"\""))
    });
    // Latch khối thụt bằng `:` cuối ở độ sâu 0 (không dựa Indent/Dedent: lexer tự đóng ở EOF).
    let trong_khoi = dang_trong_khoi || (do_sau == 0 && cuoi.is_some_and(|t| t.is_punct(":")));
    TrangThaiKhoi {
        do_sau,
        chuoi_nhieu_dong,
        trong_khoi,
    }
}

impl Phien {
    /// Xử lý **một khối mã** đã gom xong (một dòng đủ, đa dòng, hoặc `:load`).
    fn xu_ly_khoi(&mut self, khoi: &str, in_gia_tri: bool) -> Vec<SuKien> {
        let khoi = vis_syntax::lex::normalize_source(khoi);
        if khoi.trim().is_empty() {
            return Vec::new();
        }
        let moc = self.prefix.len();
        let mut candidate = self.prefix.clone();
        candidate.push_str(&khoi);
        if !candidate.ends_with('\n') {
            candidate.push('\n');
        }
        let (loaded, checked) = match nap_va_kiem(&candidate) {
            Ok(x) => x,
            Err(ev) => return ev,
        };
        // **ST-839 (`ST-824b`)**: chạy với env của phiên + bỏ qua câu lệnh prefix đã chạy.
        let (out, env_moi) = vis_interp::run_voi_env(
            &candidate,
            &loaded.hir,
            &loaded.symbols,
            &loaded.types,
            &[],
            self.env.as_ref(),
            moc,
        );
        if !out.is_clean() || out.exit != 0 {
            if out.is_clean() {
                return vec![SuKien::Loi(format!(
                    "vis repl: chương trình thoát {}",
                    out.exit
                ))];
            }
            return out.diagnostics.iter().map(su_kien_loi_runtime).collect();
        }
        // Prefix đã bị bỏ qua khi chạy (`bo_qua_truoc`) nên stdout chỉ còn phần khối mới.
        let extra = out.stdout.as_str();
        let mut ev = Vec::new();
        if !extra.is_empty() {
            ev.push(SuKien::Ra(extra.to_string()));
        }
        // **ST-824**: tự in biểu thức cấp tệp **cuối của khối này** (không phải của prefix).
        let cuoi_la_expr =
            loaded.hir.stmts.last().is_some_and(|st| {
                st.span().start >= moc && matches!(st, vis_hir::hir::HStmt::Expr(_))
            });
        if in_gia_tri && cuoi_la_expr {
            if let Some(v) = &out.value {
                if !matches!(v, vis_core::Value::Unit) {
                    let ty = checked
                        .file_expr_types
                        .last()
                        .cloned()
                        .unwrap_or(Type::Unit);
                    ev.push(SuKien::RaDong(format!(
                        "=> {} : {}",
                        hien_gia_tri(v),
                        loaded.types.show(&ty)
                    )));
                }
            }
        }
        // Cắt lát **bền**: item tệp chính + `let`/`var`/gán của khối này.
        // **ST-1399**: `use`/`from … use` dùng `decl_span` của cả câu lệnh (không phải span
        // mục con `std/time`); nhiều `HUse` cùng một câu lệnh được khử trùng sau khi sắp xếp.
        let mut lat: Vec<(usize, usize)> = Vec::new();
        for (i, it) in loaded.hir.items.iter().enumerate() {
            if loaded.item_rel.get(i).map(|r| r.as_str()) != Some("-") {
                continue;
            }
            let sp = match it {
                vis_hir::hir::HItem::Use(u) => u.decl_span,
                _ => it.span(),
            };
            if sp.start >= moc {
                lat.push((sp.start, sp.end));
            }
        }
        for st in &loaded.hir.stmts {
            let sp = st.span();
            if sp.start >= moc
                && matches!(
                    st,
                    vis_hir::hir::HStmt::Let { .. }
                        | vis_hir::hir::HStmt::Var { .. }
                        | vis_hir::hir::HStmt::Assign { .. }
                )
            {
                lat.push((sp.start, sp.end));
            }
        }
        lat.sort();
        lat.dedup();
        if lat.is_empty() {
            // **ST-839**: vẫn giữ env cuối dù khối này không khai báo gì (đột biến trong
            // hàm/vòng lặp vẫn sống sang lượt sau).
            self.env = Some(env_moi);
            if self.cache.is_none() {
                self.cache = Some((loaded, checked));
            }
            return ev;
        }
        let mut prefix_moi = self.prefix.clone();
        for (a, b) in &lat {
            if let Some(t) = candidate.get(*a..*b) {
                prefix_moi.push_str(t);
                if !t.ends_with('\n') {
                    prefix_moi.push('\n');
                }
            }
        }
        if prefix_moi == self.prefix {
            self.env = Some(env_moi);
            if self.cache.is_none() {
                self.cache = Some((loaded, checked));
            }
            return ev;
        }
        // **ST-839 (`ST-824b`)**: chỉ cần prefix **kiểm kiểu** được (nó là tập khai báo đã
        // chạy); state thật lấy từ `env_moi`, không chạy lại prefix để tránh đột biến đôi.
        match nap_va_kiem(&prefix_moi) {
            Ok((l2, c2)) => {
                self.prefix = prefix_moi;
                self.env = Some(env_moi);
                self.cache = Some((l2, c2));
            }
            Err(_) => ev.push(SuKien::Loi(
                "vis repl: khai báo của lượt này không kiểm kiểu độc lập được — giữ trạng thái trước"
                    .to_string(),
            )),
        }
        ev
    }

    /// Lệnh `:` hoặc một dòng đủ (tương thích đường cũ).
    fn xu_ly(&mut self, line: &str) -> (Vec<SuKien>, bool) {
        if let Some(cmd) = line.trim().strip_prefix(':') {
            let (ten, rest) = cmd.split_once(char::is_whitespace).unwrap_or((cmd, ""));
            match ten {
                "quit" | "q" => return (Vec::new(), false),
                "help" | "h" => {
                    return (
                        help()
                            .into_iter()
                            .map(|s| SuKien::RaDong(s.to_string()))
                            .collect(),
                        true,
                    )
                }
                "reset" => {
                    self.prefix.clear();
                    self.env = None;
                    self.cache = None;
                    return (
                        vec![SuKien::RaDong("(đã xoá trạng thái)".to_string())],
                        true,
                    );
                }
                // **ST-710 (VD-761)**: tra chữ ký ngay trong REPL — `:doc str.split`, `:doc map.entries`.
                "doc" | "d" => {
                    let goc = rest.trim();
                    if goc.is_empty() {
                        return (
                            vec![SuKien::Loi(
                                "vis repl: :doc cần tên hàm (vd :doc str.split)".to_string(),
                            )],
                            true,
                        );
                    }
                    // **ST-1360 (VD-999)**: `std.<module>[.<fn>]` là bí danh của `<module>...`;
                    // `:doc std.<module>` (không có dấu chấm cuối) liệt kê thành viên module.
                    let (ten, liet_ke_mod) = match goc.strip_prefix("std.") {
                        Some(sau) if !sau.is_empty() => (
                            sau,
                            !sau.contains('.')
                                && !sau.ends_with('.')
                                && vis_hir::stdlib::MODULES.contains(&sau),
                        ),
                        // **ST-1399**: `:doc <module>` không cần tiền tố `std.` (vd `:doc time`)
                        // cũng liệt kê thành viên module chuẩn.
                        _ => (
                            goc,
                            !goc.contains('.')
                                && !goc.ends_with('.')
                                && vis_hir::stdlib::MODULES.contains(&goc),
                        ),
                    };
                    // **ST-1327 (VD-966)**: `:doc <receiver>.` liệt kê thành viên (std/method/phiên).
                    if let Some(recv) = ten.strip_suffix('.').or_else(|| liet_ke_mod.then_some(ten))
                    {
                        if !recv.is_empty() {
                            let loaded = self.cache.as_ref().map(|(l, _)| l);
                            let ds = than::liet_ke_thanh_vien(loaded, recv);
                            if !ds.is_empty() {
                                return (ds.into_iter().map(SuKien::RaDong).collect(), true);
                            }
                        }
                    }
                    if let Some((l, _)) = &self.cache {
                        let ds = than::chu_ky_nguoi_dung(l, ten);
                        if !ds.is_empty() {
                            return (
                                ds.into_iter()
                                    .map(|s| SuKien::RaDong(format!("{ten}  {s}")))
                                    .collect(),
                                true,
                            );
                        }
                    }
                    // **ST-1413**: `:doc Instant.epoch_ms`/`PlainDate.add_days`… tra bảng
                    // method sugar thời gian (một nguồn với tyck/runtime) trước `chu_ky` thô.
                    if let Some((recv, method)) = ten.split_once('.') {
                        if let Some(kind) = vis_hir::stdlib::time_kind_tu_ten(recv) {
                            if let Some(fn_name) = vis_hir::stdlib::time_method_alias(kind, method)
                            {
                                if let Some(sig) =
                                    vis_hir::stdlib::chu_ky(&format!("time.{fn_name}"))
                                {
                                    return (vec![SuKien::RaDong(format!("{ten}  {sig}"))], true);
                                }
                            }
                        }
                    }
                    return match vis_hir::stdlib::chu_ky(ten) {
                        Some(s) => (vec![SuKien::RaDong(format!("{ten}  {s}"))], true),
                        None => (
                            vec![SuKien::Loi(format!(
                                "vis repl: không thấy `{ten}` trong khai báo/std/builtin/method (thử :doc str.split)"
                            ))],
                            true,
                        ),
                    };
                }
                // **ST-824**: liệt kê tên + kiểu tĩnh (không chạy, không hiệu ứng).
                "env" => {
                    let Some((l, c)) = &self.cache else {
                        return (vec![SuKien::RaDong("(phiên trống)".to_string())], true);
                    };
                    let mut dong: Vec<String> = Vec::new();
                    for (n, ty) in &c.item_types {
                        dong.push(format!("{n}: {}", l.types.show(ty)));
                    }
                    // Ràng buộc chưa chú thích kiểu: một lượt thăm dò **không chạy** — ghép
                    // tên thành biểu thức trần cuối prefix, lấy `file_expr_types` cuối.
                    let mut can_suy: Vec<(String, String)> = Vec::new(); // (nhãn, tên)
                    for st in &l.hir.stmts {
                        match st {
                            vis_hir::hir::HStmt::Let { pat, ty, .. } => {
                                for n in ten_trong_pat(pat) {
                                    match ty {
                                        Some(t) => dong.push(format!("{n}: {}", l.types.show(t))),
                                        None => can_suy.push((n.clone(), n)),
                                    }
                                }
                            }
                            vis_hir::hir::HStmt::Var { name, ty, .. } => match ty {
                                Some(t) => dong.push(format!("var {name}: {}", l.types.show(t))),
                                None => can_suy.push((format!("var {name}"), name.clone())),
                            },
                            _ => {}
                        }
                    }
                    if !can_suy.is_empty() {
                        let mut probe = self.prefix.clone();
                        for (_, n) in &can_suy {
                            probe.push_str(n);
                            probe.push('\n');
                        }
                        if let Ok((l3, c3)) = nap_va_kiem(&probe) {
                            let k = can_suy.len();
                            let tys = &c3.file_expr_types;
                            let bat_dau = tys.len().saturating_sub(k);
                            for (i, (nhan, _)) in can_suy.iter().enumerate() {
                                let t = tys
                                    .get(bat_dau + i)
                                    .map(|t| l3.types.show(t))
                                    .unwrap_or_else(|| "_".to_string());
                                dong.push(format!("{nhan}: {t}"));
                            }
                        } else {
                            for (nhan, _) in &can_suy {
                                dong.push(format!("{nhan}: _"));
                            }
                        }
                    }
                    if dong.is_empty() {
                        dong.push("(phiên trống)".to_string());
                    }
                    return (dong.into_iter().map(SuKien::RaDong).collect(), true);
                }
                // **ST-824**: nộp cả tệp như **một** khối nguyên tử; không in giá trị cuối.
                "load" => {
                    let path = rest.trim();
                    if path.is_empty() {
                        return (
                            vec![SuKien::Loi("vis repl: :load cần đường dẫn tệp".to_string())],
                            true,
                        );
                    }
                    return match doc_tep_load(path) {
                        Err(e) => (
                            vec![SuKien::Loi(format!(
                                "vis repl: không đọc được `{path}`: {e}"
                            ))],
                            true,
                        ),
                        Ok(text) => (self.xu_ly_khoi(&text, false), true),
                    };
                }
                "type" | "t" => {
                    let expr = rest.trim();
                    if expr.is_empty() {
                        return (
                            vec![SuKien::Loi("vis repl: :type cần biểu thức".to_string())],
                            true,
                        );
                    }
                    let src = format!("{}let __repl_type = {expr}\n", self.prefix);
                    return match nap_va_kiem(&src) {
                        Ok((l, c)) => {
                            let ty = c.types_of_expr.last().cloned().unwrap_or(Type::Unit);
                            (vec![SuKien::RaDong(l.types.show(&ty))], true)
                        }
                        Err(ev) => (ev, true),
                    };
                }
                _ => {
                    return (
                        vec![SuKien::Loi(format!(
                            "vis repl: lệnh lạ `:{ten}` (dùng :help)"
                        ))],
                        true,
                    )
                }
            }
        }
        if line.trim().is_empty() {
            return (Vec::new(), true);
        }
        (self.xu_ly_khoi(line, true), true)
    }
}

/// Tên ràng buộc của một pattern ở mức đơn giản (`Bind` + duyệt con); `_` bị bỏ.
fn ten_trong_pat(p: &vis_hir::hir::HPat) -> Vec<String> {
    use vis_hir::hir::HPat::*;
    let mut out = Vec::new();
    match p {
        Wild { .. } | Lit { .. } | Range { .. } | Rest { .. } => {}
        Bind { name, .. } => out.push(name.clone()),
        Tuple { items, .. } | List { items, .. } => {
            for it in items {
                out.extend(ten_trong_pat(it));
            }
            if let List { rest: Some(r), .. } = p {
                out.extend(ten_trong_pat(r));
            }
        }
        Record { fields, .. } => {
            for (_, v) in fields {
                if let Some(v) = v {
                    out.extend(ten_trong_pat(v));
                }
            }
        }
        Or { alts, .. } => {
            if let Some(a) = alts.first() {
                out.extend(ten_trong_pat(a));
            }
        }
        Ctor { args, .. } => {
            for a in args {
                out.extend(ten_trong_pat(a));
            }
        }
    }
    out
}

/// Đầu ra có thể chuyển giữa văn bản và khung ViTerm mà **không** rải nhánh ở nơi gọi.
enum Ra<W: Write> {
    Text(AnsiPosix<W>),
    ViTerm(ViTermFramed<W>),
}

impl<W: Write> Ra<W> {
    fn khoi_tao(out: W, format: Format) -> io::Result<Self> {
        match format {
            Format::Text => Ok(Self::Text(
                AnsiPosix::with_writer(out).with_color(ColorMode::None),
            )),
            Format::ViTerm => {
                let mut term = ViTermFramed::new(out);
                term.send_hello()?;
                Ok(Self::ViTerm(term))
            }
        }
    }

    fn ghi(&mut self, s: &str) -> io::Result<()> {
        match self {
            Self::Text(term) => term.write(s),
            Self::ViTerm(term) => term.send_text(s),
        }
    }

    fn ghi_dong(&mut self, s: &str) -> io::Result<()> {
        match self {
            Self::Text(term) => term.write_line(s),
            Self::ViTerm(term) => term.send_text(&format!("{s}\n")),
        }
    }

    fn chan_doan(&mut self, d: &vish_term::Diagnostic) -> io::Result<()> {
        match self {
            Self::Text(term) => term.diagnostic(d),
            Self::ViTerm(term) => term.send_diagnostic(d),
        }
    }

    fn ket_thuc(&mut self) -> io::Result<()> {
        match self {
            Self::Text(term) => term.flush(),
            Self::ViTerm(term) => term.send_bye(),
        }
    }
}

/// Ghi chẩn đoán: text giữ **đúng khuôn cũ** (`mã: dòng: thông điệp`) trên stderr; ViTerm gửi
/// khung `diag` trên stdout.
fn phat_chan_doan<W: Write, E: Write>(
    ra: &mut Ra<W>,
    err: &mut E,
    format: Format,
    lang: Lang,
    d: ChanDoan,
) -> io::Result<()> {
    // **ST-1216**: cùng đường `render_chi_tiet` với `check`/`run`; thiếu mẫu ⇒ câu sổ mã theo
    // ngôn ngữ (non-Vi) hoặc message gốc (Vi, byte-identical). Không mã lạ ⇒ message gốc.
    let msg = match lookup_str(&d.code) {
        Some(code) => render_chi_tiet(code, d.msg_id, &d.args, lang, &d.message),
        None => d.message.clone(),
    };
    match format {
        Format::Text => match d.path {
            Some(p) => writeln!(err, "{}:{}:{}: {}: {}", p, d.line, d.col, d.code, msg),
            None => writeln!(err, "{}: {}: {}", d.code, d.line, msg),
        },
        Format::ViTerm => {
            let mut td = vish_term::Diagnostic::new(Severity::Error, msg).code(d.code);
            if let Some(p) = d.path {
                td = td.at(p, d.line, d.col);
            }
            ra.chan_doan(&td)
        }
    }
}

fn ghi_su_kien<W: Write, E: Write>(
    ra: &mut Ra<W>,
    err: &mut E,
    format: Format,
    lang: Lang,
    ev: SuKien,
) -> io::Result<()> {
    match ev {
        SuKien::Ra(s) => ra.ghi(&s),
        SuKien::RaDong(s) => ra.ghi_dong(&s),
        SuKien::ChanDoan(d) => phat_chan_doan(ra, err, format, lang, d),
        SuKien::Loi(s) => writeln!(err, "{s}"),
    }
}

/// Chạy phiên trên reader/writer cho trước (test PTY giả + `run`).
///
/// `interactive = true` dùng `vish-edit` (prompt ra `err`); `false` đọc dòng từ ống. Trả mã thoát
/// (`0`, `130` khi Ctrl-C). Lỗi I/O trả `Err` để caller in và thoát 2.
pub fn run_with<R: BufRead, W: Write, E: Write>(
    input: &mut R,
    out: &mut W,
    err: &mut E,
    interactive: bool,
    format: Format,
    lang: Lang,
    mut history: History,
) -> io::Result<i32> {
    let mut ra = Ra::khoi_tao(&mut *out, format)?;
    if interactive {
        writeln!(err, "vis repl — gõ :help để xem lệnh")?;
    }
    let mut phien = Phien::default();
    let mut pending = String::new();
    let mut trong_khoi = false;
    let mut ma = 0;
    loop {
        let line = if interactive {
            let prompt = if pending.is_empty() { "vis> " } else { "... " };
            let ten_phien = completion::lay_ten_phien(&phien);
            let ten_doc = completion::lay_ten_doc_phien(&phien);
            let mut ctx_luoi: Option<CompletionContext> = None;
            let mut completer = |buf: &str, cur: usize| {
                let ctx =
                    ctx_luoi.get_or_insert_with(|| CompletionContext::from_source(&phien.prefix));
                completion::hoan_thanh(ctx, &ten_phien, &ten_doc, buf, cur)
            };
            match read_line_from_with(input, err, prompt, &mut history, &mut completer)? {
                Outcome::Line(l) => l,
                Outcome::Interrupted => {
                    if pending.is_empty() {
                        ma = 130;
                        break;
                    }
                    // **ST-824**: Ctrl-C giữa khối ⇒ xoá buffer, tiếp tục phiên.
                    pending.clear();
                    trong_khoi = false;
                    continue;
                }
                Outcome::Eof => break,
            }
        } else {
            match doc_dong_ong(&mut *input, MAX_PENDING_BYTES)? {
                LineOng::Eof => break,
                LineOng::Line(buf) => buf.trim_end_matches(['\r', '\n']).to_string(),
                LineOng::QuaDai => {
                    ghi_su_kien(
                        &mut ra,
                        err,
                        format,
                        lang,
                        SuKien::Loi(format!(
                            "vis repl: khối lệnh chờ vượt quá {} byte — đã xoá buffer",
                            MAX_PENDING_BYTES
                        )),
                    )?;
                    pending.clear();
                    trong_khoi = false;
                    continue;
                }
            }
        };
        if pending.is_empty() {
            let t = line.trim();
            if t.starts_with(':') {
                let (su_kien, tiep) = phien.xu_ly(t);
                for ev in su_kien {
                    ghi_su_kien(&mut ra, err, format, lang, ev)?;
                }
                if !tiep {
                    break;
                }
                continue;
            }
            if t.is_empty() {
                continue;
            }
        }
        pending.push_str(&line);
        pending.push('\n');
        if pending.len() > MAX_PENDING_BYTES {
            ghi_su_kien(
                &mut ra,
                err,
                format,
                lang,
                SuKien::Loi(format!(
                    "vis repl: khối lệnh chờ vượt quá {} byte — đã xoá buffer",
                    MAX_PENDING_BYTES
                )),
            )?;
            pending.clear();
            trong_khoi = false;
            continue;
        }
        let tt = phan_tich_khoi(&pending, trong_khoi);
        if line.trim().is_empty() && trong_khoi && tt.do_sau <= 0 && !tt.chuoi_nhieu_dong {
            let su_kien = phien.xu_ly_khoi(&pending, true);
            for ev in su_kien {
                ghi_su_kien(&mut ra, err, format, lang, ev)?;
            }
            pending.clear();
            trong_khoi = false;
            continue;
        }
        if tt.do_sau > 0 || tt.chuoi_nhieu_dong || tt.trong_khoi {
            trong_khoi = tt.trong_khoi;
            continue;
        }
        let su_kien = phien.xu_ly_khoi(&pending, true);
        for ev in su_kien {
            ghi_su_kien(&mut ra, err, format, lang, ev)?;
        }
        pending.clear();
        trong_khoi = false;
    }
    // **ST-824**: pipe/TTY đóng khi buffer còn ⇒ nộp nốt (pipe thường không có dòng trống cuối).
    if !pending.trim().is_empty() {
        let su_kien = phien.xu_ly_khoi(&pending, true);
        for ev in su_kien {
            ghi_su_kien(&mut ra, err, format, lang, ev)?;
        }
    }
    ra.ket_thuc()?;
    Ok(ma)
}

/// In dùng cho `vis repl --help` (stdout, exit 0); public vì `lib.rs` cũng xuất module repl.
pub fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

/// **ST-1412** — đường lịch sử REPL mặc định khi TTY: `$VIS_HOME/repl-history` hoặc
/// `$HOME/.vis/repl-history`. Không có HOME/VIS_HOME ⇒ `None` (không ghi lịch sử).
fn duong_lich_su_mac_dinh() -> Option<std::path::PathBuf> {
    if let Some(v) = std::env::var_os("VIS_HOME") {
        if !v.is_empty() {
            return Some(std::path::PathBuf::from(v).join("repl-history"));
        }
    }
    let home = std::env::var_os("HOME")?;
    if home.is_empty() {
        return None;
    }
    Some(
        std::path::PathBuf::from(home)
            .join(".vis")
            .join("repl-history"),
    )
}

pub fn run(args: &[String]) -> ExitCode {
    let mut format = Format::Text;
    let mut lang = lang_mac_dinh();
    let mut history_path: Option<std::path::PathBuf> = None;
    let mut history_off = false;
    let mut history_set = false;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--lang" {
            match args.get(i + 1).and_then(|v| Lang::parse(v)) {
                Some(l) => {
                    lang = l;
                    i += 1;
                }
                None => {
                    eprintln!("vis repl: --lang cần vi|en|ja|zh|ko");
                    return ExitCode::from(2);
                }
            }
        } else if let Some(v) = arg.strip_prefix("--lang=") {
            match Lang::parse(v) {
                Some(l) => {
                    lang = l;
                }
                None => {
                    eprintln!("vis repl: --lang cần vi|en|ja|zh|ko");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--format" {
            match args.get(i + 1) {
                Some(v) => match Format::parse(v) {
                    Some(f) => {
                        format = f;
                        i += 1;
                    }
                    None => {
                        eprintln!("vis repl: --format không hỗ trợ `{v}` (text|viterm)");
                        return ExitCode::from(2);
                    }
                },
                None => {
                    eprintln!("vis repl: --format cần giá trị text|viterm");
                    return ExitCode::from(2);
                }
            }
        } else if let Some(v) = arg.strip_prefix("--format=") {
            match Format::parse(v) {
                Some(f) => format = f,
                None => {
                    eprintln!("vis repl: --format không hỗ trợ `{v}` (text|viterm)");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--no-history" {
            if history_set {
                eprintln!("vis repl: --history/--no-history lặp lại");
                return usage();
            }
            history_set = true;
            history_off = true;
        } else if arg == "--history" {
            let Some(v) = args.get(i + 1) else {
                eprintln!("vis repl: --history cần đường dẫn tệp");
                return usage();
            };
            if history_set || v.is_empty() {
                eprintln!("vis repl: --history lặp lại hoặc đường dẫn rỗng");
                return usage();
            }
            history_set = true;
            history_path = Some(std::path::PathBuf::from(v));
            i += 1;
        } else if let Some(v) = arg.strip_prefix("--history=") {
            if history_set || v.is_empty() {
                eprintln!("vis repl: --history lặp lại hoặc đường dẫn rỗng");
                return usage();
            }
            history_set = true;
            history_path = Some(std::path::PathBuf::from(v));
        } else {
            eprintln!("vis repl: không hỗ trợ đối số `{arg}`");
            return usage();
        }
        i += 1;
    }

    let stdin = io::stdin();
    let interactive = stdin.is_terminal();
    let mut input = stdin.lock();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let stderr = io::stderr();
    let mut err = stderr.lock();
    let history = if history_off {
        History::default()
    } else if let Some(p) = history_path {
        History::new(Some(p)).unwrap_or_default()
    } else if interactive {
        duong_lich_su_mac_dinh()
            .and_then(|p| History::new(Some(p)).ok())
            .unwrap_or_default()
    } else {
        History::default()
    };
    match run_with(
        &mut input,
        &mut out,
        &mut err,
        interactive,
        format,
        lang,
        history,
    ) {
        Ok(ma) => ExitCode::from(ma as u8),
        Err(e) => {
            let _ = writeln!(err, "vis repl: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
#[path = "repl/pty_tests.rs"]
mod pty_tests;

#[cfg(test)]
#[path = "repl/completion_tests.rs"]
mod completion_tests;
