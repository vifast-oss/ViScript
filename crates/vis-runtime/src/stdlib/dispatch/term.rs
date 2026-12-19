// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-877 (VD-901)** — `std/term`: màu/bảng/độ rộng hiển thị, tái dùng `vish-term` và tôn
//! trọng `NO_COLOR`/`CLICOLOR=0`/`TERM=dumb` đọc qua `Host::env` (không đọc `std::env` trực tiếp
//! để mock/host thay được).
//!
//! **ST-1387 (ADR-039 / 0.13-5c)**: toàn bộ `std/term.*` cần `cap[Term]` dưới chế độ quyền;
//! thiếu ⇒ trap `VS0604` (exit 2). Bốn biến màu cấu hình cố định
//! (`NO_COLOR`/`CLICOLOR`/`TERM`/`COLORTERM`) được đọc qua `EnvHost::get_cau_hinh` (nội bộ
//! `std/term`), không mở quyền đọc biến môi trường bất kỳ cho chương trình.

use vish_term::{AnsiPosix, Color, ColorMode, Column, Style, Table, Terminal};

use super::super::*;

fn color_mode(host: &mut dyn Host) -> ColorMode {
    match host.env() {
        Some(env) => {
            let no_color = env.get_cau_hinh("NO_COLOR").is_some();
            let clicolor = env.get_cau_hinh("CLICOLOR");
            let term = env.get_cau_hinh("TERM").unwrap_or_default();
            let colorterm = env.get_cau_hinh("COLORTERM");
            vish_term::caps::color_mode_from(
                no_color,
                clicolor.as_deref(),
                &term,
                colorterm.as_deref(),
            )
        }
        None => ColorMode::None,
    }
}

fn mau(tok: &str) -> Option<Color> {
    Some(match tok {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "bright_black" => Color::BrightBlack,
        "bright_red" => Color::BrightRed,
        "bright_green" => Color::BrightGreen,
        "bright_yellow" => Color::BrightYellow,
        "bright_blue" => Color::BrightBlue,
        "bright_magenta" => Color::BrightMagenta,
        "bright_cyan" => Color::BrightCyan,
        "bright_white" => Color::BrightWhite,
        _ => return None,
    })
}

fn style_tu_spec(spec: &str) -> Result<Style, String> {
    let mut st = Style::new();
    for tok in spec
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|t| !t.is_empty())
    {
        match tok {
            "bold" => st = st.bold(),
            "dim" => st = st.dim(),
            "italic" => st = st.italic(),
            "underline" => st = st.underline(),
            "reverse" => st = st.reverse(),
            _ => {
                let (nen, ten) = if let Some(t) = tok.strip_prefix("bg_") {
                    (true, t)
                } else if let Some(t) = tok.strip_prefix("on_") {
                    (true, t)
                } else {
                    (false, tok)
                };
                let Some(c) = mau(ten) else {
                    return Err(format!("token kiểu màu lạ `{tok}`"));
                };
                st = if nen { st.bg(c) } else { st.fg(c) };
            }
        }
    }
    Ok(st)
}

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    kiem_quyen(host.kiem_cap_term(), span)?;
    match id {
        StdId::TermSupportsColor => Ok(Value::Bool(color_mode(host).supports_color())),
        StdId::TermWidth => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Int(vish_term::display_width(s) as i64))
        }
        StdId::TermPaint => {
            let text = chuoi(name, &args[0], 0, span)?;
            let spec = chuoi(name, &args[1], 1, span)?;
            let style = match style_tu_spec(spec) {
                Ok(s) => s,
                Err(e) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: {e}"),
                        None,
                    )));
                }
            };
            let mut t = AnsiPosix::with_writer(Vec::new()).with_color(color_mode(host));
            if let Err(e) = t.write_styled(style, text) {
                return Err(loi(format!("`{name}`: lỗi ghi bộ đệm: {e}"), span));
            }
            let out = t.into_inner();
            Ok(Value::ok(Value::Str(
                String::from_utf8(out).expect("ANSI/UTF-8 hợp lệ"),
            )))
        }
        StdId::TermTable => {
            let Value::List(headers) = &args[0] else {
                return Err(loi(format!("`{name}`: đối số 1 phải là list[str]"), span));
            };
            let Value::List(rows) = &args[1] else {
                return Err(loi(
                    format!("`{name}`: đối số 2 phải là list[list[str]]"),
                    span,
                ));
            };
            let mut cols = Vec::with_capacity(headers.len());
            for h in headers.iter() {
                let Value::Str(s) = h else {
                    return Err(loi(format!("`{name}`: tiêu đề cột phải là `str`"), span));
                };
                cols.push(Column::new(s.clone()));
            }
            let mut table = Table::new(cols).with_rule(true);
            for row in rows.iter() {
                let Value::List(cells) = row else {
                    return Err(loi(format!("`{name}`: hàng phải là `list[str]`"), span));
                };
                let mut ds = Vec::with_capacity(cells.len());
                for c in cells.iter() {
                    let Value::Str(s) = c else {
                        return Err(loi(format!("`{name}`: ô phải là `str`"), span));
                    };
                    ds.push(s.clone());
                }
                table.push_row(ds);
            }
            let mut t = AnsiPosix::with_writer(Vec::new()).with_color(color_mode(host));
            if let Err(e) = t.table(&table) {
                return Err(loi(format!("`{name}`: lỗi ghi bộ đệm: {e}"), span));
            }
            let _ = t.flush();
            let out = t.into_inner();
            Ok(Value::Str(
                String::from_utf8(out).expect("ANSI/UTF-8 hợp lệ"),
            ))
        }
        _ => unreachable!("dispatch::term::goi chỉ nhận StdId::Term*"),
    }
}
