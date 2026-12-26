// SPDX-License-Identifier: MIT OR Apache-2.0
// ST-1559/1562 (0.42-0.43/VD-1108/1110/ADR-073/074): `bytes.chunks`/`windows`/`chunks_exact`/`rchunks`.
// `size <= 0` trap VS0501 nêu tên hàm; chunks rỗng ⇒ [], size >= len ⇒ [data], khối cuối ngắn hơn;
// windows size > len ⇒ [], cửa sổ trượt chồng nhau trái→phải; chunks_exact size > len ⇒ [], khối
// đúng size bỏ dư cuối; rchunks rỗng ⇒ [], size >= len ⇒ [data], chia phải→trái khối đầu ngắn hơn;
// vượt MAX_LIST_ELEMS ⇒ trap tài nguyên; byte thô nhị phân thật, không kênh lỗi.
use super::*;

pub(super) fn goi(name: &str, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let data = bytes_arg(args, 0, name);
    let Value::Int(sz) = &args[1] else {
        unreachable!("`{name}`: đối số 2 đã được kiểm là int")
    };
    let sz = *sz;
    if sz <= 0 {
        return Err(loi(
            format!("`{name}`: kích thước phải > 0, được {sz}"),
            span,
        ));
    }
    let size_u = sz as u128;
    let len = data.len();
    let lap = |n: usize| -> R<()> {
        if n > MAX_LIST_ELEMS {
            return Err(loi(
                format!("`{name}`: kết quả quá lớn ({n} phần tử > 10^7)"),
                span,
            ));
        }
        Ok(())
    };
    match id {
        StdId::BytesChunks => {
            if len == 0 {
                return Ok(Value::list(Vec::new()));
            }
            if size_u >= len as u128 {
                return Ok(Value::list(vec![Value::Bytes(data.to_vec())]));
            }
            let size = size_u as usize;
            let n = len.div_ceil(size);
            lap(n)?;
            let out = data
                .chunks(size)
                .map(|c| Value::Bytes(c.to_vec()))
                .collect();
            Ok(Value::list(out))
        }
        StdId::BytesWindows => {
            if len == 0 || size_u > len as u128 {
                return Ok(Value::list(Vec::new()));
            }
            let size = size_u as usize;
            let n = len - size + 1;
            lap(n)?;
            let out = data
                .windows(size)
                .map(|c| Value::Bytes(c.to_vec()))
                .collect();
            Ok(Value::list(out))
        }
        StdId::BytesChunksExact => {
            if len == 0 || size_u > len as u128 {
                return Ok(Value::list(Vec::new()));
            }
            let size = size_u as usize;
            let n = len / size;
            lap(n)?;
            let out = data
                .chunks_exact(size)
                .map(|c| Value::Bytes(c.to_vec()))
                .collect();
            Ok(Value::list(out))
        }
        StdId::BytesRchunks => {
            if len == 0 {
                return Ok(Value::list(Vec::new()));
            }
            if size_u >= len as u128 {
                return Ok(Value::list(vec![Value::Bytes(data.to_vec())]));
            }
            let size = size_u as usize;
            let n = len.div_ceil(size);
            lap(n)?;
            let out = data
                .rchunks(size)
                .map(|c| Value::Bytes(c.to_vec()))
                .collect();
            Ok(Value::list(out))
        }
        _ => unreachable!("chunk_win chỉ nhận chunks/windows/chunks_exact/rchunks"),
    }
}
