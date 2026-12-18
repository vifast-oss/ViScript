// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-874 (VD-898)** — streaming O(1) RAM: `fs.read_lines_stream`, `csv.stream`,
//! `json.decode_lines_stream`. Đọc từng dòng qua host (`BufReader<File>`/openat2), giải mã
//! CSV/NDJSON lười từng record; không nạp toàn tệp vào bộ nhớ. **ST-888**: mỗi dòng có trần
//! 8 MiB (vượt ⇒ trap `VS0501` tại điểm kéo), cùng trần với `proc.spawn`.

use super::super::*;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    let p = if id == StdId::FsReadLinesStream {
        duong(name, &args[0], 0, span)?
    } else {
        chuoi(name, &args[0], 0, span)?
    };
    let fs = host.fs().ok_or_else(|| khong_host(name, span))?;
    let reader = match fs.open_lines(p) {
        Ok(r) => r,
        Err(e) => return hop_nhat_fs(Err(e), span),
    };
    let lines = vis_core::value::VisStream {
        src: vis_core::value::StreamSrc::Lines {
            reader: vis_core::value::stream::SharedLineReader(std::rc::Rc::new(
                std::cell::RefCell::new(reader),
            )),
            label: "fs.read_lines_stream",
        },
        ops: Vec::new(),
        done: false,
    };
    let st = match id {
        StdId::FsReadLinesStream => lines,
        StdId::CsvStream => vis_core::value::VisStream {
            src: vis_core::value::StreamSrc::CsvRows {
                inner: std::rc::Rc::new(std::cell::RefCell::new(lines)),
                state: vis_core::value::stream::CsvStreamState::default(),
                done: false,
            },
            ops: Vec::new(),
            done: false,
        },
        StdId::JsonDecodeLinesStream => vis_core::value::VisStream {
            src: vis_core::value::StreamSrc::JsonLines {
                inner: std::rc::Rc::new(std::cell::RefCell::new(lines)),
                line_no: 0,
                done: false,
            },
            ops: Vec::new(),
            done: false,
        },
        _ => unreachable!("dispatch::stream_io::goi chỉ nhận StdId streaming"),
    };
    Ok(Value::ok(Value::Stream(std::rc::Rc::new(
        std::cell::RefCell::new(st),
    ))))
}
