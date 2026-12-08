// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-412a (ADR-013 Pha 3, #118)** — giao thức Checksum DB tối giản (0 dep mới, 0 unsafe).
//!
//! Cấu hình:
//! - `VIS_SUMDB_URL`: URL gốc của SumDB (vd `https://sumdb.example.invalid`).
//! - `VIS_SUMDB=off|offline` hoặc cờ `--offline`: bỏ qua SumDB, ghi `checksum_db="offline"`.
//! - `VIS_SUMDB_KEY`: khoá Ed25519 (64 hex) để kiểm chữ ký SumDB (tuỳ chọn).
//!
//! Phản hồi kỳ vọng: `{"name":"...","version":"...","tarball_sha256":"<64 hex>","sig":"<128 hex>"}`.

use vis_core::host::NetHost;
use vis_core::json::decode;
use vis_core::value::Value;

use super::{la_hex64, lay, lay_chuoi};

const TIMEOUT_MS: u64 = 30_000;

/// Kết quả kiểm SumDB cho một gói.
pub(crate) struct SumDbOk {
    /// Giá trị ghi vào `vis.lock.checksum_db` (`url` hoặc `"offline"`).
    pub checksum_db: String,
    /// Chữ ký gói từ nguồn registry/index (nếu có) — được truyền qua để ghi lock.
    pub sig_goi: Option<String>,
}

fn ma() -> String {
    vis_diag::code(708).to_string()
}

/// Kiểm checksum DB cho một gói đã chọn. Trả `VS0708` nếu lệch/lỗi.
pub(crate) fn kiem_sumdb(
    net: &mut dyn NetHost,
    name: &str,
    version: &str,
    tar_sha: &str,
    sig_goi: Option<String>,
    offline: bool,
) -> Result<SumDbOk, String> {
    let url_goc = std::env::var("VIS_SUMDB_URL").unwrap_or_default();
    let url_goc = url_goc.trim().to_string();
    let env_off = std::env::var("VIS_SUMDB")
        .map(|v| {
            let v = v.trim().to_ascii_lowercase();
            v == "off" || v == "offline"
        })
        .unwrap_or(false);
    if offline || env_off || url_goc.is_empty() || url_goc == "off" || url_goc == "offline" {
        return Ok(SumDbOk {
            checksum_db: "offline".to_string(),
            sig_goi,
        });
    }
    let base = url_goc.trim_end_matches('/');
    let url = format!("{base}/lookup/{name}/{version}");
    let body = vis_http::http_get(net, &url, TIMEOUT_MS).map_err(|e| {
        format!(
            "{}: không tra được Checksum DB `{url}` cho `{name}@{version}`: {e}",
            ma()
        )
    })?;
    let v = decode(&body).map_err(|e| format!("{}: Checksum DB phản hồi JSON hỏng: {e}", ma()))?;
    let Value::Map(kv) = &v else {
        return Err(format!(
            "{}: Checksum DB phản hồi phải là object JSON",
            ma()
        ));
    };
    let n = lay_chuoi(kv.as_slice(), "name").unwrap_or_default();
    let ver = lay_chuoi(kv.as_slice(), "version").unwrap_or_default();
    if n != name || ver != version {
        return Err(format!(
            "{}: Checksum DB trả mục lệch (`{n}@{ver}`), cần `{name}@{version}`",
            ma()
        ));
    }
    let db_sha = lay_chuoi(kv.as_slice(), "tarball_sha256").ok_or_else(|| {
        format!(
            "{}: Checksum DB thiếu `tarball_sha256` cho `{name}@{version}`",
            ma()
        )
    })?;
    if !la_hex64(&db_sha) {
        return Err(format!(
            "{}: Checksum DB `tarball_sha256` không phải 64 hex cho `{name}@{version}`",
            ma()
        ));
    }
    let db_sha = db_sha.to_ascii_lowercase();
    if db_sha != tar_sha.to_ascii_lowercase() {
        return Err(format!(
            "{}: Checksum DB lệch băm cho `{name}@{version}` — db `{db_sha}`, gói `{tar_sha}`",
            ma()
        ));
    }
    // Xác minh chữ ký SumDB nếu cấu hình khoá.
    if let Ok(k) = std::env::var("VIS_SUMDB_KEY") {
        let k = k.trim().to_string();
        if !k.is_empty() {
            let Some(sig) = lay_chuoi(kv.as_slice(), "sig") else {
                return Err(format!(
                    "{}: Checksum DB thiếu `sig` nhưng đã cấu hình `VIS_SUMDB_KEY` cho `{name}@{version}`",
                    ma()
                ));
            };
            let key_b = crate::pkg_sig::hex_giai(&k, 32)
                .map_err(|e| format!("{}: `VIS_SUMDB_KEY` không hợp lệ: {e}", ma()))?;
            let mut key = [0u8; 32];
            key.copy_from_slice(&key_b);
            let sig_b = crate::pkg_sig::hex_giai(&sig, 64)
                .map_err(|e| format!("{}: chữ ký SumDB không hợp lệ: {e}", ma()))?;
            let msg = format!("vispkg-sumdb1:{name}@{version}:{db_sha}");
            crate::pkg_sig::xac_minh_nhieu(&[key], msg.as_bytes(), &sig_b).map_err(|e| {
                format!(
                    "{}: chữ ký SumDB không hợp lệ cho `{name}@{version}`: {e}",
                    ma()
                )
            })?;
        }
    }
    let _ = lay(kv.as_slice(), "unused"); // giữ import lay sống khi không dùng field khác
    Ok(SumDbOk {
        checksum_db: url_goc,
        sig_goi,
    })
}
