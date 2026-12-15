// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.4)** — nguồn `url` `.tar.gz` / `github:owner/repo@tag`.
//! Lát ST-880 chỉ dựng khung gọi; triển khai đầy đủ ở ST-880b.

use super::nguon::Catalog;
use super::resolver::{BanMeta, NguonChiDinh};
use super::store::GoiNoiDung;

pub(super) fn liet_ke_url(
    _cat: &Catalog<'_>,
    _ten: &str,
    _url: &str,
    _nguon: &NguonChiDinh,
) -> Result<Vec<BanMeta>, String> {
    Err("nguồn `url` `.tar.gz` chưa được bật trong lát này (ST-880b)".to_string())
}

pub(super) fn tai_noi_dung_url(
    _cat: &mut Catalog<'_>,
    _m: &BanMeta,
    _url: &str,
) -> Result<GoiNoiDung, String> {
    Err("tải nguồn `url` `.tar.gz` chưa được bật trong lát này (ST-880b)".to_string())
}
