// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.4)** — Sparse Index `vispkg-sparse2` + `.tar.gz` (HTTPS/cục bộ).
//! Lát ST-880 chỉ dựng khung gọi; triển khai đầy đủ ở ST-880b.

use super::nguon::Catalog;
use super::resolver::BanMeta;
use super::store::GoiNoiDung;

pub(super) fn liet_ke_https(
    _cat: &Catalog<'_>,
    _ten: &str,
    _base: &str,
) -> Result<Vec<BanMeta>, String> {
    Err("registry Sparse Index HTTPS chưa được bật trong lát này (ST-880b)".to_string())
}

pub(super) fn liet_ke_cuc_bo(
    _cat: &Catalog<'_>,
    _ten: &str,
    _base: &str,
) -> Result<Vec<BanMeta>, String> {
    Err("Sparse Index cục bộ chưa được bật trong lát này (ST-880b)".to_string())
}

pub(super) fn tai_noi_dung(
    _cat: &mut Catalog<'_>,
    _m: &BanMeta,
    _base: &str,
) -> Result<GoiNoiDung, String> {
    Err("tải archive Sparse Index chưa được bật trong lát này (ST-880b)".to_string())
}
