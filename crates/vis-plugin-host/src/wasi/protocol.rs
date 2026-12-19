// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-307/ST-310c (VD-285), ST-1384 (ADR-040)** — giao thức plugin WASI: kiểm ABI trên byte
//! wasm (v1/v2/v3), handshake/thương lượng phiên bản, manifest (xem `manifest.rs`), codec văn
//! bản `PluginValue` và phản hồi `ok`/`err`.
//!
//! Tách nguyên hành vi từ `wasi.rs` cũ; **không** đụng syscall/quyền (phần đó ở `sandbox.rs`
//! và `runner.rs`). Mọi lỗi dữ liệu người dùng là `VS0501`, không panic.

use vis_plugin_abi::{abi_duoc_ho_tro, Error, PluginValue, Result, VIS_PLUGIN_ABI_V3};

pub(crate) use super::manifest::doc_manifest;
pub use super::manifest::{HamPlugin, Manifest};
pub use super::wasm::ABI_EXPORT_PREFIX;

/// Dòng handshake mà plugin phải in ở chế độ `abi`.
pub const ABI_HANDSHAKE: &str = "VIS_PLUGIN_ABI_V1=";
/// **ST-412b**: handshake ABI v2.
pub const ABI_HANDSHAKE_V2: &str = "VIS_PLUGIN_ABI_V2=";
/// **ST-1384**: handshake ABI v3 (`VIS_PLUGIN_ABI_V3=3`).
pub const ABI_HANDSHAKE_V3: &str = "VIS_PLUGIN_ABI_V3=";

/// Trần kích thước tệp wasm (64 MiB) — chặn tệp lạ nuốt bộ nhớ.
pub const MAX_WASM_BYTES: usize = 64 * 1024 * 1024;

/// Phân tích stdout chế độ `abi`: đúng một dòng `VIS_PLUGIN_ABI_V{1,2,3}=<n>` với marker và
/// giá trị khớp nhau, `n` được hỗ trợ. Nhiều dòng handshake/lệch/không hỗ trợ ⇒ `VS0501`.
pub(crate) fn doc_handshake(ra: &str) -> Result<u32> {
    let mut found: Option<u32> = None;
    let mut dong_dau = true;
    for dong in ra.lines().map(str::trim) {
        if dong.is_empty() {
            continue;
        }
        if dong.starts_with("VIS_PLUGIN_ABI_V") {
            let (marker_ver, val_s) = if let Some(v) = dong.strip_prefix(ABI_HANDSHAKE) {
                (1u32, v)
            } else if let Some(v) = dong.strip_prefix(ABI_HANDSHAKE_V2) {
                (2u32, v)
            } else if let Some(v) = dong.strip_prefix(ABI_HANDSHAKE_V3) {
                (3u32, v)
            } else {
                let marker = dong.split_once('=').map(|(k, _)| k).unwrap_or(dong);
                return Err(Error::new(
                    "VS0501",
                    format!(
                        "handshake plugin: marker `{marker}` không hỗ trợ (hỗ trợ `VIS_PLUGIN_ABI_V1`, `V2`, `V3`; mới nhất `VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3}`)"
                    ),
                ));
            };
            let val: u32 = val_s.trim().parse().map_err(|_| {
                Error::new(
                    "VS0501",
                    format!("handshake plugin sai: `{dong}` không có số ABI hợp lệ"),
                )
            })?;
            if found.is_some() {
                return Err(Error::new(
                    "VS0501",
                    "handshake plugin có nhiều dòng ABI — không rõ phiên bản",
                ));
            }
            if val != marker_ver {
                return Err(Error::new(
                    "VS0501",
                    format!(
                        "handshake plugin không nhất quán: marker v{marker_ver} nhưng giá trị v{val}"
                    ),
                ));
            }
            if !abi_duoc_ho_tro(val) {
                return Err(Error::new(
                    "VS0501",
                    format!(
                        "ABI plugin từ handshake v{val} không hỗ trợ (hỗ trợ VIS_PLUGIN_ABI_V1/V2/V3, mới nhất VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3})"
                    ),
                ));
            }
            found = Some(val);
            dong_dau = false;
        } else if dong_dau {
            return Err(Error::new(
                "VS0501",
                format!(
                    "handshake plugin sai: cần `VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3}` (hoặc v1/v2 tương thích), nhận `{dong}`"
                ),
            ));
        }
    }
    found.ok_or_else(|| {
        Error::new(
            "VS0501",
            format!(
                "handshake plugin thiếu dòng `VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3}` (hoặc v1/v2 tương thích)"
            ),
        )
    })
}

/// Kiểm một cặp khai báo ABI (ví dụ export ↔ handshake) đều được hỗ trợ và bằng nhau.
pub(crate) fn kiem_abi_khop(ten_a: &str, a: u32, ten_b: &str, b: u32) -> Result<()> {
    for (ten, v) in [(ten_a, a), (ten_b, b)] {
        if !abi_duoc_ho_tro(v) {
            return Err(Error::new(
                "VS0501",
                format!(
                    "ABI plugin v{v} ở {ten} không hỗ trợ (hỗ trợ VIS_PLUGIN_ABI_V1/V2/V3, mới nhất VIS_PLUGIN_ABI_V3={VIS_PLUGIN_ABI_V3})"
                ),
            ));
        }
    }
    if a != b {
        return Err(Error::new(
            "VS0501",
            format!("ABI plugin không nhất quán: {ten_a} v{a} ≠ {ten_b} v{b}"),
        ));
    }
    Ok(())
}

/// Thương lượng ABI cuối cùng từ ba lớp `export`/`handshake`/`manifest`: host chấp nhận đúng
/// phiên bản plugin khai báo khi được hỗ trợ (v1/v2/v3) và cả ba lớp phải khớp nhau.
pub(crate) fn chon_abi(export: u32, handshake: u32, manifest: u32) -> Result<u32> {
    kiem_abi_khop("export", export, "handshake", handshake)?;
    kiem_abi_khop("export", export, "manifest", manifest)?;
    Ok(export)
}

/// Phân tích phản hồi `ok\n<giá trị>` hoặc `err\n<VSxxxx>\n<hex>`.
pub(crate) fn doc_ket_qua(ra: &str) -> Result<PluginValue> {
    let mut dong = ra.lines();
    match dong.next().map(str::trim) {
        Some("ok") => {
            let gia = dong
                .next()
                .ok_or_else(|| Error::new("VS0501", "plugin trả `ok` thiếu giá trị"))?;
            giai_ma(gia.trim())
        }
        Some("err") => {
            let code = dong.next().unwrap_or("VS0501").trim();
            let ma = match code {
                "VS0604" => "VS0604",
                _ => "VS0501",
            };
            let hex_msg = dong.next().unwrap_or("").trim();
            let msg = giai_hex(hex_msg)
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_else(|| "plugin báo lỗi không rõ".to_string());
            Err(Error::new(ma, msg))
        }
        Some(khac) => Err(Error::new(
            "VS0501",
            format!("phản hồi plugin sai: `{khac}` (cần `ok`/`err`)"),
        )),
        None => Err(Error::new("VS0501", "plugin không trả gì")),
    }
}

/// Mã hoá một [`PluginValue`] sang codec văn bản của giao thức.
pub fn ma_hoa(v: &PluginValue) -> String {
    let mut s = String::new();
    ma_hoa_vao(v, &mut s);
    s
}

fn ma_hoa_vao(v: &PluginValue, s: &mut String) {
    match v {
        PluginValue::Unit => s.push_str("u:"),
        PluginValue::Bool(b) => s.push_str(if *b { "b:1:" } else { "b:0:" }),
        PluginValue::Int(i) => {
            s.push_str("i:");
            s.push_str(&i.to_string());
            s.push(':');
        }
        PluginValue::Float(f) => {
            s.push_str("f:");
            s.push_str(&f.to_string());
            s.push(':');
        }
        PluginValue::Str(x) => {
            s.push_str("s:");
            s.push_str(&x.len().to_string());
            s.push(':');
            s.push_str(&ma_hex(x.as_bytes()));
        }
        PluginValue::Bytes(x) => {
            s.push_str("y:");
            s.push_str(&x.len().to_string());
            s.push(':');
            s.push_str(&ma_hex(x));
        }
        PluginValue::List(xs) => {
            s.push_str("l:");
            s.push_str(&xs.len().to_string());
            s.push(':');
            for x in xs {
                ma_hoa_vao(x, s);
            }
        }
        PluginValue::Set(xs) => {
            s.push_str("t:");
            s.push_str(&xs.len().to_string());
            s.push(':');
            for x in xs {
                ma_hoa_vao(x, s);
            }
        }
        PluginValue::Map(kv) => {
            s.push_str("m:");
            s.push_str(&kv.len().to_string());
            s.push(':');
            for (k, v) in kv {
                ma_hoa_vao(k, s);
                ma_hoa_vao(v, s);
            }
        }
        PluginValue::Option(None) => s.push_str("o:0:"),
        PluginValue::Option(Some(x)) => {
            s.push_str("o:1:");
            ma_hoa_vao(x, s);
        }
        PluginValue::Result(Ok(x)) => {
            s.push_str("r:1:");
            ma_hoa_vao(x, s);
        }
        PluginValue::Result(Err(e)) => {
            if let Some(sp) = &e.span {
                s.push_str("r:2:");
                s.push_str(&e.message.len().to_string());
                s.push(':');
                s.push_str(&ma_hex(e.message.as_bytes()));
                s.push(':');
                s.push_str(&sp.file.len().to_string());
                s.push(':');
                s.push_str(&ma_hex(sp.file.as_bytes()));
                s.push(':');
                s.push_str(&sp.line.to_string());
                s.push(':');
                s.push_str(&sp.col.to_string());
                s.push(':');
                s.push_str(&sp.end_line.to_string());
                s.push(':');
                s.push_str(&sp.end_col.to_string());
                s.push(':');
            } else {
                s.push_str("r:0:");
                s.push_str(&e.message.len().to_string());
                s.push(':');
                s.push_str(&ma_hex(e.message.as_bytes()));
            }
        }
        PluginValue::Cap { kind, root, write } => {
            s.push_str("c:");
            s.push_str(&kind.len().to_string());
            s.push(':');
            s.push_str(&ma_hex(kind.as_bytes()));
            s.push_str(&root.len().to_string());
            s.push(':');
            s.push_str(&ma_hex(root.as_bytes()));
            s.push(if *write { '1' } else { '0' });
            s.push(':');
        }
    }
}

/// Giải mã codec văn bản; lỗi ⇒ `VS0501`, không panic.
pub fn giai_ma(s: &str) -> Result<PluginValue> {
    let mut d = Doc {
        b: s.as_bytes(),
        i: 0,
        sau: 0,
    };
    let v = d.gia_tri()?;
    if d.i != d.b.len() {
        return Err(Error::new(
            "VS0501",
            format!("giá trị plugin còn thừa `{}`", &s[d.i..]),
        ));
    }
    Ok(v)
}

/// **ST-314a (W3 M1)**: trần độ sâu giá trị plugin — input `875 byte` lồng 200.000 cấp từng làm
/// host **stack overflow/SIGABRT**; vượt trần ⇒ `VS0501` có kiểm soát.
const MAX_SAU: usize = 64;

struct Doc<'a> {
    b: &'a [u8],
    i: usize,
    sau: usize,
}

impl Doc<'_> {
    fn ky_tu(&mut self) -> Result<u8> {
        let x = *self
            .b
            .get(self.i)
            .ok_or_else(|| Error::new("VS0501", "giá trị plugin cụt"))?;
        self.i += 1;
        Ok(x)
    }

    fn cham(&mut self) -> Result<()> {
        if self.ky_tu()? != b':' {
            return Err(Error::new("VS0501", "giá trị plugin thiếu `:`"));
        }
        Ok(())
    }

    fn so_den_cham(&mut self) -> Result<usize> {
        let bat_dau = self.i;
        while self.i < self.b.len() && self.b[self.i] != b':' {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.b[bat_dau..self.i])
            .map_err(|_| Error::new("VS0501", "giá trị plugin không UTF-8"))?;
        self.cham()?;
        s.parse::<usize>()
            .map_err(|_| Error::new("VS0501", format!("giá trị plugin: số `{s}` sai")))
    }

    fn hex_n(&mut self, n: usize) -> Result<Vec<u8>> {
        let can = n
            .checked_mul(2)
            .ok_or_else(|| Error::new("VS0501", "giá trị plugin: độ dài tràn"))?;
        let end = self
            .i
            .checked_add(can)
            .ok_or_else(|| Error::new("VS0501", "giá trị plugin: độ dài tràn"))?;
        if end > self.b.len() {
            return Err(Error::new("VS0501", "giá trị plugin: hex cụt"));
        }
        let s = std::str::from_utf8(&self.b[self.i..end])
            .map_err(|_| Error::new("VS0501", "giá trị plugin: hex không UTF-8"))?;
        let ra = giai_hex(s).ok_or_else(|| Error::new("VS0501", "giá trị plugin: hex sai"))?;
        self.i = end;
        Ok(ra)
    }

    fn chuoi(&mut self) -> Result<String> {
        let n = self.so_den_cham()?;
        let b = self.hex_n(n)?;
        String::from_utf8(b).map_err(|_| Error::new("VS0501", "giá trị plugin: chuỗi không UTF-8"))
    }

    fn gia_tri(&mut self) -> Result<PluginValue> {
        if self.sau >= MAX_SAU {
            return Err(Error::new(
                "VS0501",
                format!("giá trị plugin: lồng quá sâu (> {MAX_SAU} cấp)"),
            ));
        }
        self.sau += 1;
        let kq = self.gia_tri_sau();
        self.sau -= 1;
        kq
    }

    fn gia_tri_sau(&mut self) -> Result<PluginValue> {
        let tag = self.ky_tu()?;
        self.cham()?;
        match tag {
            b'u' => Ok(PluginValue::Unit),
            b'b' => {
                let x = self.ky_tu()?;
                self.cham()?;
                match x {
                    b'1' => Ok(PluginValue::Bool(true)),
                    b'0' => Ok(PluginValue::Bool(false)),
                    _ => Err(Error::new("VS0501", "giá trị plugin: bool sai")),
                }
            }
            b'i' => {
                let bat_dau = self.i;
                while self.i < self.b.len() && self.b[self.i] != b':' {
                    self.i += 1;
                }
                let s = std::str::from_utf8(&self.b[bat_dau..self.i])
                    .map_err(|_| Error::new("VS0501", "giá trị plugin: int không UTF-8"))?;
                self.cham()?;
                s.parse::<i64>()
                    .map(PluginValue::Int)
                    .map_err(|_| Error::new("VS0501", format!("giá trị plugin: int `{s}` sai")))
            }
            b'f' => {
                let bat_dau = self.i;
                while self.i < self.b.len() && self.b[self.i] != b':' {
                    self.i += 1;
                }
                let s = std::str::from_utf8(&self.b[bat_dau..self.i])
                    .map_err(|_| Error::new("VS0501", "giá trị plugin: float không UTF-8"))?;
                self.cham()?;
                s.parse::<f64>()
                    .map(PluginValue::Float)
                    .map_err(|_| Error::new("VS0501", format!("giá trị plugin: float `{s}` sai")))
            }
            b's' => self.chuoi().map(PluginValue::Str),
            b'y' => {
                let n = self.so_den_cham()?;
                self.hex_n(n).map(PluginValue::Bytes)
            }
            b'l' => {
                let n = self.so_den_cham()?;
                let mut xs = Vec::with_capacity(n.min(1024));
                for _ in 0..n {
                    xs.push(self.gia_tri()?);
                }
                Ok(PluginValue::List(xs))
            }
            b't' => {
                let n = self.so_den_cham()?;
                let mut xs = Vec::with_capacity(n.min(1024));
                for _ in 0..n {
                    xs.push(self.gia_tri()?);
                }
                Ok(PluginValue::Set(xs))
            }
            b'm' => {
                let n = self.so_den_cham()?;
                let mut kv = Vec::with_capacity(n.min(1024));
                for _ in 0..n {
                    let k = self.gia_tri()?;
                    let v = self.gia_tri()?;
                    kv.push((k, v));
                }
                Ok(PluginValue::Map(kv))
            }
            b'o' => {
                let x = self.ky_tu()?;
                self.cham()?;
                match x {
                    b'0' => Ok(PluginValue::Option(None)),
                    b'1' => Ok(PluginValue::Option(Some(Box::new(self.gia_tri()?)))),
                    _ => Err(Error::new("VS0501", "giá trị plugin: option sai")),
                }
            }
            b'r' => {
                let x = self.ky_tu()?;
                self.cham()?;
                match x {
                    b'1' => Ok(PluginValue::Result(Ok(Box::new(self.gia_tri()?)))),
                    b'0' => {
                        let n = self.so_den_cham()?;
                        let b = self.hex_n(n)?;
                        let msg = String::from_utf8(b)
                            .map_err(|_| Error::new("VS0501", "giá trị plugin: lỗi không UTF-8"))?;
                        Ok(PluginValue::Result(Err(Box::new(Error::io(msg)))))
                    }
                    b'2' => {
                        let n = self.so_den_cham()?;
                        let b = self.hex_n(n)?;
                        let msg = String::from_utf8(b)
                            .map_err(|_| Error::new("VS0501", "giá trị plugin: lỗi không UTF-8"))?;
                        self.cham()?; // ':' sau hex msg
                        let file = self.chuoi()?;
                        self.cham()?; // ':' sau file
                                      // đọc 4 số
                        let line = u32::try_from(self.so_den_cham()?)
                            .map_err(|_| Error::new("VS0501", "span plugin: line vượt u32"))?;
                        let col = u32::try_from(self.so_den_cham()?)
                            .map_err(|_| Error::new("VS0501", "span plugin: col vượt u32"))?;
                        let end_line = u32::try_from(self.so_den_cham()?)
                            .map_err(|_| Error::new("VS0501", "span plugin: end_line vượt u32"))?;
                        let end_col = u32::try_from(self.so_den_cham()?)
                            .map_err(|_| Error::new("VS0501", "span plugin: end_col vượt u32"))?;
                        let mut e = Error::io(msg);
                        e.span = Some(vis_plugin_abi::PluginSpan {
                            file,
                            line,
                            col,
                            end_line,
                            end_col,
                        });
                        Ok(PluginValue::Result(Err(Box::new(e))))
                    }
                    _ => Err(Error::new("VS0501", "giá trị plugin: result sai")),
                }
            }
            b'c' => {
                let kind = self.chuoi()?;
                let root = self.chuoi()?;
                let w = self.ky_tu()?;
                self.cham()?;
                let write = match w {
                    b'1' => true,
                    b'0' => false,
                    _ => return Err(Error::new("VS0501", "giá trị plugin: cap sai")),
                };
                Ok(PluginValue::Cap { kind, root, write })
            }
            _ => Err(Error::new(
                "VS0501",
                format!("giá trị plugin: tag lạ `{}`", tag as char),
            )),
        }
    }
}

fn ma_hex(b: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        s.push(HEX[(x >> 4) as usize] as char);
        s.push(HEX[(x & 0x0f) as usize] as char);
    }
    s
}

fn giai_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let b = s.as_bytes();
    let mut ra = Vec::with_capacity(b.len() / 2);
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char).to_digit(16)?;
        let lo = (b[i + 1] as char).to_digit(16)?;
        ra.push((hi * 16 + lo) as u8);
        i += 2;
    }
    Some(ra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codec_tron_vong_va_sai_thi_loi() {
        let ds = vec![
            PluginValue::Unit,
            PluginValue::Bool(true),
            PluginValue::Int(-7),
            PluginValue::Float(1.5),
            PluginValue::Str("xin chào\nwasi".into()),
            PluginValue::Bytes(vec![0, 255, 16]),
            PluginValue::List(vec![PluginValue::Int(1), PluginValue::Str("a".into())]),
            PluginValue::Map(vec![(PluginValue::Str("k".into()), PluginValue::Int(9))]),
            PluginValue::Option(Some(Box::new(PluginValue::Int(3)))),
            PluginValue::Option(None),
            PluginValue::Result(Ok(Box::new(PluginValue::Str("ok".into())))),
            PluginValue::Cap {
                kind: "Dir".into(),
                root: "/tmp/x".into(),
                write: true,
            },
        ];
        for v in ds {
            let s = ma_hoa(&v);
            assert_eq!(giai_ma(&s).expect("giải mã"), v, "codec: {s}");
        }
        for sai in ["", "x:", "i:abc:", "s:2:61", "l:2:i:1:", "c:1:44"] {
            assert!(giai_ma(sai).is_err(), "phải lỗi: `{sai}`");
        }
    }

    /// **ST-314a (W3 M1)**: input lồng sâu không được làm host stack overflow.
    #[test]
    fn giai_ma_tu_choi_long_qua_sau() {
        let mut s = String::new();
        for _ in 0..1000 {
            s.push_str("l:1:");
        }
        s.push_str("u:");
        let e = giai_ma(&s).expect_err("phải lỗi");
        assert!(format!("{e}").contains("lồng quá sâu"), "thông điệp: {e}");
    }

    #[test]
    fn abi_v2_hang_va_codec_set_span() {
        assert_eq!(vis_plugin_abi::VIS_PLUGIN_ABI_V2, 2);
        assert_eq!(vis_plugin_abi::VIS_PLUGIN_ABI_V3, 3);
        // round-trip Set
        let s = PluginValue::Set(vec![PluginValue::Int(1), PluginValue::Int(2)]);
        let ma = ma_hoa(&s);
        assert_eq!(giai_ma(&ma).unwrap(), s);
        // round-trip Error with span
        let e = vis_plugin_abi::Error::io("boom").with_span(vis_plugin_abi::PluginSpan {
            file: "a.vis".into(),
            line: 1,
            col: 2,
            end_line: 1,
            end_col: 5,
        });
        let v = PluginValue::Result(Err(Box::new(e.clone())));
        let ma2 = ma_hoa(&v);
        let v2 = giai_ma(&ma2).unwrap();
        match v2 {
            PluginValue::Result(Err(be)) => {
                assert_eq!(be.message, "boom");
                let sp = be.span.expect("span");
                assert_eq!(sp.file, "a.vis");
                assert_eq!(sp.line, 1);
            }
            _ => panic!("sai dạng"),
        }
    }

    #[test]
    fn handshake_v1_v2_v3_nhan_va_tu_choi_la_lech_da() {
        assert_eq!(doc_handshake("VIS_PLUGIN_ABI_V1=1\n").unwrap(), 1);
        assert_eq!(doc_handshake("VIS_PLUGIN_ABI_V2=2\n").unwrap(), 2);
        assert_eq!(doc_handshake("VIS_PLUGIN_ABI_V3=3\n").unwrap(), 3);
        assert_eq!(
            doc_handshake("VIS_PLUGIN_ABI_V3=3\nghi chú thêm\n").unwrap(),
            3
        );
        let xau = [
            "",
            "rác",
            "VIS_PLUGIN_ABI_V4=4\n",
            "VIS_PLUGIN_ABI_V3=2\n",
            "VIS_PLUGIN_ABI_V1=1\nVIS_PLUGIN_ABI_V2=2\n",
            "VIS_PLUGIN_ABI_V3=sai\n",
            "VIS_PLUGIN_ABI_V3=3\nVIS_PLUGIN_ABI_V3=3\n",
        ];
        for ra in xau {
            let e = doc_handshake(ra).expect_err(ra);
            assert_eq!(e.code, "VS0501", "{ra}: {e}");
        }
        let e = doc_handshake("VIS_PLUGIN_ABI_V4=4\n").unwrap_err();
        assert!(e.message.contains("VIS_PLUGIN_ABI_V3"), "{e}");
        let e = doc_handshake("rác\n").unwrap_err();
        assert!(e.message.contains("VIS_PLUGIN_ABI_V3"), "{e}");
    }

    #[test]
    fn chon_abi_ba_lop_hop_le_va_tu_choi_lech_la() {
        for v in 1..=3 {
            assert_eq!(chon_abi(v, v, v).expect("cùng phiên bản"), v);
        }
        let e = chon_abi(3, 2, 3).expect_err("export lệch handshake");
        assert_eq!(e.code, "VS0501", "{e}");
        assert!(e.message.contains("export v3"), "{e}");
        assert!(e.message.contains("handshake v2"), "{e}");
        let e = chon_abi(3, 3, 2).expect_err("manifest lệch export");
        assert!(e.message.contains("manifest v2"), "{e}");
        let e = chon_abi(4, 4, 4).expect_err("v4 không hỗ trợ");
        assert!(e.message.contains("VIS_PLUGIN_ABI_V3"), "{e}");
    }

    #[test]
    fn st1197_span_tran_u32() {
        // Span line = 2^32 phải Err thay vì cắt về 0.
        let s = "r:2:1:78:1:61:4294967296:2:1:2:";
        let e = giai_ma(s).expect_err("line vượt u32 phải lỗi");
        assert!(format!("{e}").contains("line"), "{e}");
    }
}
