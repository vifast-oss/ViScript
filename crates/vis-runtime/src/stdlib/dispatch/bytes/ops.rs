// SPDX-License-Identifier: MIT OR Apache-2.0
// ST-1553 (0.40-1/VD-1104/ADR-071): `bytes.is_empty`/`repeat`/`reverse` — rỗng ⇔ true;
// repeat nối n bản sao (n < 0 trap VS0501, rỗng ⇒ b"" mọi n >= 0, vượt MAX_BYTES trap);
// reverse đảo thứ tự byte, nhị phân thật; không kênh lỗi.
use super::*;

pub(super) fn goi(name: &str, id: StdId, args: &[Value], span: Span) -> R<Value> {
    match id {
        StdId::BytesIsEmpty => Ok(Value::Bool(bytes_arg(args, 0, name).is_empty())),
        StdId::BytesReverse => {
            let mut out = bytes_arg(args, 0, name).to_vec();
            out.reverse();
            Ok(Value::Bytes(out))
        }
        StdId::BytesRepeat => {
            let data = bytes_arg(args, 0, name);
            let Value::Int(n) = &args[1] else {
                unreachable!("`{name}`: đối số 2 đã được kiểm là int")
            };
            let n = *n;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số lần lặp phải ≥ 0, được {n}"),
                    span,
                ));
            }
            if data.is_empty() {
                return Ok(Value::Bytes(Vec::new()));
            }
            let tong: u128 = (data.len() as u128).saturating_mul(n as u128);
            if tong > MAX_BYTES as u128 {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({tong} byte > 10^7)"),
                    span,
                ));
            }
            let Ok(n) = usize::try_from(n) else {
                return Err(loi(format!("`{name}`: kết quả quá lớn"), span));
            };
            let mut out = Vec::with_capacity(tong as usize);
            for _ in 0..n {
                out.extend_from_slice(data);
            }
            Ok(Value::Bytes(out))
        }
        _ => unreachable!("dispatch::bytes::ops chỉ nhận is_empty/repeat/reverse"),
    }
}
