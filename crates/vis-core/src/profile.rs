// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1390 (0.13-6d, ADR-040)** — bộ đếm lời gọi hàm tối thiểu cho `vis run --profile`.
//!
//! Bật **tắt mặc định** (toàn cục từ `ST-1398` để worker/async ghi chung): engine chỉ gọi
//! [`ghi_nhan_goi`] khi cờ `profile_on` của nó bật (lấy từ [`dang_thu_goi`] lúc dựng VM/Interp).
//! Khi không bật, đường chạy không chạm tới bộ đếm này. Không đổi `Value`, VBC1, cache key hay
//! ngữ nghĩa chương trình.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static DANG_THU: AtomicBool = AtomicBool::new(false);
static BAN_GHI: Mutex<BTreeMap<String, u64>> = Mutex::new(BTreeMap::new());

fn khoa_ban_ghi() -> std::sync::MutexGuard<'static, BTreeMap<String, u64>> {
    BAN_GHI.lock().unwrap_or_else(|e| e.into_inner())
}

/// Có đang thu thập lời gọi không (toàn cục, dùng để chốt `profile_on` lúc dựng
/// VM/Interp kể cả worker thread — không gọi trong đường nóng).
#[inline]
pub fn dang_thu_goi() -> bool {
    DANG_THU.load(Ordering::Acquire)
}

/// Bắt đầu một lượt thu thập (xoá bộ đếm cũ). Bộ đếm toàn cục để worker thread/spawn ghi
/// chung thay vì mất theo thread-local; khi tắt, đường chạy chỉ kiểm cờ `profile_on` của
/// engine như trước.
pub fn bat_dau_thu_goi() {
    khoa_ban_ghi().clear();
    DANG_THU.store(true, Ordering::Release);
}

/// Kết thúc lượt thu thập và trả danh sách `(tên, số lần gọi)` đã sắp theo byte của tên.
pub fn ket_thuc_thu_goi() -> Vec<(String, u64)> {
    DANG_THU.store(false, Ordering::Release);
    std::mem::take(&mut *khoa_ban_ghi()).into_iter().collect()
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

/// Ghi nhận một lời gọi hàm người dùng. Rẻ khi tắt (một kiểm `AtomicBool`), chỉ cấp `String`
/// và chạm `BTreeMap` khi đang thu thập.
#[inline]
pub fn ghi_nhan_goi(ten: &str) {
    if !dang_thu_goi() {
        return;
    }
    let ten = chuan_hoa_ten_goi(ten);
    *khoa_ban_ghi().entry(ten.to_string()).or_insert(0) += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bộ đếm toàn cục ⇒ hai test phải tuần tự để không đè trạng thái `DANG_THU` của nhau
    /// (gate chạy test song song; lỗi này lộ ở lần gate đầu sau ST-1398).
    static KHO_TEST: Mutex<()> = Mutex::new(());

    fn khoa() -> std::sync::MutexGuard<'static, ()> {
        KHO_TEST.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn tat_mac_dinh_khong_dem_va_bat_sap_theo_byte() {
        let _g = khoa();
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

    #[test]
    fn dem_duoc_loi_goi_tu_thread_khac() {
        let _g = khoa();
        bat_dau_thu_goi();
        std::thread::spawn(|| {
            assert!(dang_thu_goi());
            ghi_nhan_goi("worker_fn");
        })
        .join()
        .expect("join");
        let ds = ket_thuc_thu_goi();
        assert_eq!(ds, vec![("worker_fn".to_string(), 1)]);
    }
}
