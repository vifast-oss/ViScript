// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404b (ADR-011 Pha 2)** — xác thực chữ ký Ed25519 (`visup-sig1`).
//!
//! Có khoá => phải xác minh thành công; tắt `net-sig` mà yêu cầu xác minh => fail-closed.

/// Lỗi xác thực chữ ký.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoiChuKy(pub String);

impl std::fmt::Display for LoiChuKy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Parse khoá công khai Ed25519 hex (64 hex = 32 byte).
pub fn parse_pubkey_hex(hex: &str) -> Result<[u8; 32], LoiChuKy> {
    let s = hex.trim();
    if s.len() != 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(LoiChuKy(
            "visup: khoá Ed25519 phải là 64 ký tự hex".to_string(),
        ));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        let b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16)
            .map_err(|_| LoiChuKy("visup: khoá Ed25519 hex không hợp lệ".to_string()))?;
        out[i] = b;
    }
    Ok(out)
}

/// Parse chữ ký Ed25519 từ nội dung `visup-sig1`.
///
/// Chấp nhận: dòng `visup-sig1`, rồi dòng chữ ký hex 128 ký tự (64 byte).
pub fn parse_sig_visup_sig1(content: &str) -> Result<[u8; 64], LoiChuKy> {
    let mut saw_header = false;
    let mut sig_hex: Option<String> = None;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "visup-sig1" {
            saw_header = true;
            continue;
        }
        if sig_hex.is_none() {
            sig_hex = Some(line.to_string());
        }
    }
    if !saw_header {
        return Err(LoiChuKy(
            "visup: chữ ký thiếu header visup-sig1".to_string(),
        ));
    }
    let Some(hex) = sig_hex else {
        return Err(LoiChuKy(
            "visup: chữ ký visup-sig1 thiếu giá trị".to_string(),
        ));
    };
    let hex = hex.trim();
    if hex.len() != 128 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(LoiChuKy(
            "visup: chữ ký Ed25519 phải là 128 ký tự hex".to_string(),
        ));
    }
    let mut out = [0u8; 64];
    for i in 0..64 {
        let b = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
            .map_err(|_| LoiChuKy("visup: chữ ký hex không hợp lệ".to_string()))?;
        out[i] = b;
    }
    Ok(out)
}

/// Xác minh chữ ký Ed25519 với đa khoá xoay vòng.
///
/// - `pubkeys_hex`: danh sách khoá công khai hex 64 ký tự.
/// - `sig_content`: nội dung tệp chữ ký `visup-sig1`.
/// - `message`: dữ liệu đã ký (thường là bytes của channel json hoặc archive).
///
/// Trả về Ok(()) nếu bất kỳ khoá nào xác minh thành công.
pub fn xac_minh_ed25519(
    pubkeys_hex: &[String],
    sig_content: &str,
    message: &[u8],
) -> Result<(), LoiChuKy> {
    if pubkeys_hex.is_empty() {
        return Err(LoiChuKy(
            "visup: cần ít nhất 1 khoá Ed25519 (--key hoặc VISUP_DIST_KEY)".to_string(),
        ));
    }
    #[cfg(not(feature = "net-sig"))]
    {
        let _ = (sig_content, message);
        Err(LoiChuKy(
            "visup: xác minh Ed25519 yêu cầu build với feature `net-sig` (fail-closed)".to_string(),
        ))
    }
    #[cfg(feature = "net-sig")]
    {
        let sig = parse_sig_visup_sig1(sig_content)?;
        let mut last_err: Option<LoiChuKy> = None;
        for k in pubkeys_hex {
            let pk = parse_pubkey_hex(k)?;
            let peer = ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, pk);
            match peer.verify(message, &sig) {
                Ok(()) => return Ok(()),
                Err(_) => {
                    last_err = Some(LoiChuKy(
                        "visup: chữ ký Ed25519 không khớp khoá tin cậy".to_string(),
                    ));
                }
            }
        }
        Err(last_err.unwrap_or_else(|| LoiChuKy("visup: không có khoá Ed25519 hợp lệ".to_string())))
    }
}

/// Thu thập khoá từ `--key` lặp lại và `VISUP_DIST_KEY` (phân tách dấu phẩy/space/newline).
pub fn thu_thap_khoa(cli_keys: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in cli_keys {
        let t = k.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
    }
    if let Ok(env) = std::env::var("VISUP_DIST_KEY") {
        for part in env.split(|c: char| c == ',' || c.is_whitespace()) {
            let t = part.trim();
            if !t.is_empty() {
                out.push(t.to_string());
            }
        }
    }
    out
}
