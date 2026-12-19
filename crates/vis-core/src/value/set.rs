// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-418a (VD-499)** — `VisSet`: tập hợp **giữ thứ tự chèn**, chia sẻ qua `Rc` + CoW
//! (`Value::Set(Rc<VisSet>)`), chỉ mục băm **lười** cho set đủ lớn.
//!
//! Nhân bản chuẩn kiến trúc [`super::map::VisMap`] (ST-315b):
//! - Khoá/phần tử so bằng [`Value::eq_value`] (cùng miền số `1 == 1.0`, `0.5 == 50pct`,
//!   `-0.0 == +0.0`; `NaN` **không** bằng chính nó ⇒ mỗi lần `insert(NaN)` là một phần tử mới
//!   — y hệt quét tuyến tính trước đây).
//! - Chỉ mục băm lười dựng khi `items.len() >= NGUONG_CHI_MUC` **và** có ít nhất một phần tử
//!   băm được (dùng [`bam_khoa`], hợp đồng băm đồng nhất với `VisMap`). Phần tử `None`
//!   rơi về quét tuyến tính; khi chỉ mục chứa entry `None` nào (`so_none > 0`) thì **mọi**
//!   tra đều quét để giữ ngữ nghĩa `eq` không đối xứng, nên chỉ mục **không thể** trả sai.
//! - **ST-421e (VD-504)**: `Clone` **chép cả** chỉ mục (memcpy) thay vì bỏ rồi băm lại N phần
//!   tử ở `insert` đầu tiên sau CoW (vd `union`). `insert()` vẫn dựng chỉ mục khi
//!   `index.is_none() && items.len() >= NGUONG_CHI_MUC` (đường dựng từ `Vec` chưa có chỉ mục).

use std::fmt;
use std::ops::Deref;

use super::show_eq::{bam_khoa, EqMemo};
use super::Value;

/// Ngưỡng dựng chỉ mục băm (số phần tử). Dưới ngưỡng, quét tuyến tính rẻ hơn cấp phát `HashMap`.
pub const NGUONG_CHI_MUC: usize = super::hash_index::NGUONG_CHI_MUC;

/// Chỉ mục băm của [`VisSet`] — wrapper mỏng quanh lõi `HashIndex` dùng chung.
#[derive(Default, Clone)]
pub struct SetIndex {
    pub(super) ix: super::hash_index::HashIndex,
}

impl SetIndex {
    fn dung(items: &[Value]) -> Option<Box<SetIndex>> {
        let so_vo_huong = items.iter().filter(|v| bam_khoa(v).is_some()).count();
        super::hash_index::HashIndex::dung(items.len(), so_vo_huong, |i| bam_khoa(&items[i]))
            .map(|h| Box::new(SetIndex { ix: *h }))
    }

    fn dung_tu_bam(hashes: &[Option<u64>]) -> Option<Box<SetIndex>> {
        super::hash_index::HashIndex::dung_tu_bam(hashes).map(|h| Box::new(SetIndex { ix: *h }))
    }

    /// **ST-865a**: bản sao cho `union`, đặt trước chỗ `sau`; **không** gọi `dau.reserve`
    /// (rehash lại 1000 bucket đã clone đắt hơn để `HashMap` tự phình khi chèn phần tử mới).
    fn clone_mo_rong_cho(&self, them: usize) -> Box<SetIndex> {
        let mut ix = self.clone();
        ix.ix.sau.reserve(them);
        Box::new(ix)
    }

    /// Xoá phần tử `i` khỏi chỉ mục (đi trước dịch chuyển `items`).
    fn xoa(&mut self, i: usize, h: Option<u64>) {
        self.ix.xoa(i, h);
    }

    /// Nối phần tử `i` vào đầu bucket của nó (nhận sẵn băm).
    fn them_bam(&mut self, h: Option<u64>, i: usize) {
        self.ix.them_bam(h, i);
    }

    /// **ST-420b (VD-503)** — chỉ cần **có/không**: thoát ngay ở phần tử khớp đầu tiên.
    fn co_voi(&self, items: &[Value], h: u64, v: &Value, memo: &mut EqMemo) -> bool {
        let Some(mut i) = self.ix.dau.get(&h).copied() else {
            return false;
        };
        while i != usize::MAX {
            if items[i].eq_voi(v, memo) {
                return true;
            }
            i = self.ix.sau[i];
        }
        false
    }

    /// Vị trí phần tử khớp `h` + `v` (**cũ nhất** trong bucket).
    fn tim(&self, items: &[Value], h: u64, v: &Value) -> Option<usize> {
        let mut i = *self.ix.dau.get(&h)?;
        let mut tim = None;
        while i != usize::MAX {
            if items[i].eq_value(v) {
                tim = Some(i);
            }
            i = self.ix.sau[i];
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
    /// Bản sao cho `Rc::make_mut`: chép phần tử **và** chỉ mục.
    ///
    /// **ST-421e (VD-504)** — bản cũ bỏ chỉ mục rồi `insert` dựng lại từ đầu (1000+ FNV +
    /// 1000 `HashMap::insert`) ở `union`; chép chỉ mục là memcpy nên luôn rẻ hơn. Chỉ mục chỉ
    /// chứa `u64`/`usize`, không chứa `Value` ⇒ không thêm cạnh GC.
    fn clone(&self) -> Self {
        VisSet {
            items: self.items.clone(),
            index: self.index.clone(),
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
            if ix.ix.so_none == 0 {
                if let Some(h) = bam_khoa(v) {
                    return ix.tim(&self.items, h, v);
                }
            }
        }
        self.items.iter().position(|x| x.eq_value(v))
    }

    /// **ST-928 (911-A)** — như [`Self::contains`] nhưng dùng chung memo của lần `eq_value`
    /// gốc quanh nó. `contains` công khai bọc hàm này với memo rỗng.
    pub(super) fn contains_voi(&self, v: &Value, memo: &mut EqMemo) -> bool {
        if let Some(ix) = &self.index {
            if ix.ix.so_none == 0 {
                if let Some(h) = bam_khoa(v) {
                    return ix.co_voi(&self.items, h, v, memo);
                }
            }
        }
        self.items.iter().any(|x| x.eq_voi(v, memo))
    }

    /// Có phần tử `v` không.
    pub fn contains(&self, v: &Value) -> bool {
        self.contains_voi(v, &mut EqMemo::default())
    }

    /// **ST-420b (VD-503)** — dựng set từ các phần tử **đã duy nhất** (caller bảo đảm; dùng cho
    /// `intersect`/`diff` vốn lọc từ một set), dựng chỉ mục băm **một lần** thay vì tra từng
    /// phần tử như `insert`.
    pub fn from_unique(items: Vec<Value>) -> Self {
        let index = SetIndex::dung(&items);
        VisSet { items, index }
    }

    /// **ST-420b (VD-503)** — đặt trước sức chứa cho `items` (dùng cho `union`).
    pub fn reserve(&mut self, them: usize) {
        self.items.reserve(them);
    }

    /// **ST-1299** — đặt trước sức chứa cho `items` **và** chỉ mục băm khi biết trước số
    /// phần tử sắp chèn (vòng `SetAddIncLoop`); dựng chỉ mục sẵn nếu đủ ngưỡng để khỏi
    /// rehash tăng dần. Không đổi nội dung/thứ tự/ngữ nghĩa `insert`.
    pub fn reserve_cho_chen(&mut self, them: usize) {
        let total = self.items.len().saturating_add(them);
        self.items.reserve(them);
        if total < NGUONG_CHI_MUC {
            return;
        }
        match &mut self.index {
            Some(ix) => ix.ix.reserve_to(total),
            None => {
                let mut ix = super::hash_index::HashIndex::with_capacity(total);
                for (i, v) in self.items.iter().enumerate() {
                    ix.them_bam(bam_khoa(v), i);
                }
                self.index = Some(Box::new(SetIndex { ix }));
            }
        }
    }

    /// **ST-865a** — `self ∪ other` một lượt: cấp `Vec` đúng `self.len()+other.len()` (tránh
    /// clone rồi `reserve` cấp lại), chép chỉ mục + chỗ sẵn rồi `insert` phần tử `other` theo
    /// đúng thứ tự/thuật toán cũ. Kết quả độc lập với `self`/`other`; `NaN` vẫn chèn mới.
    pub fn union_voi(&self, other: &VisSet) -> VisSet {
        let cap = self.items.len() + other.items.len();
        let mut items = Vec::with_capacity(cap);
        items.extend(self.items.iter().cloned());
        let index = self
            .index
            .as_ref()
            .map(|ix| ix.clone_mo_rong_cho(other.items.len()));
        let mut s = VisSet { items, index };
        for v in &other.items {
            s.insert(v.clone());
        }
        s
    }

    /// **ST-865a** — `self ∩ other` (`giu_khi_co=true`) hoặc `self \ other` (`giu_khi_co=false`):
    /// băm mỗi phần tử `self` **một lần** cho cả bước tra `other` lẫn dựng chỉ mục kết quả
    /// (`dung_tu_bam`), giữ đúng thứ tự `self`, `NaN`/phần tử không băm vẫn quét tuyến tính.
    pub fn loc_giu(&self, other: &VisSet, giu_khi_co: bool) -> VisSet {
        let cap = if giu_khi_co {
            self.items.len().min(other.items.len())
        } else {
            self.items.len()
        };
        let mut out: Vec<Value> = Vec::with_capacity(cap);
        let usable = other.index.as_ref().filter(|ix| ix.ix.so_none == 0);
        if let Some(ix) = usable {
            let mut hashes: Vec<Option<u64>> = Vec::with_capacity(cap);
            let mut memo = EqMemo::default();
            for v in &self.items {
                let h = bam_khoa(v);
                let co = match h {
                    Some(hh) => ix.co_voi(&other.items, hh, v, &mut memo),
                    None => other.items.iter().any(|x| x.eq_voi(v, &mut memo)),
                };
                if co == giu_khi_co {
                    out.push(v.clone());
                    hashes.push(h);
                }
            }
            let index = SetIndex::dung_tu_bam(&hashes);
            VisSet { items: out, index }
        } else {
            for v in &self.items {
                let co = other.items.iter().any(|x| x.eq_value(v));
                if co == giu_khi_co {
                    out.push(v.clone());
                }
            }
            VisSet::from_unique(out)
        }
    }

    /// Chèn `v` nếu chưa có phần tử `eq_value`. Giữ thứ tự chèn, **không** ghi đè phần tử đã có.
    /// Trả `true` nếu chèn mới. `NaN` không bằng chính nó nên luôn chèn mới (giống hành vi cũ).
    pub fn insert(&mut self, v: Value) -> bool {
        // **ST-418a (review F3 VisMap)**: sau `Rc::make_mut` bản sao mất chỉ mục; dựng lại trước
        // khi tra để các lần sau không rơi về O(N).
        if self.index.is_none() && self.items.len() >= NGUONG_CHI_MUC {
            self.index = SetIndex::dung(&self.items);
        }
        // **ST-420b (VD-503)**: băm **một lần** cho cả bước tra lẫn bước nối bucket.
        // **ST-859**: set nhỏ (chưa có chỉ mục) khỏi băm; chỉ mục sẵn + khoá vô hướng ⇒
        // `tim_hoac_them` một probe thay cho `co` rồi `them_bam`.
        let h = if self.index.is_some() {
            bam_khoa(&v)
        } else {
            None
        };
        if let (Some(ix), Some(h)) = (self.index.as_mut(), h) {
            if ix.ix.so_none == 0 {
                let i = self.items.len();
                let tim = {
                    let items = &self.items;
                    ix.ix.tim_hoac_them(h, i, |j| items[j].eq_value(&v))
                };
                if tim.is_some() {
                    return false;
                }
                self.items.push(v);
                return true;
            }
        }
        let da_co = match (&self.index, h) {
            (Some(ix), Some(h)) if ix.ix.so_none == 0 => {
                ix.co_voi(&self.items, h, &v, &mut EqMemo::default())
            }
            _ => self.items.iter().any(|x| x.eq_value(&v)),
        };
        if da_co {
            return false;
        }
        self.items.push(v);
        let i = self.items.len() - 1;
        match self.index.as_mut() {
            Some(ix) => ix.them_bam(h, i),
            None if self.items.len() >= NGUONG_CHI_MUC => self.index = SetIndex::dung(&self.items),
            None => {}
        }
        true
    }

    /// Xoá phần tử khớp `v`, trả `true` nếu có. Các phần tử còn lại **giữ nguyên thứ tự**.
    pub fn remove(&mut self, v: &Value) -> bool {
        let Some(i) = self.vi_tri(v) else {
            return false;
        };
        let h = bam_khoa(&self.items[i]);
        self.items.remove(i);
        if let Some(ix) = &mut self.index {
            ix.xoa(i, h);
        }
        true
    }

    /// Bóc toàn bộ phần tử (dùng khi đã sở hữu `VisSet`, ví dụ `Rc::try_unwrap`).
    /// **ST-1407** — lấy phần tử ra khỏi `&mut self` (dùng cho `Drop` lặp; không rời field khi
    /// `VisSet` cài `Drop`).
    pub(crate) fn take_items(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.items)
    }

    pub fn into_items(mut self) -> Vec<Value> {
        std::mem::take(&mut self.items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **ST-859**: `insert` một probe (`tim_hoac_them`) giữ đúng thứ tự, trùng loại trừ,
    /// NaN chèn mới, và chuyển ngưỡng chỉ mục ở phần tử thứ 8.
    #[test]
    fn insert_mot_probe_qua_nguong_va_lap_lai() {
        let mut s = VisSet::new();
        for i in 0..200 {
            assert!(s.insert(Value::Int(i)));
        }
        for i in 0..200 {
            assert!(!s.insert(Value::Int(i)), "trùng {i}");
            if i % 17 == 0 {
                assert!(s.contains(&Value::Float(i as f64)));
            }
        }
        assert!(s.insert(Value::Float(f64::NAN)));
        assert!(s.insert(Value::Float(f64::NAN)));
        assert_eq!(s.len(), 202);
        let ds: Vec<i64> = s
            .as_slice()
            .iter()
            .filter_map(|v| match v {
                Value::Int(n) => Some(*n),
                _ => None,
            })
            .collect();
        assert_eq!(ds, (0..200).collect::<Vec<_>>());
    }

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
        // **ST-421e (VD-504)**: clone **giữ** chỉ mục (memcpy, rẻ hơn băm lại N phần tử).
        assert!(c.co_chi_muc());
        // sau clone vẫn tra đúng
        assert!(c.contains(&Value::Int(19)));
        // insert dựng lại chỉ mục khi đủ ngưỡng (F3)
        let mut s2 = c;
        s2.insert(Value::Int(100));
        assert!(s2.co_chi_muc());
        assert!(s2.contains(&Value::Int(7)));
    }

    /// **ST-420b (VD-503)** — `from_unique` cho đúng tập phần tử (giữ thứ tự), `contains` khớp
    /// quét tuyến tính và chỉ mục dựng **một lần**; `reserve` không đổi ngữ nghĩa.
    #[test]
    fn from_unique_va_contains_nhanh() {
        let items: Vec<Value> = (0..32).map(Value::Int).collect();
        let s = VisSet::from_unique(items);
        assert_eq!(s.len(), 32);
        assert!(s.co_chi_muc(), "đủ ngưỡng phải dựng chỉ mục một lần");
        for i in 0..32 {
            assert!(s.contains(&Value::Int(i)));
            assert!(!s.contains(&Value::Int(i + 1000)));
        }
        // Thứ tự chèn được giữ nguyên (không sắp xếp lại).
        let dau: Vec<i64> = s
            .as_slice()
            .iter()
            .take(3)
            .map(|v| match v {
                Value::Int(n) => *n,
                _ => -1,
            })
            .collect();
        assert_eq!(dau, vec![0, 1, 2]);

        let mut s2 = VisSet::new();
        s2.reserve(100);
        for i in 0..16 {
            s2.insert(Value::Int(i));
        }
        s2.reserve(50);
        assert_eq!(s2.len(), 16);
    }

    /// **ST-865a**: `union_voi`/`loc_giu` phải y hệt thuật toán cũ (`insert`/`contains` +
    /// `from_unique`) về thứ tự, trùng số học, `NaN`, phần tử không băm, set rỗng và alias.
    #[test]
    fn union_voi_va_loc_giu_khop_tham_chieu() {
        let a = VisSet::from_items([
            Value::Int(0),
            Value::Int(1),
            Value::Int(2),
            Value::Float(1.0),
            Value::Str("x".into()),
            Value::Percent(0.5),
            Value::Float(0.5),
            Value::Float(f64::NAN),
            Value::Float(f64::NAN),
            Value::Builtin("f"),
        ]);
        let b = VisSet::from_items([
            Value::Int(2),
            Value::Int(7),
            Value::Int(8),
            Value::Int(9),
            Value::Int(10),
            Value::Float(1.0),
            Value::Str("x".into()),
            Value::Float(f64::NAN),
            Value::Builtin("g"),
        ]);
        let a_giu = format!("{:?}", a.as_slice());
        let union_moi = a.union_voi(&b);
        let mut union_cu = a.clone();
        union_cu.reserve(b.len());
        for v in b.iter() {
            union_cu.insert(v.clone());
        }
        assert_eq!(
            format!("{:?}", union_moi.as_slice()),
            format!("{:?}", union_cu.as_slice())
        );
        assert_eq!(a_giu, format!("{:?}", a.as_slice()), "union không sửa a");

        let inter_moi = a.loc_giu(&b, true);
        let mut inter_cu = Vec::new();
        for v in a.iter() {
            if b.contains(v) {
                inter_cu.push(v.clone());
            }
        }
        assert_eq!(
            format!("{:?}", inter_moi.as_slice()),
            format!("{:?}", VisSet::from_unique(inter_cu).as_slice())
        );
        assert!(inter_moi.contains(&Value::Int(2)));

        let diff_moi = a.loc_giu(&b, false);
        let mut diff_cu = Vec::new();
        for v in a.iter() {
            if !b.contains(v) {
                diff_cu.push(v.clone());
            }
        }
        assert_eq!(
            format!("{:?}", diff_moi.as_slice()),
            format!("{:?}", VisSet::from_unique(diff_cu).as_slice())
        );
        assert!(diff_moi.contains(&Value::Int(0)));
        assert!(
            !diff_moi.contains(&Value::Int(1)),
            "Float(1.0) của b khớp Int(1)"
        );

        // Cả hai bên đều có chỉ mục (≥8 phần tử băm được) và alias không đổi.
        let lon_a = VisSet::from_items((0..64).map(Value::Int));
        let lon_b = VisSet::from_items((32..96).map(Value::Int));
        assert!(lon_a.co_chi_muc() && lon_b.co_chi_muc());
        let u = lon_a.union_voi(&lon_b);
        assert_eq!(u.len(), 96);
        assert!(u.co_chi_muc());
        assert!(u.contains(&Value::Int(95)));
        let i = lon_a.loc_giu(&lon_b, true);
        assert_eq!(i.len(), 32);
        assert!(i.co_chi_muc());
        assert!(i.contains(&Value::Int(32)) && !i.contains(&Value::Int(31)));
        let d = lon_a.loc_giu(&lon_b, false);
        assert_eq!(d.len(), 32);
        assert!(d.contains(&Value::Int(0)) && !d.contains(&Value::Int(32)));
        assert_eq!(lon_a.len(), 64, "alias a giữ nguyên");
        // Set rỗng / dưới ngưỡng.
        let rong = VisSet::new();
        assert!(rong.union_voi(&a).contains(&Value::Int(1)));
        assert_eq!(a.loc_giu(&rong, true).len(), 0);
        assert_eq!(a.loc_giu(&rong, false).len(), a.len());
    }

    /// **ST-865a P4**: băm số nguyên thẳng phải giữ `eq_value ⇒ cùng băm` ở mọi biên 2^53,
    /// `-0.0`, `i64::MIN/MAX`, `Percent`/`Float`, và `contains` không mất khoá.
    #[test]
    fn bam_so_nguyen_thang_khop_eq_bien_2_53() {
        let lim = 1i64 << 53;
        let pairs = [
            (Value::Int(0), Value::Float(0.0)),
            (Value::Int(0), Value::Float(-0.0)),
            (Value::Int(-1), Value::Float(-1.0)),
            (Value::Int(1), Value::Float(1.0)),
            (Value::Percent(0.5), Value::Float(0.5)),
            (Value::Int(lim - 1), Value::Float((lim - 1) as f64)),
            (Value::Int(lim), Value::Float(lim as f64)),
            (Value::Int(lim + 1), Value::Float(lim as f64)),
            (Value::Int(-lim), Value::Float(-lim as f64)),
            (Value::Int(-lim - 1), Value::Float(-lim as f64)),
            (
                Value::Int(i64::MIN),
                Value::Float(-9_223_372_036_854_775_808.0),
            ),
            (
                Value::Int(i64::MAX),
                Value::Float(9_223_372_036_854_775_808.0),
            ),
        ];
        for (a, b) in &pairs {
            assert!(a.eq_value(b), "cặp phải eq: {} {}", a.show(), b.show());
            assert_eq!(
                bam_khoa(a),
                bam_khoa(b),
                "eq phải cùng băm: {} {}",
                a.show(),
                b.show()
            );
        }
        let mut s = VisSet::from_items((0..32).map(Value::Int));
        assert!(s.contains(&Value::Float(31.0)));
        assert!(s.contains(&Value::Float(0.0)));
        assert!(!s.contains(&Value::Percent(0.0)), "Percent không eq Int");
        s.insert(Value::Int(lim));
        assert!(!s.insert(Value::Float(lim as f64)), "2^53 trùng miền");
        assert!(s.insert(Value::Int(lim + 1))); // khác Int(lim) dù cast f64 bằng Float(lim)
        assert!(s.contains(&Value::Float(lim as f64)));
    }

    /// **ST-1299**: `reserve_cho_chen` (đặt trước `items` + chỉ mục) phải khớp `insert` tuần tự
    /// về thứ tự, trùng số học, `NaN`, phần tử không băm và set nhỏ dưới ngưỡng.
    #[test]
    fn reserve_cho_chen_khop_insert_tuan_tu() {
        let items = [
            Value::Int(0),
            Value::Int(1),
            Value::Float(1.0),
            Value::Str("x".into()),
            Value::Percent(0.5),
            Value::Float(0.5),
            Value::Float(f64::NAN),
            Value::Float(f64::NAN),
            Value::Builtin("f"),
            Value::Int(123456),
            Value::Str("một chuỗi dài hơn tám byte".into()),
        ];
        for start in [0usize, 3, 8, items.len()] {
            let mut a = VisSet::new();
            for v in items.iter().take(start) {
                a.insert(v.clone());
            }
            let mut b = a.clone();
            b.reserve_cho_chen(items.len() - start);
            for v in items.iter().skip(start) {
                a.insert(v.clone());
                b.insert(v.clone());
            }
            assert_eq!(format!("{:?}", a.as_slice()), format!("{:?}", b.as_slice()));
            for v in &items {
                assert_eq!(a.contains(v), b.contains(v));
            }
        }
        // Dưới ngưỡng: không tạo chỉ mục; đủ ngưỡng: tạo sẵn và chèn/nhận đúng.
        let mut nho = VisSet::new();
        nho.reserve_cho_chen(3);
        assert!(!nho.co_chi_muc());
        nho.insert(Value::Int(1));
        assert!(nho.contains(&Value::Int(1)));
        let mut lon = VisSet::new();
        lon.reserve_cho_chen(64);
        assert!(lon.co_chi_muc());
        for i in 0..64 {
            assert!(lon.insert(Value::Int(i)));
        }
        assert_eq!(lon.len(), 64);
        for i in 0..64 {
            assert!(lon.contains(&Value::Int(i)));
        }
    }

    /// Phần tử phức tạp (không băm) vẫn chỉ quét tuyến tính — `from_unique` không được dựng
    /// chỉ mục rỗng làm sai `contains`.
    #[test]
    fn from_unique_khoa_phuc_tap_van_dung() {
        let items = vec![
            Value::list(vec![Value::Int(1)]),
            Value::list(vec![Value::Int(2)]),
        ];
        let s = VisSet::from_unique(items);
        assert!(!s.co_chi_muc());
        assert!(s.contains(&Value::list(vec![Value::Int(2)])));
        assert!(!s.contains(&Value::list(vec![Value::Int(3)])));
    }
}
