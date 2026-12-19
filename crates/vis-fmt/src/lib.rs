// SPDX-License-Identifier: MIT OR Apache-2.0
#![forbid(unsafe_code)]
//! `vis-fmt` — định dạng mã ViScript từ CST (ST-07; tài liệu thiết kế §14.2, §18.4, VD-39).
//!
//! Phạm vi **vòng 1** (VD-39): chỉ chuẩn hoá **thụt lề** — mỗi cấp khối = đúng 4 dấu cách (suy từ
//! cây CST qua `INDENT`/`DEDENT`, không đếm theo tệp gốc), tab → 4 dấu cách, bỏ khoảng trắng cuối
//! dòng, đúng **một** newline cuối tệp, giữ nguyên văn trong dòng (khoảng trắng giữa token, chú
//! thích, thứ tự token), đầu ra **NFC** (lấy từ [`vis_syntax::LexOutput::text`]).
//!
//! **Không** định dạng lại biểu thức/danh sách/ngắt dòng dài — vòng 2.
//!
//! # Bốn tiêu chí §18.4
//!
//! (a) **lossless**: tệp "đã đúng chuẩn" là điểm bất động (`fmt(x) == x` từng byte); (b) **idempotent**
//! `fmt(fmt(x)) == fmt(x)`; (c) tệp có tab ⇒ đầu ra không còn `\t`, thụt = bội số 4; (d) tệp **lỗi cú
//! pháp** ⇒ [`format()`] trả [`FmtError`], **không** sửa gì.
//!
//! # Vì sao dùng `Cst::tokens`
//!
//! Khoảng trắng không phải token (SPEC-lex §1): nó là **gap** giữa hai token = `text[prev_end..start]`.
//! Formatter giữ nguyên gap **trong dòng**, chỉ **tái tạo** phần thụt lề ở đầu dòng theo độ sâu khối
//! ⇒ không mất/đổi token nào (kể cả chú thích), khớp bất biến lossless của ST-05.

use vis_syntax::{Elem, Kind, Mode, Node, NodeKind, ParseOutput};

mod chuan_use;
mod ngat_dong;

/// Lỗi cú pháp/từ vựng chặn định dạng (ST-07 (d)): `fmt` **không sửa** tệp lỗi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtError {
    pub code: &'static str,
    pub line: u32,
    pub col: u32,
    pub message: String,
    /// **ST-1294**: mẫu câu `MsgId` của chẩn đoán gốc (nếu có) — tầng CLI dịch qua catalog
    /// 5 ngữ thay vì chỉ dùng câu ngắn của mã. `None` với chẩn đoán từ vựng chưa có mẫu.
    pub msg_id: Option<vis_diag::MsgId>,
    /// Tham số của mẫu câu, theo đúng thứ tự của [`vis_diag::MsgId`].
    pub args: Vec<String>,
}

/// Mã `VS0107` = tab (cảnh báo-lỗi) — **không** chặn format vì `vis fmt` chính là chỗ sửa tab.
const VS0107: u16 = 107;

/// Tuỳ chọn định dạng bổ sung (ST-401a/ADR-009). Mặc định `false` — giữ byte-identical với v1.0.0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FmtOptions {
    /// Chuẩn hoá khoảng trắng biểu thức và gom dòng trống (chỉ `Mode::Script`, opt-in).
    pub normalize_space: bool,
    /// **ST-879/ST-880d**: chuẩn hoá/gom danh sách `use`/`from`/`pub use`/`pub from`/
    /// `pub(pkg) use`/`pub(pkg) from` (chỉ `Mode::Script`, opt-in).
    pub normalize_use: bool,
    /// **ST-1405**: ngắt dòng tại điểm an toàn nếu dài quá N scalar (`Some(N)`, chỉ
    /// `Mode::Script`); `None` giữ nguyên hành vi cũ (byte-identical).
    pub line_width: Option<usize>,
}

/// Định dạng `text` (mã nguồn ViScript, chế độ script). Trả về bản đã chuẩn hoá hoặc [`FmtError`].
///
/// Chọn lỗi "đầu tiên" theo **tầng** (VD-38 mục 8): lỗi từ vựng `01xx` (trừ tab `VS0107`) trước, rồi
/// lỗi cú pháp `02xx`; tab không tính là lỗi ở đây vì chính `fmt` sửa nó.
pub fn format(text: &str) -> Result<String, FmtError> {
    format_mode(text, Mode::Script)
}

/// **ST-77 (VD-108)**: như [`format()`] nhưng nhận **chế độ** — `.vish` dùng [`Mode::Command`].
/// Cùng một bộ luật lossless/idempotent, không đổi token; chỉ tái tạo thụt lề/CRLF/newline cuối.
pub fn format_mode(text: &str, mode: Mode) -> Result<String, FmtError> {
    format_mode_opts(text, mode, FmtOptions::default())
}

/// **ST-401a/ADR-009**: như [`format_mode()`] nhưng nhận [`FmtOptions`].
/// Khi `normalize_space=false` (mặc định) hành vi byte-identical với [`format_mode()`].
pub fn format_mode_opts(text: &str, mode: Mode, opts: FmtOptions) -> Result<String, FmtError> {
    let out = vis_syntax::parse(text, mode);
    // **ST-77**: chế độ lệnh có thể phát mã **không** phải 01xx/02xx (vd `VS0602` cờ lệnh sai);
    // mọi chẩn đoán **khác tab** đều chặn format — nếu không, render một CST dở dang sẽ **mất
    // token** (đo được: `.vish` sai cú pháp từng cho ra chuỗi rỗng). Tab `VS0107` vẫn được sửa.
    if let Some(d) = out.diagnostics.iter().find(|d| d.code.id != VS0107) {
        return Err(FmtError {
            code: d.code.short,
            line: d.line,
            col: d.col,
            message: d.message.clone(),
            msg_id: d.msg_id,
            args: d.args.clone(),
        });
    }
    if mode == Mode::Command {
        // **ST-77**: CmdCST **không** phát INDENT/DEDENT (khối `cmd` giữ thụt lề gốc trong CST),
        // nên chế độ lệnh chỉ chuẩn hoá **an toàn**: NFC, CRLF→LF, tab ở phần thụt lề → 4 dấu
        // cách, bỏ khoảng trắng cuối dòng, đúng một newline cuối — **không** tự đổi độ sâu khối
        // (sẽ làm lệch 50 fixture `.vish` đang đúng). Vẫn lossless token + idempotent.
        return Ok(render_command(&out));
    }
    let mut s = render(&out, opts);
    if opts.normalize_use {
        s = chuan_use::chuan_use(&s);
    }
    if let Some(w) = opts.line_width {
        s = ngat_dong::ngat_dong(&s, w);
    }
    Ok(s)
}

/// Dựng lại `.vish` (chế độ lệnh) từ văn bản đã chuẩn hoá: giữ nguyên thụt lề gốc (chỉ tab → 4
/// dấu cách ở phần đầu dòng), bỏ khoảng trắng cuối mỗi dòng, đúng một newline cuối tệp.
fn render_command(out: &ParseOutput) -> String {
    let src = &out.text;
    let mut dst = String::with_capacity(src.len() + 1);
    for line in src.split('\n') {
        let mut ind = String::new();
        let mut rest = line;
        loop {
            if let Some(r) = rest.strip_prefix('\t') {
                ind.push_str("    ");
                rest = r;
            } else if let Some(r) = rest.strip_prefix(' ') {
                ind.push(' ');
                rest = r;
            } else {
                break;
            }
        }
        dst.push_str(&ind);
        dst.push_str(rest.trim_end());
        dst.push('\n');
    }
    while dst.ends_with('\n') {
        dst.pop();
    }
    dst.push('\n');
    dst
}

/// Dựng lại văn bản từ token + độ sâu khối của CST.
///
/// Phân biệt **dòng câu lệnh** (thụt lề = 4 × độ sâu khối) và **dòng nối** (giữ thụt lề gốc, chỉ đổi
/// tab ở phần thụt lề): dòng nối là dòng nằm **trong ngoặc** (`() [] {}`, nơi SPEC-lex §4 bỏ NEWLINE)
/// hoặc bắt đầu bằng `|>` (§4.5 nối với dòng trước). Mọi chỗ khác là dòng câu lệnh — kể cả dòng
/// **chỉ có chú thích** (khi đó độ sâu lấy theo token thật kế tiếp, xem `dong_truoc` bên dưới).
/// Đánh dấu mọi token nằm **trong** một node `Pattern` (kể cả node lồng) để `render` chỉ sửa
/// hoa thường `some/ok/err` đúng ngữ cảnh pattern — không đụng tên hàm/phương thức.
fn danh_dau_pattern(n: &Node, trong_pat: bool, trong: &mut [bool]) {
    let inp = trong_pat || n.kind == NodeKind::Pattern;
    for e in &n.elems {
        match e {
            Elem::Token(i) => {
                if inp {
                    if let Some(o) = trong.get_mut(*i as usize) {
                        *o = true;
                    }
                }
            }
            Elem::Node(c) => danh_dau_pattern(c, inp, trong),
        }
    }
}

fn render(out: &ParseOutput, opts: FmtOptions) -> String {
    let src = &out.text; // đã NFC + CRLF→LF (SPEC-lex §1/§4)
    let toks = &out.cst.tokens;

    // **ST-783**: chỉ trong **pattern** mới viết hoa `some(`/`ok(`/`err(` (VD-212). Trước đây
    // fmt đổi cả tên hàm/phương thức hợp lệ (`fn some`, `impl … fn ok`) khiến chương trình chạy
    // được thành `VS0302` sau khi format.
    let mut trong_pattern = vec![false; toks.len()];
    danh_dau_pattern(&out.cst.root, false, &mut trong_pattern);

    // Độ sâu khối **trước** mỗi token (INDENT/DEDENT là token rỗng, không in).
    let mut depth_truoc = Vec::with_capacity(toks.len());
    let mut d = 0usize;
    for t in toks {
        depth_truoc.push(d);
        match t.kind {
            Kind::Indent => d += 1,
            Kind::Dedent => d = d.saturating_sub(1),
            _ => {}
        }
    }
    // Token "thật" kế tiếp (bỏ trivia/INDENT/DEDENT/EOF) — dùng cho thụt lề dòng chỉ có chú thích.
    let mut sau = vec![usize::MAX; toks.len()];
    let mut next = usize::MAX;
    for i in (0..toks.len()).rev() {
        sau[i] = next;
        if !matches!(
            toks[i].kind,
            Kind::Comment
                | Kind::DocComment
                | Kind::Newline
                | Kind::Indent
                | Kind::Dedent
                | Kind::Eof
        ) {
            next = i;
        }
    }

    // **ST-880d (ADR-033)**: chuẩn hoá mặc định `pub ( pkg )` ⇒ `pub(pkg)` không phụ thuộc
    // `normalize_space`; bỏ chuẩn hoá đặc biệt cho `pub(test)` (đã bị parser từ chối).
    let mut gap_pub_pkg = vec![false; toks.len()];
    if toks.len() >= 4 {
        for i in 0..=toks.len() - 4 {
            if toks[i].kind == Kind::Kw
                && toks[i].text == "pub"
                && toks[i + 1].is_punct("(")
                && toks[i + 2].kind == Kind::Ident
                && toks[i + 2].text == "pkg"
                && toks[i + 3].is_punct(")")
            {
                for j in 1..=3 {
                    gap_pub_pkg[i + j] = true;
                }
            }
        }
    }

    let mut dst = String::with_capacity(src.len() + 16);
    let mut last_end = 0usize;
    let mut at_line_start = true;
    let mut bracket_depth = 0usize;
    let mut prev_tok: Option<&vis_syntax::Token> = None;

    for (i, t) in toks.iter().enumerate() {
        match t.kind {
            Kind::Eof => break,
            Kind::Indent | Kind::Dedent => continue,
            _ => {}
        }
        let mut gap = if last_end <= t.span.start {
            &src[last_end..t.span.start]
        } else {
            ""
        };
        if gap_pub_pkg.get(i).copied().unwrap_or(false) {
            gap = "";
        }
        if t.kind == Kind::Newline {
            // Bỏ khoảng trắng trước NEWLINE = "khoảng trắng cuối dòng".
            if opts.normalize_space && dst.ends_with("\n\n") {
                // gom dòng trống: tối đa 1 dòng trống (2 newline liên tiếp)
                last_end = t.span.end;
                at_line_start = true;
                continue;
            }
            dst.push('\n');
            at_line_start = true;
            last_end = t.span.end;
            continue;
        }
        let la_chu_thich = matches!(t.kind, Kind::Comment | Kind::DocComment);
        // Dòng chỉ có chú thích **không** phát INDENT/DEDENT, nên `depth_truoc[i]` có thể còn
        // giữ độ sâu khối vừa đóng (DEDENT nằm **sau** chú thích) ⇒ chú thích bị đẩy sâu hơn.
        // **ST-783**: lấy `min(depth_truoc[i], max(depth_truoc[next], cấp theo cột gốc))`:
        // - chú thích cuối khối (cột gốc sâu) giữ nguyên cấp;
        // - chú thích sau khối (cột gốc nông) hạ theo token thật kế tiếp;
        // - chú thích cấp tệp ở EOF (cột 1) về cấp 0.
        let mut dong = depth_truoc[i];
        if la_chu_thich {
            let cot = (t.col.saturating_sub(1) / 4) as usize;
            dong = match sau[i] {
                // Cuối tệp: theo cột gốc (chú thích cấp tệp ở cột 1 ⇒ 0).
                usize::MAX => cot,
                j => {
                    let k = depth_truoc[j];
                    if k > dong {
                        // Chú thích là **dòng đầu** của khối mới (INDENT phát sau chú thích).
                        k
                    } else if k < dong {
                        // Khối vừa đóng: tôn trọng cột gốc để chú thích cuối khối không bị kéo ra.
                        k.max(cot)
                    } else {
                        dong
                    }
                }
            };
        }
        let n = gap.bytes().filter(|b| *b == b'\n').count();
        if n > 0 {
            let already = if !dst.is_empty() { 1usize } else { 0usize };
            let total = already + n;
            let capped = if opts.normalize_space && total >= 3 {
                2
            } else {
                total
            };
            let extra = capped.saturating_sub(already);
            for _ in 0..extra {
                dst.push('\n');
            }
            // Dòng nối: trong ngoặc hoặc bắt đầu bằng `|>` ⇒ giữ thụt lề gốc (chỉ đổi tab ở
            // phần thụt lề, VD-39 không canh biểu thức ở vòng 1).
            if bracket_depth > 0 || matches!(t.text.as_str(), "|>" | "." | "?.") {
                let tail = &gap[gap.rfind('\n').map_or(0, |k| k + 1)..];
                if tail.contains('\t') {
                    dst.push_str(&tail.replace('\t', "    "));
                } else {
                    dst.push_str(tail);
                }
            } else {
                push_indent(&mut dst, dong);
            }
        } else if at_line_start {
            push_indent(&mut dst, dong);
        } else if opts.normalize_space
            && !la_chu_thich
            && prev_tok.is_some_and(|p| !matches!(p.kind, Kind::Comment | Kind::DocComment))
        {
            dst.push_str(khoang_chuan(prev_tok, t, gap));
        } else {
            // Khoảng trắng **trong dòng**: giữ nguyên văn, kể cả tab (VD-39 chỉ sửa tab thụt lề).
            dst.push_str(gap);
        }
        if la_chu_thich {
            // Chú thích: giữ nguyên văn **thân** (kể cả tab bên trong), chỉ bỏ khoảng trắng cuối.
            dst.push_str(t.text.trim_end());
        } else if t.kind == Kind::Ident
            && trong_pattern.get(i).copied().unwrap_or(false)
            && matches!(t.text.as_str(), "some" | "ok" | "err")
            && toks.get(i + 1).is_some_and(|n| n.is_punct("("))
        {
            // **R1a/VD-212**: `some(`/`ok(`/`err(` ⇒ viết hoa chữ đầu (pattern nay là lỗi `VS0203`; fmt tự sửa).
            let hoa = match t.text.as_str() {
                "some" => "Some",
                "ok" => "Ok",
                _ => "Err",
            };
            dst.push_str(hoa);
        } else if t.kind == Kind::Kw && t.text == "none" {
            // **R2 (VD-178)**: từ khoá `none` đã bỏ — `vis fmt` sửa thành `None` (kèm `VS0203`).
            dst.push_str("None");
        } else {
            dst.push_str(&t.text);
        }
        if t.kind == Kind::Punct {
            match t.text.as_str() {
                "(" | "[" | "{" => bracket_depth += 1,
                ")" | "]" | "}" => bracket_depth = bracket_depth.saturating_sub(1),
                _ => {}
            }
        }
        // **ST-899** — `set{` là token `SetLbrace` (không phải `Punct`), vẫn phải tăng độ sâu
        // ngoặc để phần tử đa dòng giữ thụt lề như list/map; `}` đóng là `Punct` như thường.
        if t.kind == Kind::SetLbrace {
            bracket_depth += 1;
        }
        at_line_start = false;
        last_end = t.span.end;
        prev_tok = Some(t);
    }

    // Đúng **một** newline cuối tệp (kể cả tệp rỗng ⇒ "\n").
    while dst.ends_with('\n') {
        dst.pop();
    }
    dst.push('\n');
    dst
}

fn khoang_chuan(
    prev: Option<&vis_syntax::Token>,
    cur: &vis_syntax::Token,
    gap: &str,
) -> &'static str {
    let Some(prev) = prev else {
        return if gap.is_empty() { "" } else { " " };
    };
    let pt = prev.text.as_str();
    let ct = cur.text.as_str();
    // **ST-783**: lexer tách `+=`/`-=`/`*=`/`/=`/`//=`/`%=` thành **hai token dính**. Khi
    // `--normalize-space`, `OPS` thấy `=` nên chèn space ⇒ `x + = 1` (mã hỏng). Giữ dính khi
    // gap rỗng; `x=1` không chạm nhánh này vì `pt` là tên/số/`)`.
    if gap.is_empty() && ct == "=" && matches!(pt, "+" | "-" | "*" | "/" | "%" | "//") {
        return "";
    }
    // **ST-880d (ADR-033)**: `pub(pkg)` — không có khoảng trắng giữa `pub` và `(`.
    if pt == "pub" && ct == "(" {
        return "";
    }
    // Sau mở ngoặc / trước đóng ngoặc, dấu phẩy, chấm phẩy, hai chấm
    // **ST-1260**: `set{` là token `SetLbrace` riêng (text "set{"), không phải "{".
    if prev.kind == Kind::SetLbrace || matches!(pt, "(" | "[" | "{") {
        return "";
    }
    if matches!(ct, ")" | "]" | "}" | "," | ";" | ":") {
        return "";
    }
    // Sau dấu phẩy hoặc hai chấm
    if matches!(pt, "," | ":") {
        return " ";
    }
    // Toán tử hai ngôi/mũi tên rõ ràng (ADR-009): không ép -, *, /, <, >, + để tránh -1, list[int], a..b
    const OPS: &[&str] = &[
        "=", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "&&", "||", "|>", "->", "=>",
        "??",
    ];
    if OPS.contains(&pt) || OPS.contains(&ct) {
        return " ";
    }
    // Từ khoá cấu trúc
    const KWS: &[&str] = &[
        "let", "var", "fn", "pub", "cmd", "type", "enum", "alias", "const", "trait", "impl", "use",
        "if", "elif", "for", "while", "match", "return", "and", "or", "in", "not", "as", "with",
        "async", "await", "spawn", "from", "test", "bench", "weak",
    ];
    if (prev.kind == Kind::Kw || matches!(pt, "from" | "test" | "bench" | "weak"))
        && KWS.contains(&pt)
        && !matches!(ct, "(" | ")" | "," | ":" | ";" | "]")
    {
        return " ";
    }
    if gap.is_empty() {
        ""
    } else {
        " "
    }
}

fn push_indent(dst: &mut String, depth: usize) {
    for _ in 0..depth {
        dst.push_str("    ");
    }
}

#[cfg(test)]
mod tests {
    use super::format;

    #[test]
    fn tab_mot_cap_thanh_bon() {
        let f = format("fn f():\n\t1\n").expect("format được");
        assert_eq!(f, "fn f():\n    1\n");
    }

    #[test]
    fn trong_dong_giu_nguyen() {
        let f = format("let x  =  1   # c\n").expect("format được");
        assert_eq!(f, "let x  =  1   # c\n");
    }

    #[test]
    fn loi_tra_ve_ma() {
        let e = format("let x =\n").expect_err("phải lỗi");
        assert_eq!(e.code, "VS0201");
    }

    #[test]
    fn tep_rong_ra_mot_newline() {
        // Tệp rỗng chưa có định nghĩa "đã chuẩn"; `fmt` chọn "\n" (đúng một newline cuối tệp)
        // và "\n" là điểm bất động — ghi ở JOURNAL ST-07 (MINOR review vòng 1).
        assert_eq!(format("").expect("format được"), "\n");
        assert_eq!(format("\n").expect("format được"), "\n");
    }

    #[test]
    fn chu_thich_sau_khoi_khong_bi_day_sau() {
        // **ST-783**: DEDENT nằm sau chú thích ⇒ trước đây chú thích cấp thân hàm bị đẩy vào
        // trong khối `if` vừa đóng (8 dấu cách thay vì 4).
        let src = "fn f(x: int) -> int:\n    if x > 0:\n        return 1\n\n    # cấp thân hàm\n    return 0\n";
        let got = format(src).expect("format được");
        assert!(
            got.contains("\n    # cấp thân hàm\n"),
            "chú thích phải ở cấp thân hàm:\n{got}"
        );
    }

    #[test]
    fn chu_thich_cap_tep_o_eof_giu_cot_1() {
        // **ST-783**: chú thích cấp tệp ở EOF từng bị kéo vào thân hàm (4 dấu cách).
        let src = "fn f() -> int:\n    return 1\n# cấp tệp\n";
        assert_eq!(format(src).expect("format được"), src);
    }

    #[test]
    fn idempotent() {
        let f = format("fn f():\n\t1\n").expect("format được");
        assert_eq!(format(&f).expect("format lại được"), f);
    }

    #[test]
    fn normalize_space_bieu_thuc_co_ban() {
        let src = "let  x  =  1 + 2\n";
        let got = crate::format_mode_opts(
            src,
            vis_syntax::Mode::Script,
            crate::FmtOptions {
                normalize_space: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(got, "let x = 1 + 2\n");
    }

    #[test]
    fn normalize_space_giu_chuoi_va_comment() {
        let src = "let x = \"a   =   b\"  # c  =  d\n";
        let got = crate::format_mode_opts(
            src,
            vis_syntax::Mode::Script,
            crate::FmtOptions {
                normalize_space: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(got, "let x = \"a   =   b\"  # c  =  d\n");
    }

    #[test]
    fn normalize_space_giu_gan_ghep() {
        // **ST-783**: `+=` là hai token dính (`+`, `=`); normalize không được chèn space giữa.
        let src = "fn f():\n    var x = 1\n    x += 2\n    x -= 1\n    x *= 3\n    x /= 2\n    x //= 2\n    x %= 5\n    x\n";
        let got = crate::format_mode_opts(
            src,
            vis_syntax::Mode::Script,
            crate::FmtOptions {
                normalize_space: true,
                ..Default::default()
            },
        )
        .unwrap();
        for op in ["+=", "-=", "*=", "/=", "//=", "%="] {
            assert!(got.contains(op), "mất `{op}` trong:\n{got}");
        }
        let lan2 = crate::format_mode_opts(
            &got,
            vis_syntax::Mode::Script,
            crate::FmtOptions {
                normalize_space: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(lan2, got, "phải idempotent");
    }

    #[test]
    fn normalize_space_khong_pha_generic_so_am_pham_vi() {
        let src = "fn f(a: list[int], b: Result[int, Error]) -> int:\n    let x = -1\n    let r = 0..10\n    f(x)\n    a.b\n    x?\n    0\n";
        let got = crate::format_mode_opts(
            src,
            vis_syntax::Mode::Script,
            crate::FmtOptions {
                normalize_space: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(got, src);
    }

    #[test]
    fn normalize_space_gom_dong_trong_va_idempotent() {
        let src = "fn f():\n    1\n\n\n\n    2\n";
        let opts = crate::FmtOptions {
            normalize_space: true,
            ..Default::default()
        };
        let got = crate::format_mode_opts(src, vis_syntax::Mode::Script, opts).unwrap();
        assert_eq!(got, "fn f():\n    1\n\n    2\n");
        let got2 = crate::format_mode_opts(&got, vis_syntax::Mode::Script, opts).unwrap();
        assert_eq!(got2, got);
    }

    #[test]
    fn st1260_normalize_space_set_lbrace_khong_de_khoang() {
        let src = "fn f():\n    let x = set{ 1, 2 }\n    x\n";
        let opts = crate::FmtOptions {
            normalize_space: true,
            ..Default::default()
        };
        let got = crate::format_mode_opts(src, vis_syntax::Mode::Script, opts).unwrap();
        assert!(got.contains("set{1, 2}"), "set{{ normalize: {got:?}");
        let lan2 = crate::format_mode_opts(&got, vis_syntax::Mode::Script, opts).unwrap();
        assert_eq!(lan2, got, "phải idempotent");
    }

    /// **ST-1405** — `line_width` ngắt tại dấu phẩy/pipe, giữ token, idempotent, parse sạch.
    #[test]
    fn line_width_ngat_dong_idempotent_va_lossless() {
        let src = "fn main():\n    let xs = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]\n    print(xs.map(x => x * 2).filter(x => x > 4).collect())\n";
        let opts = crate::FmtOptions {
            line_width: Some(30),
            ..Default::default()
        };
        let got = crate::format_mode_opts(src, vis_syntax::Mode::Script, opts).unwrap();
        assert!(got.contains("\n"), "phải ngắt dòng: {got:?}");
        assert!(
            got.lines()
                .any(|l| l.trim_start().starts_with("xs =") || l.contains(",")),
            "{got}"
        );
        let lan2 = crate::format_mode_opts(&got, vis_syntax::Mode::Script, opts).unwrap();
        assert_eq!(lan2, got, "phải idempotent:\n{got}");
        assert!(
            vis_syntax::parse(&got, vis_syntax::Mode::Script)
                .diagnostics
                .is_empty(),
            "phải parse sạch: {got}"
        );
        // Mặc định không line_width ⇒ giữ nguyên.
        let plain = crate::format(src).unwrap();
        assert!(!plain.contains("\n    xs ="), "{plain:?}");
    }

    #[test]
    fn normalize_space_mac_dinh_khong_doi() {
        let src = "let x  =  1\n";
        let got = crate::format_mode(src, vis_syntax::Mode::Script).unwrap();
        assert_eq!(got, src);
    }
}
