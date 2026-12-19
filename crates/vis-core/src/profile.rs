// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1390 (0.13-6d, ADR-040)** — bộ đếm lời gọi hàm tối thiểu cho `vis run --profile`.
//!
//! Bật **tắt mặc định** theo luồng (thread-local): engine chỉ gọi [`ghi_nhan_goi`] khi cờ
//! `profile_on` của nó bật (lấy từ [`dang_thu_goi`] lúc dựng VM/Interp). Khi không bật, đường
//! chạy không chạm tới bộ đếm này. Không đổi `Value`, VBC1, cache key hay ngữ nghĩa chương trình.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

thread_local! {
    static DANG_THU: Cell<bool> = const { Cell::new(false) };
    static BAN_GHI: RefCell<BTreeMap<String, u64>> = const { RefCell::new(BTreeMap::new()) };
}

/// Có đang thu thập lời gọi trên luồng hiện tại không (dùng để chốt `profile_on` lúc dựng
/// VM/Interp — không gọi trong đường nóng).
#[inline]
pub fn dang_thu_goi() -> bool {
    DANG_THU.with(|c| c.get())
}

/// Bắt đầu một lượt thu thập trên luồng hiện tại (xoá bộ đếm cũ).
pub fn bat_dau_thu_goi() {
    BAN_GHI.with(|m| m.borrow_mut().clear());
    DANG_THU.with(|c| c.set(true));
}

/// Kết thúc lượt thu thập và trả danh sách `(tên, số lần gọi)` đã sắp theo byte của tên.
pub fn ket_thuc_thu_goi() -> Vec<(String, u64)> {
    DANG_THU.with(|c| c.set(false));
    BAN_GHI.with(|m| std::mem::take(&mut *m.borrow_mut()).into_iter().collect())
}

/// Chuẩn hoá tên hàm cho tất định giữa hai engine: bỏ tiền tố module/kiểu (`A::f` → `f`),
/// bỏ hậu tố `$async`, gọi closure/lambda ẩn danh là `<lambda>`.
pub fn chuan_hoa_ten_goi(ten: &str) -> &str {
    let ten = ten.rsplit("::").next().unwrap_or(ten);
    let ten = ten.strip_suffix("$async").unwrap_or(ten);
    if ten.is_empty() || ten == "<closure>" {
        "<lambda>"
    } else {
        ten
    }
}

/// Ghi nhận một lời gọi hàm người dùng. Rẻ khi tắt (một kiểm `Cell<bool>`), chỉ cấp `String`
/// và chạm `BTreeMap` khi đang thu thập.
#[inline]
pub fn ghi_nhan_goi(ten: &str) {
    if !dang_thu_goi() {
        return;
    }
    let ten = chuan_hoa_ten_goi(ten);
    BAN_GHI.with(|m| {
        *m.borrow_mut().entry(ten.to_string()).or_insert(0) += 1;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tat_mac_dinh_khong_dem_va_bat_sap_theo_byte() {
        assert!(!dang_thu_goi());
        ghi_nhan_goi("bo_qua");
        assert_eq!(ket_thuc_thu_goi(), Vec::<(String, u64)>::new());
        bat_dau_thu_goi();
        assert!(dang_thu_goi());
        ghi_nhan_goi("beta");
        ghi_nhan_goi("alpha");
        ghi_nhan_goi("beta");
        ghi_nhan_goi("Kieu::phuong_thuc$async");
        ghi_nhan_goi("");
        let ds = ket_thuc_thu_goi();
        assert!(!dang_thu_goi());
        assert_eq!(
            ds,
            vec![
                ("<lambda>".to_string(), 1),
                ("alpha".to_string(), 1),
                ("beta".to_string(), 2),
                ("phuong_thuc".to_string(), 1),
            ]
        );
        // Tắt lại ⇒ lời gọi tiếp theo không được ghi.
        ghi_nhan_goi("khac");
        assert_eq!(ket_thuc_thu_goi(), Vec::<(String, u64)>::new());
    }
}
