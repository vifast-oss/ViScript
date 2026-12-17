// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-404b (ADR-011 Pha 2)** — xác thực chữ ký Ed25519 (`visup-sig1`).
//!
//! Có khoá => phải xác minh thành công; tắt `net-sig` mà yêu cầu xác minh => fail-closed.
//!
//! **ST-1213 (VD-927)**: parser chữ ký chặt (header trước, một dòng chữ ký duy nhất),
//! từ chối khoá toàn số 0, xoay khoá bỏ qua khoá sai định dạng thay vì abort cả vòng,
//! và cơ chế khoá nhúng lúc build `VISUP_EMBEDDED_PUBKEY` (để trống tới ceremony khoá).
//!
//! **ST-1221 (VD-927)**: manifest mặc định fail-closed — không khoá tin cậy thì chỉ qua khi
//! `allow_unsigned` tường minh (cờ `--allow-unsigned` cho lệnh gõ tay; env
//! `VISUP_ALLOW_UNSIGNED` chỉ proxy tự động đọc). Có khoá thì cờ vô hiệu, vẫn xác minh.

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
    if out.iter().all(|&b| b == 0) {
        return Err(LoiChuKy(
            "visup: khoá Ed25519 toàn số 0 không hợp lệ".to_string(),
        ));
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
            if saw_header {
                return Err(LoiChuKy("visup: chữ ký visup-sig1 lặp header".to_string()));
            }
            saw_header = true;
            continue;
        }
        if !saw_header {
            return Err(LoiChuKy(
                "visup: chữ ký visup-sig1 thiếu header trước dòng chữ ký".to_string(),
            ));
        }
        if sig_hex.is_some() {
            return Err(LoiChuKy(
                "visup: chữ ký visup-sig1 thừa dòng chữ ký".to_string(),
            ));
        }
        sig_hex = Some(line.to_string());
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
        let mut co_khoa_hop_le = false;
        for k in pubkeys_hex {
            let pk = match parse_pubkey_hex(k) {
                Ok(pk) => pk,
                Err(e) => {
                    last_err = Some(e);
                    continue;
                }
            };
            co_khoa_hop_le = true;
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
        if !co_khoa_hop_le {
            return Err(last_err
                .unwrap_or_else(|| LoiChuKy("visup: không có khoá Ed25519 hợp lệ".to_string())));
        }
        Err(last_err.unwrap_or_else(|| LoiChuKy("visup: không có khoá Ed25519 hợp lệ".to_string())))
    }
}

/// Khoá tường minh do người dùng truyền (`--key` lặp lại, `VISUP_DIST_KEY`).
pub fn khoa_tuong_minh(cli_keys: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut them = |t: &str| {
        let t = t.trim();
        if !t.is_empty() && !out.iter().any(|k| k == t) {
            out.push(t.to_string());
        }
    };
    for k in cli_keys {
        them(k);
    }
    if let Ok(env) = std::env::var("VISUP_DIST_KEY") {
        for part in env.split(|c: char| c == ',' || c.is_whitespace()) {
            them(part);
        }
    }
    out
}

/// Khoá nhúng hợp lệ lúc build (`VISUP_EMBEDDED_PUBKEY`).
pub fn khoa_nhung_hop_le() -> Vec<String> {
    option_env!("VISUP_EMBEDDED_PUBKEY")
        .map(khoa_nhung_tu)
        .unwrap_or_default()
}

/// Thu thập khoá từ `--key` lặp lại, `VISUP_DIST_KEY` và khoá nhúng lúc build
/// `VISUP_EMBEDDED_PUBKEY` (phân tách dấu phẩy/space/newline; dedup giữ thứ tự).
///
/// Khoá nhúng chỉ nhận phần parse được (mã build thiếu/placeholder không làm mở đường tắt:
/// mọi thao tác cần neo vẫn fail-closed nếu danh sách rỗng).
pub fn thu_thap_khoa(cli_keys: &[String]) -> Vec<String> {
    let mut out = khoa_tuong_minh(cli_keys);
    for t in khoa_nhung_hop_le() {
        let t = t.trim();
        if !t.is_empty() && !out.iter().any(|k| k == t) {
            out.push(t.to_string());
        }
    }
    out
}

/// **ST-1243** — khoá nhúng từ env lúc build: tách phẩy/khoảng trắng, chỉ giữ phần parse
/// được (placeholder hỏng bị bỏ qua, không mở đường tắt vì caller vẫn fail-closed khi rỗng).
pub fn khoa_nhung_tu(v: &str) -> Vec<String> {
    v.split(|c: char| c == ',' || c.is_whitespace())
        .map(str::trim)
        .filter(|t| !t.is_empty() && parse_pubkey_hex(t).is_ok())
        .map(ToString::to_string)
        .collect()
}

/// **ST-1264** — marker cố định chỉ được nhúng khi build có `VISUP_EMBEDDED_PUBKEY`, để công
/// cụ phát hành kiểm binary thật không phải chỉ grep chuỗi format `(+embedded-key`.
const DAU_NHUNG: &str = match option_env!("VISUP_EMBEDDED_PUBKEY") {
    Some(_) => "VISUP_EMBEDDED_KEY_PRESENT_V1",
    None => "",
};

/// Có khoá nhúng lúc build không (dùng marker nhị phân cho release-assets).
#[inline(never)]
pub fn co_khoa_nhung() -> bool {
    !std::hint::black_box(DAU_NHUNG).is_empty()
}

/// **ST-1256** — dấu vân tay khoá nhúng để quan sát được ở `--version` (8 hex đầu của khoá
/// nhúng hợp lệ đầu tiên); `None` khi build không nhúng. Chỉ để audit, không phải quyết định tin cậy.
pub fn khoa_nhung_dau() -> Option<String> {
    if !co_khoa_nhung() {
        return None;
    }
    let v = option_env!("VISUP_EMBEDDED_PUBKEY")?;
    khoa_nhung_tu(v).first().map(|k| k[..8].to_string())
}

/// **ST-1221** — giá trị env bật/thắt hạ cấp unsigned: `1|true|yes|on` (không hoa thường).
pub fn doc_allow_unsigned_gia_tri(v: &str) -> bool {
    matches!(
        v.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

/// **ST-1221** — proxy tự động có được tin manifest chưa ký không (`VISUP_ALLOW_UNSIGNED`).
/// Chỉ proxy đọc env này; lệnh gõ tay chỉ nhận cờ `--allow-unsigned` tường minh.
pub fn doc_allow_unsigned_env() -> bool {
    std::env::var("VISUP_ALLOW_UNSIGNED")
        .map(|v| doc_allow_unsigned_gia_tri(&v))
        .unwrap_or(false)
}

/// **ST-1221** — neo manifest (VD-927): có khoá (CLI/env/nhúng) ⇒ caller phải xác minh;
/// không khoá chỉ qua khi `allow_unsigned` tường minh. Gọi trước mọi truy cập mạng.
pub fn kiem_neo_manifest(keys: &[String], allow_unsigned: bool) -> Result<(), LoiChuKy> {
    if !keys.is_empty() || allow_unsigned {
        Ok(())
    } else {
        Err(LoiChuKy(
            "visup: manifest chưa xác minh Ed25519 — cần --key/VISUP_DIST_KEY hoặc --allow-unsigned tường minh (proxy tự động: VISUP_ALLOW_UNSIGNED=1) (fail-closed)"
                .to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn st1213_parse_khoa_va_chu_ky_chat() {
        // Khoá all-zero bị từ chối; hex hợp lệ thường vẫn parse (kể cả chữ hoa).
        let zero = "0".repeat(64);
        assert!(parse_pubkey_hex(&zero).is_err());
        let ok = "A".repeat(64);
        assert!(parse_pubkey_hex(&ok).is_ok());
        // Chữ ký: header trước + đúng một dòng hex; thừa/lặp/sai thứ tự bị từ chối.
        let h = "2".repeat(128);
        assert!(parse_sig_visup_sig1(&format!("visup-sig1\n{h}\n")).is_ok());
        assert!(parse_sig_visup_sig1(&format!("{h}\nvisup-sig1\n")).is_err());
        assert!(parse_sig_visup_sig1(&format!("visup-sig1\n{h}\n{h}\n")).is_err());
        assert!(parse_sig_visup_sig1(&format!("visup-sig1\nvisup-sig1\n{h}\n")).is_err());
        assert!(parse_sig_visup_sig1("visup-sig1\n").is_err());
    }

    #[test]
    fn st1221_allow_unsigned_doc_va_neo() {
        for v in ["1", "true", "TRUE", "Yes", " on "] {
            assert!(doc_allow_unsigned_gia_tri(v), "{v:?} phải bật hạ cấp");
        }
        for v in ["", "0", "false", "no", "off", "2"] {
            assert!(
                !doc_allow_unsigned_gia_tri(v),
                "{v:?} không được bật hạ cấp"
            );
        }
        assert!(kiem_neo_manifest(&[], false).is_err());
        assert!(kiem_neo_manifest(&[], true).is_ok());
        assert!(kiem_neo_manifest(&["1".repeat(64)], false).is_ok());
        assert!(kiem_neo_manifest(&["1".repeat(64)], true).is_ok());
    }

    #[test]
    fn st1243_khoa_nhung_tu_loc_phan_hong() {
        let ok = "1".repeat(64);
        let zero = "0".repeat(64);
        let got = khoa_nhung_tu(&format!("{ok}, {zero} khong-phai-hex {ok}"));
        assert_eq!(got, vec![ok.clone(), ok]);
        assert!(khoa_nhung_tu("").is_empty());
    }

    #[test]
    fn st1213_thu_thap_khoa_dedup_va_bo_khoa_rong() {
        let a = "1".repeat(64);
        let b = "2".repeat(64);
        let got = thu_thap_khoa(&[a.clone(), a.clone(), b.clone(), String::new()]);
        assert_eq!(got, vec![a, b]);
    }
    #[cfg(feature = "net-sig")]
    #[test]
    fn st1243_xoay_khoa_active_sang_next() {
        use ring::signature::{Ed25519KeyPair, KeyPair};
        let rng = ring::rand::SystemRandom::new();
        let mk = || {
            let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
            let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
            let hex: String = kp
                .public_key()
                .as_ref()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            (kp, hex)
        };
        let (active, active_hex) = mk();
        let (next, next_hex) = mk();
        let msg = b"visup-channel2\n{\"channel\":\"stable\",\"version\":\"1.0.0\"}";
        let sig_active = format!(
            "visup-sig1\n{}\n",
            active
                .sign(msg)
                .as_ref()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        let sig_next = format!(
            "visup-sig1\n{}\n",
            next.sign(msg)
                .as_ref()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        // Pha 1: tin cả active + next.
        assert!(xac_minh_ed25519(&[active_hex, next_hex.clone()], &sig_active, msg).is_ok());
        assert!(xac_minh_ed25519(&[next_hex.clone()], &sig_next, msg).is_ok());
        // Pha 2: thu hồi active, chỉ tin next.
        assert!(xac_minh_ed25519(&[next_hex.clone()], &sig_active, msg).is_err());
        assert!(xac_minh_ed25519(&[next_hex.clone()], &sig_next, msg).is_ok());
        // Khoá hỏng bị bỏ qua, khoá next vẫn xác minh được.
        assert!(xac_minh_ed25519(&["zz".into(), next_hex.clone()], &sig_next, msg).is_ok());
        // Thông điệp bị sửa ⇒ từ chối.
        assert!(xac_minh_ed25519(&[next_hex], &sig_next, b"tampered").is_err());
    }
}
