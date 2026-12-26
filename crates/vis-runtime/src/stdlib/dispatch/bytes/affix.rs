// SPDX-License-Identifier: MIT OR Apache-2.0
// ST-1556 (0.41-1/VD-1106/ADR-072): `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/
// `strip_suffix` — 4 hàm tiền tố/hậu tố trên byte thô, khớp `str.remove_*`/`str.strip_*`
// (`ST-560`/`VD-646`): remove_* không lỗi (khớp ⇒ phần còn lại, không khớp/rỗng ⇒ nguyên data);
// strip_* trả `bytes?` (`Some(phần còn lại)`/`None`, rỗng ⇒ `Some(data)`).
use super::*;

pub(super) fn goi(id: StdId, data: &[u8], moc: &[u8]) -> R<Value> {
    let v = match id {
        StdId::BytesRemovePrefix => Value::Bytes(data.strip_prefix(moc).unwrap_or(data).to_vec()),
        StdId::BytesRemoveSuffix => Value::Bytes(data.strip_suffix(moc).unwrap_or(data).to_vec()),
        StdId::BytesStripPrefix => {
            Value::opt(data.strip_prefix(moc).map(|r| Value::Bytes(r.to_vec())))
        }
        StdId::BytesStripSuffix => {
            Value::opt(data.strip_suffix(moc).map(|r| Value::Bytes(r.to_vec())))
        }
        _ => unreachable!("dispatch::bytes::affix chỉ nhận remove/strip prefix/suffix"),
    };
    Ok(v)
}
