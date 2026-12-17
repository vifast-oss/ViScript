// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-880b (ADR-026 §2.4)** — đóng/gỡ `.tar.gz` chuẩn ustar (0 dep mới ngoài `flate2` đã có)
//! và đường dẫn Sparse Index `vispkg-sparse2`.

use std::collections::BTreeMap;
use std::io::{Read, Write};

use vis_loader::lock_meta::kiem_path;

pub(crate) const MAX_TAR: usize = 16 * 1024 * 1024;
const MAX_PAX: usize = 1024 * 1024;
pub(crate) const MAX_TEP: usize = 4_096;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let h = vis_bytecode::bytes_hash(bytes);
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// Đường dẫn tệp index Sparse Index cho tên gói theo `ADR-026 §2.4`.
pub fn duong_index(ten: &str) -> String {
    let c: Vec<char> = ten.chars().collect();
    match c.len() {
        0 | 1 => format!("index/1/{ten}.json"),
        2 => format!("index/2/{ten}.json"),
        3 => format!("index/3/{}/{ten}.json", c[0]),
        _ => format!("index/{}{}/{}{}/{ten}.json", c[0], c[1], c[2], c[3]),
    }
}

fn doc_octal(b: &[u8]) -> Result<u64, String> {
    let het = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    let s = std::str::from_utf8(&b[..het])
        .map_err(|e| format!("trường số tar không phải UTF-8: {e}"))?;
    let t = s.trim_matches(' ');
    if t.is_empty() {
        return Ok(0);
    }
    if !t.bytes().all(|c| (b'0'..=b'7').contains(&c)) {
        return Err(format!("trường số tar không phải octal: `{t}`"));
    }
    u64::from_str_radix(t, 8).map_err(|e| format!("trường số tar tràn: `{t}`: {e}"))
}

fn chuoi_c(b: &[u8]) -> &[u8] {
    let het = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    &b[..het]
}

fn doc_pax_path(data: &[u8]) -> Result<Option<String>, String> {
    let s = std::str::from_utf8(data).map_err(|e| format!("pax header không phải UTF-8: {e}"))?;
    let mut path = None;
    for line in s.split_terminator('\n') {
        let Some((len_s, rest)) = line.split_once(' ') else {
            return Err("pax header hỏng (thiếu độ dài)".to_string());
        };
        // **ST-1136**: độ dài PAX chỉ chữ số thập phân (chặn `+7` làm tròn độ dài).
        if len_s.is_empty() || !len_s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("pax header độ dài hỏng: `{len_s}`"));
        }
        let len: usize = len_s
            .parse()
            .map_err(|_| format!("pax header độ dài hỏng: `{len_s}`"))?;
        if len != line.len() + 1 || len < 4 {
            return Err("pax header độ dài không khớp".to_string());
        }
        if let Some((k, v)) = rest.split_once('=') {
            if k == "path" {
                path = Some(v.to_string());
            }
        }
    }
    Ok(path)
}

/// Giải tar ustar ⇒ `path → nội dung`; chỉ nhận tệp thường an toàn, bỏ qua thư mục/pax
/// (archive GitHub thật có thể có mục thư mục `'5'` và `pax_global_header` `'g'`), hỗ trợ
/// GNU longname `'L'`; từ chối symlink/hardlink/device/fifo.
pub fn tar_doc(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    if bytes.is_empty() {
        return Err("tarball rỗng".to_string());
    }
    if bytes.len() > MAX_TAR {
        return Err(format!("tarball vượt giới hạn {MAX_TAR} byte"));
    }
    let mut out: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut next_name: Option<String> = None;
    let mut off = 0usize;
    while off + 512 <= bytes.len() {
        let h = &bytes[off..off + 512];
        if h.iter().all(|&b| b == 0) {
            break;
        }
        let cks_ghi = doc_octal(&h[148..156])?;
        let mut tong: u32 = 0;
        for (i, &b) in h.iter().enumerate() {
            tong += if (148..156).contains(&i) {
                u32::from(b' ')
            } else {
                u32::from(b)
            };
        }
        if u64::from(tong) != cks_ghi {
            return Err(format!(
                "header tar hỏng: checksum ghi {cks_ghi}, thật {tong}"
            ));
        }
        let typeflag = h[156];
        let name = chuoi_c(&h[..100]);
        let prefix = chuoi_c(&h[345..500]);
        let raw_path = if prefix.is_empty() {
            name.to_vec()
        } else if name.is_empty() {
            prefix.to_vec()
        } else {
            let mut p = prefix.to_vec();
            p.push(b'/');
            p.extend_from_slice(name);
            p
        };
        let path_hdr = String::from_utf8(raw_path)
            .map_err(|e| format!("tên tệp trong tar không phải UTF-8: {e}"))?;
        let size = doc_octal(&h[124..136])?;
        let size = usize::try_from(size).map_err(|_| format!("tệp `{path_hdr}`: cỡ quá lớn"))?;
        if size > MAX_TAR {
            return Err(format!(
                "tệp `{path_hdr}`: cỡ {size} vượt giới hạn {MAX_TAR}"
            ));
        }
        let start = off + 512;
        let end = start
            .checked_add(size)
            .ok_or_else(|| format!("tệp `{path_hdr}`: cỡ tràn"))?;
        if end > bytes.len() {
            return Err(format!("tar bị cắt: thiếu dữ liệu của `{path_hdr}`"));
        }
        let data = &bytes[start..end];
        let pad = (512 - (size % 512)) % 512;
        let next_off = end
            .checked_add(pad)
            .ok_or_else(|| format!("tệp `{path_hdr}`: cỡ tràn khi padding"))?;
        // **ST-1013**: thiếu padding/dữ liệu sau header cũng là tar bị cắt.
        if next_off > bytes.len() {
            return Err(format!(
                "tar bị cắt: thiếu dữ liệu/padding của `{path_hdr}`"
            ));
        }
        match typeflag {
            b'L' => {
                let raw = chuoi_c(data);
                let name = std::str::from_utf8(raw)
                    .map_err(|e| format!("GNU longname không phải UTF-8: {e}"))?
                    .to_string();
                kiem_path(&name)?;
                next_name = Some(name);
                off = next_off;
                continue;
            }
            b'x' | b'g' => {
                if data.len() > MAX_PAX {
                    return Err(format!("pax header vượt giới hạn {MAX_PAX} byte"));
                }
                if typeflag == b'x' {
                    if let Some(p) = doc_pax_path(data)? {
                        kiem_path(&p)?;
                        next_name = Some(p);
                    }
                }
                off = next_off;
                continue;
            }
            b'5' => {
                let p = next_name.take().unwrap_or(path_hdr);
                if !p.ends_with('/') {
                    // thư mục thường có dấu `/` cuối; không bắt buộc với một số tar
                }
                kiem_path(p.trim_end_matches('/'))?;
                if size != 0 {
                    return Err(format!("thư mục tar `{p}` có dữ liệu"));
                }
                off = next_off;
                continue;
            }
            b'1' | b'2' | b'3' | b'4' | b'6' | b'K' => {
                return Err(format!(
                    "tar có mục không phải tệp thường (type `{}`) — không nhận",
                    char::from(typeflag)
                ));
            }
            b'0' | 0 => {}
            khac => {
                return Err(format!(
                    "tar có mục không phải tệp thường (type `{}`) — không nhận",
                    char::from(khac)
                ));
            }
        }
        let path = next_name.take().unwrap_or(path_hdr);
        kiem_path(&path)?;
        if path.ends_with('/') {
            return Err(format!("tar có thư mục `{path}` — chỉ nhận tệp"));
        }
        if out.insert(path.clone(), data.to_vec()).is_some() {
            return Err(format!("tar có tệp trùng `{path}`"));
        }
        if out.len() > MAX_TEP {
            return Err(format!("tar có quá {MAX_TEP} tệp"));
        }
        off = next_off;
    }
    // **ST-1013**: còn dư header cụt (< 512 byte) sau vòng lặp ⇒ tar bị cắt.
    if off != bytes.len() && off + 512 > bytes.len() {
        return Err("tar bị cắt: header cụt".to_string());
    }
    if out.is_empty() {
        return Err("tarball không có tệp thường nào".to_string());
    }
    Ok(out)
}

/// Giải `.tar.gz` (giới hạn 16 MiB sau giải nén).
pub fn giai_tar_gz(gz: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut dec = flate2::read::MultiGzDecoder::new(gz);
    let mut tar = Vec::new();
    let n = dec
        .by_ref()
        .take((MAX_TAR + 1) as u64)
        .read_to_end(&mut tar)
        .map_err(|e| format!("không giải nén được `.tar.gz`: {e}"))?;
    if n > MAX_TAR {
        return Err(format!("archive giải nén vượt giới hạn {MAX_TAR} byte"));
    }
    tar_doc(&tar)
}

/// Nếu mọi đường dẫn nằm dưới cùng một thư mục gốc (archive GitHub) và không có `vis.toml`
/// ở gốc ⇒ bóc thư mục đó.
pub fn boc_thu_muc_goc(map: BTreeMap<String, Vec<u8>>) -> BTreeMap<String, Vec<u8>> {
    if map.contains_key("vis.toml") {
        return map;
    }
    let Some(first) = map.keys().next() else {
        return map;
    };
    let Some(root) = first.split('/').next().map(str::to_string) else {
        return map;
    };
    if root.is_empty()
        || !map.keys().all(|k| {
            k.strip_prefix(&root)
                .and_then(|x| x.strip_prefix('/'))
                .is_some()
        })
    {
        return map;
    }
    let mut out = BTreeMap::new();
    for (k, v) in map {
        if let Some(rest) = k.strip_prefix(&root).and_then(|x| x.strip_prefix('/')) {
            out.insert(rest.to_string(), v);
        }
    }
    out
}

fn header(path: &str, len: usize) -> Result<[u8; 512], String> {
    // **ST-1241**: so bằng u64 để biên dịch được target con trỏ 32-bit (wasm32).
    if len as u64 > 0o77_777_777_777u64 {
        return Err(format!("tệp quá lớn để đóng tar: {len} byte"));
    }
    let (name, prefix): (&str, &str) = if path.len() <= 100 {
        (path, "")
    } else {
        // **ST-898** — dùng trường ustar `prefix` (155 byte) + `name` (100 byte); reader đã nối lại.
        let b = path.as_bytes();
        let mut tach = None;
        for i in (1..b.len()).rev() {
            if b[i] == b'/' && i <= 155 && b.len() - i - 1 <= 100 && b.len() - i - 1 > 0 {
                tach = Some(i);
                break;
            }
        }
        let Some(i) = tach else {
            return Err(format!("đường dẫn tar quá dài: `{path}`"));
        };
        (&path[i + 1..], &path[..i])
    };
    if name.len() > 100 || prefix.len() > 155 {
        return Err(format!("đường dẫn tar quá dài: `{path}`"));
    }
    let mut h = [0u8; 512];
    h[..name.len()].copy_from_slice(name.as_bytes());
    if !prefix.is_empty() {
        h[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
    }
    h[100..108].copy_from_slice(b"0000644\0");
    h[108..116].copy_from_slice(b"0000000\0");
    h[116..124].copy_from_slice(b"0000000\0");
    h[124..136].copy_from_slice(format!("{len:011o}\0").as_bytes());
    h[136..148].copy_from_slice(b"00000000000\0");
    for x in &mut h[148..156] {
        *x = b' ';
    }
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    let sum: u32 = h.iter().map(|&x| u32::from(x)).sum();
    let cks = format!("{sum:06o}\0 ");
    h[148..156].copy_from_slice(cks.as_bytes());
    Ok(h)
}

/// Đóng `.tar.gz` tất định (path sắp theo byte, mtime=0, mode=0644).
pub fn tao_tar_gz(map: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>, String> {
    if map.is_empty() {
        return Err("không có tệp nào để đóng gói".to_string());
    }
    if map.len() > MAX_TEP {
        return Err(format!("quá nhiều tệp ({}) — trần {MAX_TEP}", map.len()));
    }
    // **ST-898** — chặn tổng kích thước tar trước khi dựng để gói tự tạo luôn đọc lại được.
    let mut tong = 1_024usize;
    for (path, data) in map {
        kiem_path(path)?;
        let _ = header(path, data.len())?;
        let pad = (512 - (data.len() % 512)) % 512;
        let khoi = 512usize
            .checked_add(data.len())
            .and_then(|x| x.checked_add(pad))
            .ok_or_else(|| format!("tệp `{path}` quá lớn để đóng tar"))?;
        tong = tong
            .checked_add(khoi)
            .ok_or_else(|| "tổng kích thước tar tràn".to_string())?;
        if tong > MAX_TAR {
            return Err(format!("tổng kích thước gói vượt giới hạn {MAX_TAR} byte"));
        }
    }
    let mut tar = Vec::with_capacity(tong);
    for (path, data) in map {
        let h = header(path, data.len())?;
        tar.extend_from_slice(&h);
        tar.extend_from_slice(data);
        let pad = (512 - (data.len() % 512)) % 512;
        tar.extend(std::iter::repeat_n(0u8, pad));
    }
    tar.extend(std::iter::repeat_n(0u8, 1_024));
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&tar)
        .map_err(|e| format!("nén gzip lỗi: {e}"))?;
    let gz = enc.finish().map_err(|e| format!("nén gzip lỗi: {e}"))?;
    if gz.len() > vis_http::MAX_HTTP {
        return Err(format!(
            "gói nén vượt giới hạn tải HTTPS {} byte",
            vis_http::MAX_HTTP
        ));
    }
    Ok(gz)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(entries: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.as_bytes().to_vec()))
            .collect()
    }

    #[test]
    fn tar_gz_vong_tron_va_boc_thu_muc_goc() {
        let m = map(&[("vis.toml", "x"), ("src/lib.vis", "y")]);
        let gz = tao_tar_gz(&m).unwrap();
        let d = giai_tar_gz(&gz).unwrap();
        assert_eq!(d, m);
        let co_goc = map(&[
            ("repo-v0.1.0/vis.toml", "x"),
            ("repo-v0.1.0/src/lib.vis", "y"),
        ]);
        let b = boc_thu_muc_goc(co_goc);
        assert_eq!(b, m);
        assert_eq!(boc_thu_muc_goc(m.clone()), m);
    }

    #[test]
    fn tar_tu_choi_path_traversal_va_khong_du_lieu_rac() {
        let mut bad = map(&[("../x", "x")]);
        assert!(tao_tar_gz(&bad).is_err());
        bad.clear();
        bad.insert("/abs".to_string(), b"x".to_vec());
        assert!(tao_tar_gz(&bad).is_err());
        assert!(giai_tar_gz(b"khong-phai-gzip").is_err());
        assert!(tao_tar_gz(&BTreeMap::new()).is_err());
    }

    fn header_muc(path: &str, data: &[u8], typeflag: u8) -> Vec<u8> {
        let mut h = header(path, data.len()).unwrap();
        h[156] = typeflag;
        for x in &mut h[148..156] {
            *x = b' ';
        }
        let sum: u32 = h.iter().map(|&x| u32::from(x)).sum();
        let cks = format!("{sum:06o}\0 ");
        h[148..156].copy_from_slice(cks.as_bytes());
        let mut out = h.to_vec();
        out.extend_from_slice(data);
        out.extend(std::iter::repeat_n(0u8, (512 - data.len() % 512) % 512));
        out
    }

    #[test]
    fn tar_nhan_thu_muc_pax_va_gnu_longname_tu_choi_symlink() {
        let mut tar = Vec::new();
        tar.extend_from_slice(&header_muc("parent/", b"", b'5'));
        tar.extend_from_slice(&header_muc("pax_global_header", b"14 comment=x\n", b'g'));
        tar.extend_from_slice(&header_muc("p/vis.toml", b"ok", b'0'));
        tar.extend(std::iter::repeat_n(0u8, 1024));
        let d = tar_doc(&tar).expect("tar GitHub có thư mục/pax");
        assert_eq!(d.get("p/vis.toml").map(Vec::as_slice), Some(b"ok".as_ref()));

        let mut bad = header_muc("link", b"", b'2');
        bad.extend(std::iter::repeat_n(0u8, 1024));
        assert!(tar_doc(&bad).is_err(), "symlink phải bị từ chối");
        let mut trav = header_muc("../thoat", b"x", b'0');
        trav.extend(std::iter::repeat_n(0u8, 1024));
        assert!(
            tar_doc(&trav).is_err(),
            "path traversal trong tar phải bị từ chối"
        );
        let mut badh = header_muc("hard", b"", b'1');
        badh.extend(std::iter::repeat_n(0u8, 1024));
        assert!(tar_doc(&badh).is_err(), "hardlink phải bị từ chối");

        let mut long = header_muc("././@LongLink", b"thu-muc-rat-dai/vis.toml\0", b'L');
        long.extend_from_slice(&header_muc("thu-muc-rat-dai/vis.toml", b"ok2", b'0'));
        long.extend(std::iter::repeat_n(0u8, 1024));
        let d2 = tar_doc(&long).expect("GNU longname");
        assert_eq!(
            d2.get("thu-muc-rat-dai/vis.toml").map(Vec::as_slice),
            Some(b"ok2".as_ref())
        );
    }

    #[test]
    fn st1136_pax_do_dai_tu_choi_dau_cong() {
        assert!(doc_pax_path(b"13 comment=x\n").unwrap().is_none());
        let e = doc_pax_path(b"+7 a=1\n").unwrap_err();
        assert!(e.contains("độ dài hỏng"), "{e}");
        assert!(doc_pax_path(b"6 a=1\n").unwrap().is_none());
    }

    #[test]
    fn st890_pax_vuot_gioi_han_header_tran_va_fuzz() {
        assert!(header("a", 0o100_000_000_000).is_err());
        let mut pax = Vec::new();
        pax.extend_from_slice(&header_muc("PaxHeaders/x", &vec![b'x'; MAX_PAX + 1], b'x'));
        let e = tar_doc(&pax).unwrap_err();
        assert!(e.contains("pax"), "{e}");
        let mut s: u64 = 0xD1B5_4A32_D192_ED03;
        let base = tao_tar_gz(&map(&[("vis.toml", "x"), ("src/lib.vis", "y")])).unwrap();
        for ca in 0..1000u32 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let mut v = base.clone();
            let n = (s as usize) % 6 + 1;
            for _ in 0..n {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let op = (s as usize) % 3;
                let i = (s as usize) % v.len();
                match op {
                    0 => v[i] ^= 1 << ((s >> 8) as u8 % 8),
                    1 => v.truncate(i.max(1)),
                    _ => v[i] = (s >> 16) as u8,
                }
                if v.is_empty() {
                    v.push(0);
                }
            }
            let r = std::panic::catch_unwind(|| {
                let _ = tar_doc(&v);
                let _ = giai_tar_gz(&v);
            });
            assert!(r.is_ok(), "panic ca={ca}");
        }
        let mut rnd: u64 = 0x5EED_CAFE_1234_5678;
        for ca in 0..600u32 {
            rnd ^= rnd << 13;
            rnd ^= rnd >> 7;
            rnd ^= rnd << 17;
            let len = (rnd as usize) % 2048;
            let v: Vec<u8> = (0..len)
                .map(|_| {
                    rnd ^= rnd << 13;
                    rnd ^= rnd >> 7;
                    rnd ^= rnd << 17;
                    (rnd >> 24) as u8
                })
                .collect();
            let r = std::panic::catch_unwind(|| {
                let _ = tar_doc(&v);
                let _ = giai_tar_gz(&v);
            });
            assert!(r.is_ok(), "panic random ca={ca}");
        }
    }

    #[test]
    fn st890_roundtrip_property_tar_gz() {
        let mut s: u64 = 0x1234_ABCD_5678_EF01;
        for ca in 0..80u32 {
            let mut m = BTreeMap::new();
            let n = (ca % 5) + 1;
            for i in 0..n {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                let p = format!("dir{}/f{}.vis", i % 2, i);
                let len = (s as usize) % 200;
                m.insert(p, vec![(ca as u8).wrapping_add(i as u8); len]);
            }
            let gz = tao_tar_gz(&m).unwrap();
            assert_eq!(giai_tar_gz(&gz).unwrap(), m, "ca={ca}");
        }
    }

    #[test]
    fn duong_index_theo_do_dai_ten() {
        assert_eq!(duong_index("a"), "index/1/a.json");
        assert_eq!(duong_index("ab"), "index/2/ab.json");
        assert_eq!(duong_index("abc"), "index/3/a/abc.json");
        assert_eq!(duong_index("web"), "index/3/w/web.json");
        assert_eq!(duong_index("jsonrpc"), "index/js/on/jsonrpc.json");
        // Tên không ASCII không được panic khi cắt theo ký tự.
        assert_eq!(duong_index("mít"), "index/3/m/mít.json");
        assert_eq!(duong_index("mítx"), "index/mí/tx/mítx.json");
    }
    #[test]
    fn st898_ustar_prefix_duong_dai_va_tran_tong_goi() {
        let path = format!("{}/{}/vis.toml", "a".repeat(70), "b".repeat(50));
        assert!(path.len() > 100);
        let m = BTreeMap::from([(path, b"x".to_vec())]);
        let gz = tao_tar_gz(&m).unwrap();
        assert_eq!(giai_tar_gz(&gz).unwrap(), m);
        assert!(header(&"z".repeat(120), 0).is_err());
        let big = BTreeMap::from([("big".to_string(), vec![0u8; MAX_TAR])]);
        let e = tao_tar_gz(&big).unwrap_err();
        assert!(e.contains("vượt giới hạn"), "{e}");
    }

    #[test]
    fn st898_goi_nen_vuot_tran_https_bi_tu_choi() {
        let mut s: u32 = 0x1234_5678;
        let mut data = Vec::with_capacity(9_000_000);
        for _ in 0..9_000_000 {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            data.push((s >> 24) as u8);
        }
        let m = BTreeMap::from([("data.bin".to_string(), data)]);
        let e = tao_tar_gz(&m).unwrap_err();
        assert!(e.contains("nén vượt giới hạn"), "{e}");
    }
    /// **ST-1013** — `tar_doc` từ chối tar bị cắt (thiếu padding/dữ liệu hoặc header cụt).
    #[test]
    fn st1013_tar_tu_choi_bi_cat_thieu_padding_va_header_cut() {
        let mut full = header_muc("a", b"x", b'0');
        full.extend(std::iter::repeat_n(0u8, 1024));
        assert!(tar_doc(&full).unwrap().contains_key("a"));
        // Thiếu padding của mục (cắt 100 byte cuối của khối dữ liệu+padding).
        let cut = full[..full.len() - 1024 - 100].to_vec();
        let e = tar_doc(&cut).unwrap_err();
        assert!(e.contains("bị cắt"), "{e}");
        // Còn header cụt (< 512 byte) sau mục hợp lệ.
        let mut cut2 = header_muc("a", b"x", b'0');
        cut2.extend(std::iter::repeat_n(0x41u8, 200));
        let e2 = tar_doc(&cut2).unwrap_err();
        assert!(e2.contains("bị cắt"), "{e2}");
        // Không có zero-block nhưng kết thúc đúng sau padding vẫn nhận.
        let no_zero = header_muc("a", b"x", b'0');
        assert!(tar_doc(&no_zero).unwrap().contains_key("a"));
    }
}
