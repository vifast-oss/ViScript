// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-874 (VD-898)** — kéo một phần tử từ `StreamSrc` (kể cả nguồn lười dòng/CSV/NDJSON),
//! tách khỏi `method.rs` để giữ R1-mềm ≤ 1.000 dòng.

use vis_core::trap::R;
use vis_core::value::stream::{CsvStreamState, StreamSrc};
use vis_core::value::Value;
use vis_syntax::Span;

use super::method::stream_next;
use super::{trap_dich, Host};
use crate::codes::RT;

/// Kéo 1 phần tử từ nguồn stream. Lỗi giữa luồng là trap `VS0501` tại `span` của lần kéo.
pub(super) fn stream_pull(
    host: &mut dyn Host,
    src: &mut StreamSrc,
    span: Span,
) -> R<Option<Value>> {
    match src {
        StreamSrc::List { items, idx } => {
            if *idx < items.len() {
                let v = items[*idx].clone();
                *idx += 1;
                Ok(Some(v))
            } else {
                Ok(None)
            }
        }
        StreamSrc::Set { items, idx } => {
            if *idx < items.len() {
                let v = items.as_slice()[*idx].clone();
                *idx += 1;
                Ok(Some(v))
            } else {
                Ok(None)
            }
        }
        StreamSrc::Range {
            cur,
            end,
            inclusive,
        } => {
            let ok = if *inclusive {
                *cur <= *end
            } else {
                *cur < *end
            };
            if ok {
                let v = Value::Int(*cur);
                // **ST-897** — `..=` chạm `i64::MAX` không được cộng tràn panic (như `iter.rs`).
                match cur.checked_add(1) {
                    Some(n) => *cur = n,
                    None => *inclusive = false,
                }
                Ok(Some(v))
            } else {
                Ok(None)
            }
        }
        StreamSrc::Lines { reader, label } => {
            let mut r = reader.0.try_borrow_mut().map_err(|_| {
                trap_dich(
                    RT,
                    "stream dòng đang được tiêu thụ lồng nhau",
                    span,
                    vis_diag::MsgId::StreamReentry,
                    std::iter::empty::<String>(),
                )
            })?;
            match r.next_line() {
                Ok(Some(s)) => Ok(Some(Value::Str(s))),
                Ok(None) => Ok(None),
                Err(e) => Err(vis_core::trap::trap_mau(
                    crate::codes::RT,
                    "t0552",
                    span,
                    &[(label).to_string(), (e).to_string()],
                )),
            }
        }
        StreamSrc::JsonLines {
            inner,
            line_no,
            done,
        } => {
            if *done {
                return Ok(None);
            }
            loop {
                let v = {
                    let mut ir = inner.try_borrow_mut().map_err(|_| {
                        trap_dich(
                            RT,
                            "`json.decode_lines_stream` đang được tiêu thụ lồng nhau",
                            span,
                            vis_diag::MsgId::StreamReentry,
                            std::iter::empty::<String>(),
                        )
                    })?;
                    stream_next(host, &mut ir, span)?
                };
                let Some(v) = v else {
                    *done = true;
                    return Ok(None);
                };
                let Value::Str(line) = v else {
                    *done = true;
                    return Err(vis_core::trap::trap_mau(
                        crate::codes::RT,
                        "t0553",
                        span,
                        std::slice::from_ref(&(v.show()).to_string()),
                    ));
                };
                *line_no += 1;
                let dong = line.trim();
                if dong.is_empty() {
                    continue;
                }
                return match vis_core::json::decode_strict_boc(dong) {
                    Ok(j) => Ok(Some(j)),
                    Err(e) => {
                        *done = true;
                        Err(vis_core::trap::trap_mau(
                            crate::codes::RT,
                            "t0554",
                            span,
                            &[(*line_no).to_string(), (e).to_string()],
                        ))
                    }
                };
            }
        }
        StreamSrc::CsvRows { inner, state, done } => {
            if *done {
                return Ok(None);
            }
            loop {
                if let Some(row) = state.rows.pop_front() {
                    return Ok(Some(Value::list(
                        row.into_iter().map(Value::Str).collect::<Vec<_>>(),
                    )));
                }
                let v = {
                    let mut ir = inner.try_borrow_mut().map_err(|_| {
                        trap_dich(
                            RT,
                            "`csv.stream` đang được tiêu thụ lồng nhau",
                            span,
                            vis_diag::MsgId::StreamReentry,
                            std::iter::empty::<String>(),
                        )
                    })?;
                    stream_next(host, &mut ir, span)?
                };
                let Some(v) = v else {
                    *done = true;
                    if state.in_quotes || state.sau_quote {
                        return Err(vis_core::trap::trap_mau(
                            crate::codes::RT,
                            "t0555",
                            span,
                            &[],
                        ));
                    }
                    return Ok(None);
                };
                let Value::Str(mut line) = v else {
                    *done = true;
                    return Err(vis_core::trap::trap_mau(
                        crate::codes::RT,
                        "t0556",
                        span,
                        std::slice::from_ref(&(v.show()).to_string()),
                    ));
                };
                // Mỗi phần tử của stream vào là một dòng vật lý (không có `\n`); thêm newline
                // logic để phân cách record, kể cả field quote kéo nhiều dòng.
                line.push('\n');
                if let Err(e) = csv_feed(state, &line, ',') {
                    *done = true;
                    return Err(vis_core::trap::trap_mau(
                        crate::codes::RT,
                        "t0557",
                        span,
                        std::slice::from_ref(&(e).to_string()),
                    ));
                }
            }
        }
    }
}

/// Nạp một khối ký tự vào máy trạng thái CSV RFC 4180 (cùng luật với `csv.parse_with`).
fn csv_feed(st: &mut CsvStreamState, chunk: &str, delim: char) -> Result<(), String> {
    let cs: Vec<char> = chunk.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if !st.bo_bom_xong {
            st.bo_bom_xong = true;
            if c == '\u{feff}' {
                i += 1;
                continue;
            }
        }
        if st.in_quotes {
            match c {
                '"' => {
                    if cs.get(i + 1) == Some(&'"') {
                        st.field.push('"');
                        i += 2;
                    } else {
                        st.in_quotes = false;
                        st.sau_quote = true;
                        i += 1;
                    }
                }
                _ => {
                    st.field.push(c);
                    i += 1;
                }
            }
            continue;
        }
        if st.sau_quote {
            if c == delim || c == '\r' || c == '\n' {
                st.sau_quote = false;
            } else {
                return Err(format!(
                    "sau dấu đóng quote phải là `{delim}`/xuống dòng, gặp `{c}`"
                ));
            }
        }
        match c {
            '"' => {
                if !st.field.is_empty() {
                    return Err("quote xuất hiện giữa field không được quote".to_string());
                }
                st.in_quotes = true;
                st.co_du_lieu = true;
                i += 1;
            }
            c if c == delim => {
                st.row.push(std::mem::take(&mut st.field));
                st.co_du_lieu = true;
                st.ket_thuc_bang_newline = false;
                i += 1;
            }
            '\r' | '\n' => {
                if c == '\r' && cs.get(i + 1) == Some(&'\n') {
                    i += 2;
                } else {
                    i += 1;
                }
                st.row.push(std::mem::take(&mut st.field));
                st.rows.push_back(std::mem::take(&mut st.row));
                st.co_du_lieu = false;
                st.ket_thuc_bang_newline = true;
            }
            _ => {
                st.field.push(c);
                st.co_du_lieu = true;
                st.ket_thuc_bang_newline = false;
                i += 1;
            }
        }
    }
    Ok(())
}
