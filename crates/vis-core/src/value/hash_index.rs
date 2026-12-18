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
    /// Số entry có băm `None` (không nằm trong bucket nào). `> 0` ⇒ caller **cấm** đường
    /// bucket-only và phải quét tuyến tính (một entry `None` vẫn có thể `eq` một khoá `Some`
    /// khi eq không đối xứng — record trùng tên trường, xem `bam_khoa`).
    pub(super) so_none: usize,
}

impl HashIndex {
    /// **ST-859**: chỉ mục rỗng đã cấp sẵn sức chứa `n` bucket — dùng cho `from_pairs` bulk
    /// để khỏi `HashMap` tăng dần/rehash khi chèn `n` khoá.
    pub(super) fn with_capacity(n: usize) -> Self {
        HashIndex {
            dau: HashMap::with_capacity_and_hasher(n, BuildHasherDefault::default()),
            sau: Vec::with_capacity(n),
            so_none: 0,
        }
    }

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
            so_none: 0,
        };
        for i in 0..len {
            ix.them_bam(bam(i), i);
        }
        Some(Box::new(ix))
    }

    /// **ST-865a**: dựng chỉ mục từ băm **đã tính sẵn** (mỗi khoá băm đúng một lần thay vì
    /// đếm `so_bam` rồi băm lại khi nối bucket — đường nóng `from_unique`/`MapIndex::dung`).
    pub(super) fn dung_tu_bam(hashes: &[Option<u64>]) -> Option<Box<Self>> {
        let len = hashes.len();
        if len < NGUONG_CHI_MUC {
            return None;
        }
        let so_bam = hashes.iter().filter(|h| h.is_some()).count();
        if so_bam == 0 {
            return None;
        }
        let mut ix = HashIndex {
            dau: HashMap::with_capacity_and_hasher(so_bam, BuildHasherDefault::default()),
            sau: Vec::with_capacity(len),
            so_none: 0,
        };
        for (i, h) in hashes.iter().enumerate() {
            ix.them_bam(*h, i);
        }
        Some(Box::new(ix))
    }

    /// Xoá entry `i` (**trước** khi caller dịch chuyển danh sách tại `i`): tháo `i` khỏi
    /// chuỗi bucket của nó rồi giảm mọi chỉ số lớn hơn `i` trong `dau`/`sau` — O(n) số nguyên
    /// thuần, không băm lại/không cấp phát (trước đây remove dựng lại toàn bộ chỉ mục).
    pub(super) fn xoa(&mut self, i: usize, h: Option<u64>) {
        if h.is_none() {
            debug_assert!(
                self.so_none > 0,
                "entry {i} băm None phải đã được đếm ở so_none"
            );
            self.so_none -= 1;
        }
        if let Some(h) = h {
            let mut tim_thay = false;
            if let Some(&dau) = self.dau.get(&h) {
                let mut truoc: Option<usize> = None;
                let mut cur = dau;
                while cur != usize::MAX {
                    let nxt = self.sau[cur];
                    if cur == i {
                        tim_thay = true;
                        match truoc {
                            None => {
                                if nxt == usize::MAX {
                                    self.dau.remove(&h);
                                } else {
                                    self.dau.insert(h, nxt);
                                }
                            }
                            Some(p) => self.sau[p] = nxt,
                        }
                        break;
                    }
                    truoc = Some(cur);
                    cur = nxt;
                }
            }
            debug_assert!(tim_thay, "entry {i} phải nằm trong bucket {h}");
        }
        let cuoi = i + 1 == self.sau.len();
        self.sau.remove(i);
        if !cuoi {
            // Xoá-phần-tử-cuối: không còn chỉ số > i nên hai vòng dịch chỉ số vô ích.
            for v in self.dau.values_mut() {
                if *v > i {
                    *v -= 1;
                }
            }
            for s in self.sau.iter_mut() {
                if *s != usize::MAX && *s > i {
                    *s -= 1;
                }
            }
        }
    }

    /// **ST-859**: tìm phần tử khớp **cũ nhất** trong bucket `h` (theo `khop`) **hoặc**
    /// nối entry mới `i` vào đầu bucket — một lần dò `HashMap` bằng `entry` (thay vì
    /// `get`/`co` rồi `insert` = 2 probe). Chỉ dùng khi `so_none == 0` và `h` băm được.
    pub(super) fn tim_hoac_them(
        &mut self,
        h: u64,
        i: usize,
        mut khop: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        use std::collections::hash_map::Entry;
        match self.dau.entry(h) {
            Entry::Occupied(mut e) => {
                let head = *e.get();
                let mut cur = head;
                let mut tim = None;
                while cur != usize::MAX {
                    if khop(cur) {
                        tim = Some(cur);
                    }
                    cur = self.sau[cur];
                }
                if tim.is_none() {
                    *e.get_mut() = i;
                    self.sau.push(head);
                }
                tim
            }
            Entry::Vacant(e) => {
                e.insert(i);
                self.sau.push(usize::MAX);
                None
            }
        }
    }

    /// **ST-1299** — đặt trước sức chứa để chèn bulk tới `total` entry (không gọi khi
    /// `total < sau.len()`); giữ nguyên nội dung/chuỗi bucket hiện có.
    pub(super) fn reserve_to(&mut self, total: usize) {
        let them_dau = total.saturating_sub(self.dau.len());
        if them_dau > 0 {
            self.dau.reserve(them_dau);
        }
        let them_sau = total.saturating_sub(self.sau.len());
        if them_sau > 0 {
            self.sau.reserve(them_sau);
        }
    }

    /// Nối entry `i` vào đầu bucket (băm `None` ⇒ chỉ đẩy ô `usize::MAX`).
    #[inline]
    pub(super) fn them_bam(&mut self, h: Option<u64>, i: usize) {
        if h.is_none() {
            self.so_none += 1;
        }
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
        assert_eq!(ix.so_none, 0);
        let ix2 = HashIndex::dung(8, 6, |i| if i < 6 { Some(i as u64) } else { None })
            .expect("6 khoá băm được phải dựng chỉ mục");
        assert_eq!(ix2.so_none, 2, "hai entry băm None phải được đếm");
        assert_eq!(ix.sau.len(), 8, "mỗi entry một ô `sau`");
        assert!(ix.dau.contains_key(&7));
    }

    #[test]
    fn xoa_cuoi_giu_nguyen_bucket() {
        // Bucket theo băm i/3: 0:[2,1,0] 1:[5,4,3] 2:[7,6] (đầu → cuối chuỗi).
        let mut ix = HashIndex::dung(8, 8, |i| Some((i / 3) as u64)).expect("đủ ngưỡng");
        ix.xoa(7, Some(2));
        assert_eq!(ix.sau.len(), 7, "xoá cuối chỉ pop, không dịch chỉ số");
        assert_eq!(ix.dau.get(&2), Some(&6), "đầu bucket 2 giữ nguyên");
        assert_eq!(ix.sau[6], usize::MAX, "đuôi bucket 2 còn 6");
        ix.xoa(6, Some(2));
        assert_eq!(ix.dau.get(&2), None, "xoá nốt cuối ⇒ bucket 2 rỗng");
        assert_eq!(ix.sau.len(), 6);
    }

    #[test]
    fn xoa_cuoi_toan_bo_giam_dan() {
        // Drain giảm dần toàn bộ: chỉ đi fast-path, kết thúc phải sạch.
        let mut ix = HashIndex::dung(8, 8, |i| Some((i % 3) as u64)).expect("đủ ngưỡng");
        for i in (0..8).rev() {
            ix.xoa(i, Some((i % 3) as u64));
            assert_eq!(ix.sau.len(), i);
        }
        assert!(ix.dau.is_empty(), "drain hết ⇒ mọi bucket rỗng");
        assert_eq!(ix.so_none, 0);
    }

    #[test]
    fn xoa_giu_chuoi_va_dich_chi_so() {
        // Bucket theo băm i/3: 0:[2,1,0] 1:[5,4,3] 2:[7,6] (đầu → cuối chuỗi).
        let mut ix = HashIndex::dung(8, 8, |i| Some((i / 3) as u64)).expect("đủ ngưỡng");
        ix.xoa(4, Some(1));
        assert_eq!(ix.sau.len(), 7);
        assert_eq!(ix.dau.get(&1), Some(&4), "đầu bucket 1: cũ 5 -> 4 sau dịch");
        assert_eq!(ix.dau.get(&2), Some(&6));
        assert_eq!(ix.sau[4], 3, "mắt xích cũ 5 (nay 4) trỏ tới cũ 3");
        ix.xoa(2, Some(0));
        assert_eq!(ix.sau.len(), 6);
        assert_eq!(ix.dau.get(&0), Some(&1), "đầu bucket 0 sau tháo cũ 2");
        assert_eq!(ix.dau.get(&1), Some(&3));
    }
}
