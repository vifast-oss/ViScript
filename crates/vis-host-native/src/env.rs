// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 118 (VD-515)** — `EnvHost` native cho CLI/desktop. Không `unsafe`, không dep.

use vis_core::host::EnvHost;

/// Host môi trường thật của tiến trình native.
#[derive(Debug, Default, Clone, Copy)]
pub struct EnvHostNative;

impl EnvHost for EnvHostNative {
    fn get(&mut self, name: &str) -> Option<String> {
        // `var_os` không panic khi giá trị không phải UTF-8; `None` giữ đúng hợp đồng.
        std::env::var_os(name).and_then(|v| v.to_str().map(str::to_owned))
    }

    fn has(&mut self, name: &str) -> bool {
        std::env::var_os(name).is_some()
    }

    fn vars(&mut self) -> Vec<(String, String)> {
        // `std::env::vars()` panic nếu có biến non-UTF-8; lọc bỏ thay vì panic.
        std::env::vars_os()
            .filter_map(|(k, v)| Some((k.to_str()?.to_owned(), v.to_str()?.to_owned())))
            .collect()
    }

    fn os(&mut self) -> String {
        std::env::consts::OS.to_string()
    }

    fn arch(&mut self) -> String {
        std::env::consts::ARCH.to_string()
    }

    fn home_dir(&mut self) -> Option<String> {
        self.get("HOME").or_else(|| self.get("USERPROFILE"))
    }

    fn temp_dir(&mut self) -> Result<String, String> {
        std::env::temp_dir()
            .to_str()
            .map(str::to_owned)
            .ok_or_else(|| "thư mục tạm không phải UTF-8".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_has_vars_nhat_quan() {
        let mut h = EnvHostNative;
        let ten = "VIS_TEST_ENV_118";
        // Không đụng biến của tiến trình test chạy song song: chỉ kiểm cặp có/không.
        let co = h.has(ten);
        assert_eq!(co, h.get(ten).is_some());
        if co {
            assert!(h.vars().iter().any(|(k, _)| k == ten));
        }
        assert!(!h.has("VIS_TEST_ENV_118_KHONG_CO_XYZ"));
        assert!(h.get("VIS_TEST_ENV_118_KHONG_CO_XYZ").is_none());
    }

    #[test]
    fn os_arch_temp_dir_khong_rong() {
        let mut h = EnvHostNative;
        assert!(!h.os().is_empty());
        assert!(!h.arch().is_empty());
        assert!(h.temp_dir().is_ok());
    }
}
