// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-402a (ADR-010, VD-464)** — bộ tư vấn di trú `vis check --v2-compat`.
//! Chỉ quét token (không regex thô), bỏ qua comment/chuỗi; không đổi mã thoát.

use vis_syntax::{lex, Kind, Mode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CanhBaoV2 {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub rule: &'static str,
    pub message: String,
}

fn bo_qua(k: Kind) -> bool {
    matches!(
        k,
        Kind::Comment
            | Kind::DocComment
            | Kind::Str
            | Kind::RawStr
            | Kind::MultiStr
            | Kind::RawMulti
            | Kind::Bytes
            | Kind::Char
    )
}

pub(crate) fn quet_nguon(file: &str, text: &str, mode: Mode) -> Vec<CanhBaoV2> {
    let lexed = lex(text, mode);
    let toks: Vec<_> = lexed.tokens.iter().filter(|t| !bo_qua(t.kind)).collect();

    let co_cap = toks.windows(2).any(|w| {
        (w[0].kind == Kind::Ident || w[0].kind == Kind::Kw)
            && w[0].text == "cap"
            && w[1].is_punct("[")
    });

    let mut out = Vec::new();
    let mut da_caps = false;

    for (i, t) in toks.iter().enumerate() {
        // V2-CAPS: báo 1 lần tại vị trí đầu tiên.
        if !co_cap && !da_caps {
            let la_use_std_nhay_cam = t.kind == Kind::Kw
                && t.text == "use"
                && toks
                    .get(i + 1)
                    .is_some_and(|a| a.kind == Kind::Ident && a.text == "std")
                && toks.get(i + 2).is_some_and(|a| a.is_punct("."))
                && toks.get(i + 3).is_some_and(|a| {
                    a.kind == Kind::Ident
                        && matches!(a.text.as_str(), "fs" | "net" | "http" | "sqlite")
                });
            let la_extern_cmd = t.kind == Kind::Kw
                && t.text == "extern"
                && toks
                    .get(i + 1)
                    .is_some_and(|a| a.kind == Kind::Kw && a.text == "cmd");
            if la_use_std_nhay_cam || la_extern_cmd {
                da_caps = true;
                out.push(CanhBaoV2 {
                    file: file.to_string(),
                    line: t.line,
                    col: t.col,
                    rule: "V2-CAPS",
                    message: "tệp dùng `std.fs/net/http/sqlite` hoặc `extern cmd` nhưng chưa khai `cap[...]`; v2.0.0 bật `--strict-caps` mặc định, chạy thử `vis run --audit-caps`".to_string(),
                });
            }
        }

        // V2-CHAN0: chan(0)
        if (t.kind == Kind::Ident || t.kind == Kind::Kw)
            && t.text == "chan"
            && toks.get(i + 1).is_some_and(|a| a.is_punct("("))
            && toks
                .get(i + 2)
                .is_some_and(|a| a.kind == Kind::Int && a.text == "0")
            && toks.get(i + 3).is_some_and(|a| a.is_punct(")"))
        {
            out.push(CanhBaoV2 {
                file: file.to_string(),
                line: t.line,
                col: t.col,
                rule: "V2-CHAN0",
                message: "`chan(0)` dự kiến đổi sang kênh rendezvous đồng bộ ở v2.0.0 (#71), hiện 1.x vẫn báo VS0505".to_string(),
            });
        }

        // V2-ERRSPAN: .span
        if t.is_punct(".")
            && toks
                .get(i + 1)
                .is_some_and(|a| a.kind == Kind::Ident && a.text == "span")
        {
            out.push(CanhBaoV2 {
                file: file.to_string(),
                line: toks[i + 1].line,
                col: toks[i + 1].col,
                rule: "V2-ERRSPAN",
                message: "trường `.span` của Error dự kiến đổi từ `str?` sang kiểu `Span` có cấu trúc ở v2.0.0 (VD-231)".to_string(),
            });
        }

        // V2-SET: set{
        if (t.kind == Kind::Ident || t.kind == Kind::Kw)
            && t.text == "set"
            && toks.get(i + 1).is_some_and(|a| a.is_punct("{"))
        {
            out.push(CanhBaoV2 {
                file: file.to_string(),
                line: t.line,
                col: t.col,
                rule: "V2-SET",
                message: "`set{...}` dự kiến tách kiểu `set[T]` khỏi `list[T]` ở v2.0.0"
                    .to_string(),
            });
        }
    }

    out.sort_by(|a, b| (a.line, a.col, a.rule).cmp(&(b.line, b.col, b.rule)));
    out
}
