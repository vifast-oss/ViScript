// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-418a (VD-499)** — `VisSet`: tập hợp **giữ thứ tự chèn**, chia sẻ qua `Rc` + CoW
//! (`Value::Set(Rc<VisSet>)`), chỉ mục băm **lười** cho set đủ lớn.
//!
//! Nhân bản chuẩn kiến trúc [`super::map::VisMap`] (ST-315b):
//! - Khoá/phần tử so bằng [`Value::eq_value`] (cùng miền số `1 == 1.0`, `0.5 == 50pct`,
//!   `-0.0 == +0.0`; `NaN` **không** bằng chính nó ⇒ mỗi lần `insert(NaN)` là một phần tử mới
//!   — y hệt quét tuyến tính trước đây).
//! - Chỉ mục băm lười dựng khi `items.len() >= NGUONG_CHI_MUC` **và** có ít nhất một phần tử
//!   vô hướng (dùng [`bam_khoa_vo_huong`], hợp đồng băm đồng nhất với `VisMap`). Phần tử phức
//!   tạp luôn rơi về quét tuyến tính nên chỉ mục **không thể** trả sai.
//! - `Clone` **cố ý bỏ** chỉ mục (bản sao của `Rc::make_mut` dựng lại theo nhu cầu). `insert()`
//!   dựng lại chỉ mục khi `index.is_none() && items.len() >= NGUONG_CHI_MUC` trước khi tra
//!   (review F3 của VisMap) để sau CoW không bị rơi về `O(N)`.

use std::collections::HashMap;
use std::fmt;
use std::hash::BuildHasherDefault;
use std::ops::Deref;

use super::show_eq::bam_khoa_vo_huong;
use super::{Fnv, Value};

/// Ngưỡng dựng chỉ mục băm (số phần tử). Dưới ngưỡng, quét tuyến tính rẻ hơn cấp phát `HashMap`.
pub const NGUONG_CHI_MUC: usize = 8;

/// Chỉ mục băm của [`VisSet`]: `dau[h]` = phần tử **mới nhất** mang băm `h`,
/// `sau[i]` = phần tử kế tiếp trong cùng bucket (`usize::MAX` = hết chuỗi).
#[derive(Default)]
pub struct SetIndex {
    dau: HashMap<u64, usize, BuildHasherDefault<Fnv>>,
    sau: Vec<usize>,
}

impl SetIndex {
    /// Dựng chỉ mục cho `items`; `None` khi dưới ngưỡng hoặc toàn phần tử không băm được.
    fn dung(items: &[Value]) -> Option<Box<SetIndex>> {
        if items.len() < NGUONG_CHI_MUC {
            return None;
        }
        let so_vo_huong = items
            .iter()
            .filter(|v| bam_khoa_vo_huong(v).is_some())
            .count();
        if so_vo_huong == 0 {
            return None;
        }
        let mut ix = SetIndex {
            dau: HashMap::with_capacity_and_hasher(so_vo_huong, BuildHasherDefault::default()),
            sau: Vec::with_capacity(items.len()),
        };
        for i in 0..items.len() {
            ix.them(items, i);
        }
        Some(Box::new(ix))
    }

    /// Nối phần tử `i` vào đầu bucket của nó (phần tử không vô hướng ⇒ chỉ đẩy ô `usize::MAX`).
    fn them(&mut self, items: &[Value], i: usize) {
        let truoc = bam_khoa_vo_huong(&items[i]).and_then(|h| self.dau.insert(h, i));
        self.sau.push(truoc.unwrap_or(usize::MAX));
    }

    /// Vị trí phần tử khớp `h` + `v` (**cũ nhất** trong bucket — chuỗi mới→cũ, nên ghi đè lần
    /// khớp cuối) để giữ hành vi "phần tử đã có" tất định.
    fn tim(&self, items: &[Value], h: u64, v: &Value) -> Option<usize> {
        let mut i = *self.dau.get(&h)?;
        let mut tim = None;
        while i != usize::MAX {
            if items[i].eq_value(v) {
                tim = Some(i);
            }
            i = self.sau[i];
        }
        tim
    }
}

/// Tập hợp giữ **thứ tự chèn**, chia sẻ qua `Rc` + CoW.
///
/// Bất biến: không có hai phần tử nào `eq_value` nhau (trừ `NaN` không bằng chính nó nên có thể
/// xuất hiện nhiều lần — đúng hành vi quét tuyến tính cũ).
pub struct VisSet {
    items: Vec<Value>,
    index: Option<Box<SetIndex>>,
}

impl Default for VisSet {
    fn default() -> Self {
        VisSet::new()
    }
}

impl Clone for VisSet {
    /// Bản sao cho `Rc::make_mut`: chép phần tử, **bỏ** chỉ mục (dựng lại khi cần).
    fn clone(&self) -> Self {
        VisSet {
            items: self.items.clone(),
            index: None,
        }
    }
}

impl fmt::Debug for VisSet {
    /// Chỉ in phần tử (không in chỉ mục) để đầu ra tất định.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.items.iter()).finish()
    }
}

impl Deref for VisSet {
    type Target = [Value];

    fn deref(&self) -> &[Value] {
        &self.items
    }
}

impl<'a> IntoIterator for &'a VisSet {
    type Item = &'a Value;
    type IntoIter = std::slice::Iter<'a, Value>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter()
    }
}

impl VisSet {
    /// Set rỗng, **không** cấp phát.
    pub fn new() -> Self {
        VisSet {
            items: Vec::new(),
            index: None,
        }
    }

    /// Set rỗng với sức chứa `n` phần tử.
    pub fn with_capacity(n: usize) -> Self {
        VisSet {
            items: Vec::with_capacity(n),
            index: None,
        }
    }

    /// Dựng từ danh sách phần tử, bỏ trùng theo `eq_value` (giữ thứ tự chèn đầu).
    pub fn from_items(items: impl IntoIterator<Item = Value>) -> Self {
        let it = items.into_iter();
        let (lo, hi) = it.size_hint();
        let mut s = VisSet::with_capacity(hi.unwrap_or(lo));
        for v in it {
            s.insert(v);
        }
        s
    }

    /// Số phần tử.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Không có phần tử nào.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Toàn bộ phần tử theo thứ tự chèn.
    pub fn as_slice(&self) -> &[Value] {
        &self.items
    }

    /// Lặp phần tử theo thứ tự chèn.
    pub fn iter(&self) -> std::slice::Iter<'_, Value> {
        self.items.iter()
    }

    /// `true` nếu set đang có chỉ mục băm (chỉ để test/đo).
    #[doc(hidden)]
    pub fn co_chi_muc(&self) -> bool {
        self.index.is_some()
    }

    /// Vị trí phần tử khớp `v` theo [`Value::eq_value`]; dùng chỉ mục khi có và vô hướng.
    fn vi_tri(&self, v: &Value) -> Option<usize> {
        if let Some(ix) = &self.index {
            if let Some(h) = bam_khoa_vo_huong(v) {
                return ix.tim(&self.items, h, v);
            }
        }
        self.items.iter().position(|x| x.eq_value(v))
    }

    /// Có phần tử `v` không.
    pub fn contains(&self, v: &Value) -> bool {
        self.vi_tri(v).is_some()
    }

    /// Chèn `v` nếu chưa có phần tử `eq_value`. Giữ thứ tự chèn, **không** ghi đè phần tử đã có.
    /// Trả `true` nếu chèn mới. `NaN` không bằng chính nó nên luôn chèn mới (giống hành vi cũ).
    pub fn insert(&mut self, v: Value) -> bool {
        // **ST-418a (review F3 VisMap)**: sau `Rc::make_mut` bản sao mất chỉ mục; dựng lại trước
        // khi tra để các lần sau không rơi về O(N).
        if self.index.is_none() && self.items.len() >= NGUONG_CHI_MUC {
            self.index = SetIndex::dung(&self.items);
        }
        if self.vi_tri(&v).is_some() {
            return false;
        }
        self.items.push(v);
        let i = self.items.len() - 1;
        match self.index.as_mut() {
            Some(ix) => ix.them(&self.items, i),
            None => self.index = SetIndex::dung(&self.items),
        }
        true
    }

    /// Xoá phần tử khớp `v`, trả `true` nếu có. Các phần tử còn lại **giữ nguyên thứ tự**.
    pub fn remove(&mut self, v: &Value) -> bool {
        let Some(i) = self.vi_tri(v) else {
            return false;
        };
        self.items.remove(i);
        self.index = SetIndex::dung(&self.items);
        true
    }

    /// Bóc toàn bộ phần tử (dùng khi đã sở hữu `VisSet`, ví dụ `Rc::try_unwrap`).
    pub fn into_items(self) -> Vec<Value> {
        self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giu_thu_tu_va_khong_trung() {
        let mut s = VisSet::new();
        assert!(s.insert(Value::Int(1)));
        assert!(s.insert(Value::Int(2)));
        assert!(!s.insert(Value::Int(1))); // không ghi đè, không thêm
        assert_eq!(s.len(), 2);
        let v: Vec<i64> = s
            .as_slice()
            .iter()
            .map(|x| match x {
                Value::Int(n) => *n,
                _ => -999,
            })
            .collect();
        assert_eq!(v, vec![1, 2]);
    }

    #[test]
    fn eq_value_so_va_nan() {
        let mut s = VisSet::new();
        assert!(s.insert(Value::Int(1)));
        assert!(!s.insert(Value::Float(1.0))); // 1 == 1.0
        assert!(s.contains(&Value::Float(1.0)));
        assert!(s.insert(Value::Percent(0.5)));
        assert!(!s.insert(Value::Float(0.5)));
        let n = s.len();
        assert!(s.insert(Value::Float(f64::NAN)));
        assert!(s.insert(Value::Float(f64::NAN))); // NaN không bằng chính nó
        assert_eq!(s.len(), n + 2);
    }

    #[test]
    fn remove_giu_thu_tu() {
        let mut s = VisSet::from_items([Value::Int(1), Value::Int(2), Value::Int(3)]);
        assert!(s.remove(&Value::Int(2)));
        assert!(!s.remove(&Value::Int(2)));
        let v: Vec<i64> = s
            .as_slice()
            .iter()
            .map(|x| match x {
                Value::Int(n) => *n,
                _ => -999,
            })
            .collect();
        assert_eq!(v, vec![1, 3]);
        assert!(s.insert(Value::Int(2)));
        let v2: Vec<i64> = s
            .as_slice()
            .iter()
            .map(|x| match x {
                Value::Int(n) => *n,
                _ => -999,
            })
            .collect();
        assert_eq!(v2, vec![1, 3, 2]);
    }

    #[test]
    fn chi_muc_luoi_va_sau_clone() {
        let mut s = VisSet::new();
        for i in 0..20 {
            s.insert(Value::Int(i));
        }
        assert!(s.co_chi_muc());
        let c = s.clone();
        assert!(!c.co_chi_muc()); // clone bỏ chỉ mục
                                  // sau clone vẫn tra đúng
        assert!(c.contains(&Value::Int(19)));
        // insert dựng lại chỉ mục khi đủ ngưỡng (F3)
        let mut s2 = c;
        s2.insert(Value::Int(100));
        assert!(s2.co_chi_muc());
        assert!(s2.contains(&Value::Int(7)));
    }
}
