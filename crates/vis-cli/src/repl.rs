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

use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use vis_hir::Type;
use vis_loader::modules;
use vis_syntax::Diagnostic;
use vis_types::check;
use vish_edit::{doc_dong_ong, read_line_from, History, LineOng, Outcome};
use vish_term::{AnsiPosix, ColorMode, Severity, Terminal, ViTermFramed};

/// **ST-893** — trần buffer chờ đa dòng của REPL (chống treo khi dán khối khổng lồ).
const MAX_PENDING_BYTES: usize = 1024 * 1024;

/// **ST-1064** — trần tệp `:load` (16 MiB, cùng trần nạp nguồn CLI/loader).
const MAX_LOAD_BYTES: usize = 16 * 1024 * 1024;

/// **ST-1064** — đọc tệp `:load` có trần: từ chối FIFO/không phải tệp thường trước khi mở,
/// đọc handle `take(max+1)`, UTF-8 giữ nguyên thông điệp chuẩn thư viện.
fn doc_tep_load(path: &str) -> io::Result<String> {
    use std::io::Read;
    let md = std::fs::metadata(path)?;
    if !md.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "không phải tệp thường",
        ));
    }
    if md.len() > MAX_LOAD_BYTES as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("vượt trần {MAX_LOAD_BYTES} byte"),
        ));
    }
    let f = std::fs::File::open(path)?;
    let mut raw = Vec::new();
    f.take((MAX_LOAD_BYTES as u64) + 1).read_to_end(&mut raw)?;
    if raw.len() > MAX_LOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("vượt trần {MAX_LOAD_BYTES} byte"),
        ));
    }
    String::from_utf8(raw).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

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

fn help() -> Vec<&'static str> {
    vec![
        ":help          trợ giúp",
        ":type <expr>   in kiểu tĩnh của biểu thức",
        ":doc <tên>     in chữ ký std/builtin/method (vd :doc str.split, :doc map.entries)",
        ":env           liệt kê tên + kiểu tĩnh của phiên",
        ":load <tệp>    nộp cả tệp như một khối (không in giá trị cuối)",
        ":reset         xoá trạng thái phiên",
        ":quit          thoát",
    ]
}

/// Nạp + kiểm kiểu bản nháp; lỗi trả về dưới dạng sự kiện (không tự in).
fn nap_va_kiem(src: &str) -> Result<(modules::Loaded, vis_types::CheckOutput), Vec<SuKien>> {
    let loaded = match modules::load_full_stdin(src, true, false) {
        Ok(l) => l,
        Err(e) => return Err(vec![SuKien::Loi(format!("vis repl: {e}"))]),
    };
    if !loaded.diags.is_empty() {
        return Err(loaded
            .diags
            .iter()
            .map(|(f, d)| {
                SuKien::ChanDoan(ChanDoan {
                    path: Some(f.clone()),
                    line: d.line,
                    col: d.col,
                    code: d.code.short.to_string(),
                    message: d.message.clone(),
                })
            })
            .collect());
    }
    let checked = check(&loaded.hir, &loaded.symbols, &loaded.types);
    if !checked.is_clean() {
        return Err(checked
            .diags
            .iter()
            .map(|d| {
                SuKien::ChanDoan(ChanDoan {
                    path: None,
                    line: d.line,
                    col: d.col,
                    code: d.code.short.to_string(),
                    message: d.message.clone(),
                })
            })
            .collect());
    }
    Ok((loaded, checked))
}

fn su_kien_loi_runtime(d: &Diagnostic) -> SuKien {
    SuKien::ChanDoan(ChanDoan {
        path: None,
        line: d.line,
        col: d.col,
        code: d.code.short.to_string(),
        message: d.message.clone(),
    })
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
    // Chuỗi ba nháy chưa đóng ⇒ lexer báo VS0101/VS0108 tại chỗ mở.
    let chuoi_nhieu_dong = out
        .diagnostics
        .iter()
        .any(|d| matches!(d.code.short, "VS0101" | "VS0108"));
    // Latch khối thụt bằng `:` cuối ở độ sâu 0 (không dựa Indent/Dedent: lexer tự đóng ở EOF).
    let trong_khoi = dang_trong_khoi || (do_sau == 0 && cuoi.is_some_and(|t| t.is_punct(":")));
    TrangThaiKhoi {
        do_sau,
        chuoi_nhieu_dong,
        trong_khoi,
    }
}

/// **ST-824** — in giá trị biểu thức: chuỗi bọc nháy kép, còn lại `Value::show()`.
fn hien_gia_tri(v: &vis_core::Value) -> String {
    match v {
        vis_core::Value::Str(s) => format!("{s:?}"),
        other => other.show(),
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
        let mut lat: Vec<(usize, usize)> = Vec::new();
        for (i, it) in loaded.hir.items.iter().enumerate() {
            if loaded.item_rel.get(i).map(|r| r.as_str()) != Some("-") {
                continue;
            }
            let sp = it.span();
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
                    let ten = rest.trim();
                    if ten.is_empty() {
                        return (
                            vec![SuKien::Loi(
                                "vis repl: :doc cần tên hàm (vd :doc str.split)".to_string(),
                            )],
                            true,
                        );
                    }
                    return match vis_hir::stdlib::chu_ky(ten) {
                        Some(s) => (vec![SuKien::RaDong(format!("{ten}  {s}"))], true),
                        None => (
                            vec![SuKien::Loi(format!(
                                "vis repl: không thấy `{ten}` trong std/builtin/method (thử :doc str.split)"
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
    d: ChanDoan,
) -> io::Result<()> {
    match format {
        Format::Text => match d.path {
            Some(p) => writeln!(err, "{}:{}:{}: {}: {}", p, d.line, d.col, d.code, d.message),
            None => writeln!(err, "{}: {}: {}", d.code, d.line, d.message),
        },
        Format::ViTerm => {
            let mut td = vish_term::Diagnostic::new(Severity::Error, d.message).code(d.code);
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
    ev: SuKien,
) -> io::Result<()> {
    match ev {
        SuKien::Ra(s) => ra.ghi(&s),
        SuKien::RaDong(s) => ra.ghi_dong(&s),
        SuKien::ChanDoan(d) => phat_chan_doan(ra, err, format, d),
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
            match read_line_from(input, err, prompt, &mut history)? {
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
                    ghi_su_kien(&mut ra, err, format, ev)?;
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
                ghi_su_kien(&mut ra, err, format, ev)?;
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
            ghi_su_kien(&mut ra, err, format, ev)?;
        }
        pending.clear();
        trong_khoi = false;
    }
    // **ST-824**: pipe/TTY đóng khi buffer còn ⇒ nộp nốt (pipe thường không có dòng trống cuối).
    if !pending.trim().is_empty() {
        let su_kien = phien.xu_ly_khoi(&pending, true);
        for ev in su_kien {
            ghi_su_kien(&mut ra, err, format, ev)?;
        }
    }
    ra.ket_thuc()?;
    Ok(ma)
}

fn usage_text() -> &'static str {
    "dùng: vis repl [--format text|viterm]"
}

fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

/// In dùng cho `vis repl --help` (stdout, exit 0); public vì `lib.rs` cũng xuất module repl.
pub fn usage_ok() -> ExitCode {
    println!("{}", usage_text());
    ExitCode::SUCCESS
}

pub fn run(args: &[String]) -> ExitCode {
    let mut format = Format::Text;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--format" {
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
    match run_with(
        &mut input,
        &mut out,
        &mut err,
        interactive,
        format,
        History::default(),
    ) {
        Ok(ma) => ExitCode::from(ma as u8),
        Err(e) => {
            let _ = writeln!(err, "vis repl: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod pty_tests {
    //! **ST-313c (VD-289)** — 4 ca PTY giả chuyển từ `vis-cli/tests/cli_it/repl_term.rs`
    //! (test API thư viện về đúng crate chủ; không thêm dependency cho conformance).

    use super::{run_with, Format};
    use std::io::Cursor;
    use vish_edit::History;

    fn chay_phien(input: &str, tty: bool, format: Format) -> (i32, String, String) {
        let mut inp = Cursor::new(input.as_bytes().to_vec());
        let mut out = Vec::new();
        let mut err = Vec::new();
        let ma = run_with(
            &mut inp,
            &mut out,
            &mut err,
            tty,
            format,
            History::default(),
        )
        .expect("phiên repl");
        (
            ma,
            String::from_utf8(out).expect("stdout UTF-8"),
            String::from_utf8(err).expect("stderr UTF-8"),
        )
    }

    #[test]
    fn pty_gia_editor_text_va_prompt_stderr() {
        let (ma, out, err) = chay_phien("print(1)\r:quit\r", true, Format::Text);
        assert_eq!(ma, 0);
        assert_eq!(out, "1\n", "stdout chỉ có kết quả chương trình");
        assert!(!out.contains('\x1b'), "stdout không được có ANSI: {out:?}");
        assert!(err.contains("vis> "), "prompt phải ở stderr: {err:?}");
        assert!(err.contains(":help"), "lời chào ở stderr: {err:?}");
    }

    #[test]
    fn pty_gia_editor_giu_trang_thai_va_rollback() {
        let input =
        "let x = 1\rprint(x)\rlet y: int = \"s\"\rprint(x + 1)\r:type x\r:reset\rprint(2)\r:quit\r";
        let (ma, out, err) = chay_phien(input, true, Format::Text);
        assert_eq!(ma, 0);
        assert_eq!(
            out, "1\n2\nint\n(đã xoá trạng thái)\n2\n",
            "stdout: {out:?}"
        );
        assert!(err.contains("VS0412"), "lỗi kiểu phải ở stderr: {err:?}");
    }

    #[test]
    fn pty_gia_doc_in_chu_ky_std_va_method() {
        let (ma, out, err) = chay_phien(
            ":doc str.split\r:doc map.entries\r:doc khong.co\r:quit\r",
            true,
            Format::Text,
        );
        assert_eq!(ma, 0);
        assert!(
            out.contains("str.split(str, str) -> list[str]"),
            "thiếu chữ ký std: {out:?}"
        );
        assert!(
            out.contains("map.entries(map[K, V]) -> list[tuple[K, V]]"),
            "thiếu chữ ký method: {out:?}"
        );
        assert!(
            err.contains("không thấy `khong.co`"),
            "lỗi :doc phải ở stderr: {err:?}"
        );
    }

    #[test]
    fn pty_gia_editor_viterm_hello_text_diag_bye() {
        let input = "print(1)\rprint(1 +)\r:type 2\r:quit\r";
        let (ma, out, err) = chay_phien(input, true, Format::ViTerm);
        assert_eq!(ma, 0);
        let lines: Vec<&str> = out.lines().collect();
        assert!(
            lines[0].starts_with(r#"{"v":1,"t":"hello","proto":"vish-term/1""#),
            "khung đầu phải hello: {out:?}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains(r#""t":"text""#) && l.contains(r#""s":"1\n""#)),
            "thiếu text 1: {out:?}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains(r#""t":"diag""#) && l.contains("VS")),
            "thiếu diag: {out:?}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains(r#""t":"text""#) && l.contains(r#""s":"int\n""#)),
            "thiếu text int: {out:?}"
        );
        assert_eq!(lines.last().copied(), Some(r#"{"v":1,"t":"bye"}"#));
        assert!(!out.contains('\x1b'), "khung không được có ANSI");
        assert!(err.contains("vis> "), "editor vẫn prompt stderr: {err:?}");
    }

    #[test]
    fn pty_gia_ctrl_c_thoat_130_va_dong_khung() {
        let (ma, out, _err) = chay_phien("print(1)\r\x03", true, Format::ViTerm);
        assert_eq!(ma, 130);
        assert_eq!(out.lines().last(), Some(r#"{"v":1,"t":"bye"}"#));
    }

    #[test]
    fn st893_repl_tran_buffer_va_khoi_comment_lon() {
        let mut input = String::from("let x = (\n");
        input.push_str(&format!("# {}\n", "a".repeat(1024 * 1024 + 10)));
        input.push_str("print(2)\n:quit\n");
        let (ma, out, err) = chay_phien(&input, false, Format::Text);
        assert_eq!(ma, 0);
        assert!(out.contains("2\n"), "phiên phải sống tiếp: {out:?} {err:?}");
        assert!(err.contains("vượt quá"), "phải báo tràn buffer: {err:?}");
        let input = format!("let x = (\n{}1)\nprint(x)\n:quit\n", "# c\n".repeat(2000));
        let (ma, out, err) = chay_phien(&input, false, Format::Text);
        assert_eq!(ma, 0, "{err}");
        assert!(
            out.contains("1\n"),
            "khối comment lớn phải chạy: {out:?} {err:?}"
        );
    }
    #[test]
    fn st1064_repl_load_tu_choi_tep_qua_tran() {
        let d = std::env::temp_dir().join(format!("vis-repl-1064-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("lon.vis");
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(16 * 1024 * 1024 + 1).unwrap();
        drop(f);
        let input = format!(":load {}\nprint(2)\n:quit\n", p.display());
        let (ma, out, err) = chay_phien(&input, false, Format::Text);
        assert_eq!(ma, 0, "{err}");
        assert!(out.contains("2\n"), "phiên sống tiếp: {out:?}");
        assert!(err.contains("vượt trần"), "{err:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
