// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 172 (VD-570)** — lõi chỉ mục băm **dùng chung** cho [`super::VisMap`]/[`super::VisSet`].
//!
//! Trước đây `MapIndex`/`SetIndex` giữ hai bản `dau`/`sau` + `dung`/`them_bam` gần như trùng;
//! tệp này là **một** hiện thực. `MapIndex`/`SetIndex` chỉ còn wrapper mỏng với phép tra riêng
//! (`tim` oldest-match, `co` early-exit, `co_cap` map).

use std::collections::HashMap;
use std::hash::BuildHasherDefault;

use super::show_eq::IdHash;

/// Ngưỡng dựng chỉ mục băm (số entry). Dưới ngưỡng, quét tuyến tính rẻ hơn cấp phát `HashMap`.
pub(super) const NGUONG_CHI_MUC: usize = 8;

/// `dau[h]` = entry **mới nhất** mang băm `h`; `sau[i]` = entry kế trong bucket
/// (`usize::MAX` = hết chuỗi). `sau` có một ô cho **mỗi** entry (kể cả khoá không băm được).
#[derive(Default, Clone)]
pub(super) struct HashIndex {
    pub(super) dau: HashMap<u64, usize, BuildHasherDefault<IdHash>>,
    pub(super) sau: Vec<usize>,
}

impl HashIndex {
    /// Dựng chỉ mục; `None` khi dưới ngưỡng **hoặc** toàn khoá không băm được (map/set nhỏ
    /// hoặc toàn khoá phức tạp ⇒ 0 cấp phát chỉ mục).
    pub(super) fn dung(
        len: usize,
        so_bam: usize,
        bam: impl Fn(usize) -> Option<u64>,
    ) -> Option<Box<Self>> {
        if len < NGUONG_CHI_MUC || so_bam == 0 {
            return None;
        }
        let mut ix = HashIndex {
            dau: HashMap::with_capacity_and_hasher(so_bam, BuildHasherDefault::default()),
            sau: Vec::with_capacity(len),
        };
        for i in 0..len {
            ix.them_bam(bam(i), i);
        }
        Some(Box::new(ix))
    }

    /// Nối entry `i` vào đầu bucket (băm `None` ⇒ chỉ đẩy ô `usize::MAX`).
    #[inline]
    pub(super) fn them_bam(&mut self, h: Option<u64>, i: usize) {
        let truoc = h.and_then(|h| self.dau.insert(h, i));
        self.sau.push(truoc.unwrap_or(usize::MAX));
    }
}

#[cfg(test)]
mod s172_tests {
    use super::*;

    #[test]
    fn nguong_va_so_khoa_bam() {
        assert!(HashIndex::dung(7, 7, |i| Some(i as u64)).is_none());
        assert!(HashIndex::dung(8, 0, |_| None).is_none());
        let ix = HashIndex::dung(8, 8, |i| Some(i as u64)).expect("đủ ngưỡng");
        assert_eq!(ix.sau.len(), 8, "mỗi entry một ô `sau`");
        assert!(ix.dau.contains_key(&7));
    }
}
