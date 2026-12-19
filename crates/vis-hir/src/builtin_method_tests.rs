// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;

#[test]
fn bang_khoa_song_anh() {
    use std::collections::HashSet;
    // 2 hàng Span/Error + 73 method lõi (59 cũ + 12 stream ST-1386 + 2 try_* ST-1415) = 75;
    // `show()` phổ quát nằm ở `SHOW_UNIVERSAL` (không tính vào `METHODS` — docs đếm +1).
    assert_eq!(
        METHODS.len(),
        98,
        "METHODS phải là 2 hàng nền + 73 method lõi (gồm 12 stream ST-1386 + 2 try_* ST-1415) + 23 method Option/Result"
    );
    let mut id_seen = HashSet::new();
    let mut pair_seen = HashSet::new();
    for m in METHODS.iter() {
        assert!(id_seen.insert(m.id), "trùng id: {:?}", m.id);
        assert!(
            pair_seen.insert((m.recv, m.ten)),
            "trùng (recv, ten): {:?} {}",
            m.recv,
            m.ten
        );
        assert_eq!(
            tra(m.recv_ten, m.ten),
            Some(m),
            "hàng tự tra chuỗi phải trúng"
        );
        assert_eq!(
            tra_id(m.recv, m.ten),
            Some(m),
            "hàng tự tra kind phải trúng"
        );
        assert!(!m.hien_thi.is_empty(), "hien_thi rỗng: {:?}", m.id);
        if m.dac_thu == DacThu::Thuong {
            assert_eq!(m.params.len(), m.arity as usize, "arity: {:?}", m.id);
        } else {
            assert!(
                m.params.is_empty(),
                "đặc thù phải để params rỗng: {:?}",
                m.id
            );
        }
    }
    assert_eq!(
        tra("Span", "to_str").map(|m| m.id),
        Some(BuiltinMethodId::SpanToStr)
    );
    assert_eq!(
        tra("Error", "show").map(|m| m.id),
        Some(BuiltinMethodId::ErrorShow)
    );
    assert_eq!(
        tra_id(RecvKind::Chan, "send").map(|m| m.id),
        Some(BuiltinMethodId::ChanSend)
    );
    assert!(tra("Span", "show").is_none());
    assert!(
        tra("*", "show").is_none(),
        "SHOW_UNIVERSAL không qua tra() wildcard"
    );
    assert!(tra("Nope", "len").is_none());
}
