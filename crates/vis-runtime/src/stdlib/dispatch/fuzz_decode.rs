// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1460 (0.16-4)** — fuzz tất định cho các decoder/parser thuần runtime:
//! `compress.gzip_decode`/`zlib_decode`/`deflate_decode`, `shell` quote/join/split POSIX & Windows, và
//! `http.parse_multipart`. Không panic trên dữ liệu hỏng/đột biến; giữ bất biến roundtrip
//! của shell và trần phần multipart. Chạy dài bằng biến môi trường:
//! `VIS_RUNTIME_FUZZ_CA=2000000` hoặc `VIS_RUNTIME_FUZZ_SECONDS=7200 cargo test -p vis-runtime
//! --lib fuzz_decode -- --nocapture`.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use super::super::http_multipart;
use super::super::*;
use super::base64;
use super::bytes;
use super::compress;
use super::csv;
use super::semver;
use super::shell;
use super::text;
use super::url;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    fn duoi(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next() % n as u64) as usize
        }
    }
}

fn seed() -> u64 {
    std::env::var("VIS_RUNTIME_FUZZ_SEED")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0x5EED_2026_1221)
}

fn so_ca() -> u64 {
    std::env::var("VIS_RUNTIME_FUZZ_CA")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(2000)
}

fn so_giay() -> f64 {
    std::env::var("VIS_RUNTIME_FUZZ_SECONDS")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|&n| n > 0.0)
        .unwrap_or(0.0)
}

const KY_TU: &[char] = &[
    'a', 'b', 'z', '0', ' ', '\t', '\n', '\r', '"', '\'', '\\', ';', '|', '&', '$', '`', '*', '?',
    '[', ']', '=', '%', '#', '-', '_', '.', '/', ':', '\u{0}', 'é', '中', '😀',
];

fn chuoi_ngau_nhien(rng: &mut Lcg, max: usize) -> String {
    let n = rng.duoi(max + 1);
    let mut s = String::new();
    for _ in 0..n {
        s.push(KY_TU[rng.duoi(KY_TU.len())]);
    }
    s
}

fn dot_bien_bytes(rng: &mut Lcg, goc: &[u8]) -> Vec<u8> {
    let mut v = goc.to_vec();
    let thao_tac = 1 + rng.duoi(3);
    for _ in 0..thao_tac {
        match rng.duoi(4) {
            0 if !v.is_empty() => {
                let i = rng.duoi(v.len());
                v[i] ^= 1 << rng.duoi(8);
            }
            1 => {
                let i = rng.duoi(v.len() + 1);
                v.insert(i, (rng.next() & 0xff) as u8);
            }
            2 if !v.is_empty() => {
                let i = rng.duoi(v.len());
                v.remove(i);
            }
            _ => {
                if !v.is_empty() {
                    let n = rng.duoi(v.len() + 1);
                    v.truncate(n);
                }
            }
        }
        if v.len() > 4096 {
            v.truncate(4096);
        }
    }
    v
}

/// Gọi decoder nén; `Err` nếu bất ngờ trap `Abort`, còn `Ok(bool)` = dữ liệu giải nén thành công.
fn goi_compress(id: StdId, data: &[u8]) -> Result<bool, String> {
    let args = [Value::Bytes(data.to_vec())];
    let v = compress::goi(id, &args, Span::new(0, 0)).map_err(|_| "Abort bất ngờ".to_string())?;
    Ok(matches!(v, Value::Enum(e) if e.variant == "Ok"))
}

#[test]
fn fuzz_decode_compress_shell_multipart() {
    let bat_dau = Instant::now();
    let seed = seed();
    let ca_toi_da = so_ca();
    let giay = so_giay();
    let han = Duration::from_secs_f64(giay);
    let mut rng = Lcg(seed);
    // Mẫu nén hợp lệ để đột biến (gzip/zlib của văn bản lặp).
    let mau = b"ViScript fuzz compress du lieu lap lai 0123456789 ".repeat(4);
    let gz = match compress::goi(
        StdId::CompressGzipEncode,
        &[Value::Bytes(mau.clone())],
        Span::new(0, 0),
    )
    .ok()
    .and_then(|v| match v {
        Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
            Value::Bytes(b) => Some(b.clone()),
            _ => None,
        },
        _ => None,
    }) {
        Some(b) => b,
        None => panic!("không tạo được mẫu gzip"),
    };
    let zl = match compress::goi(
        StdId::CompressZlibEncode,
        &[Value::Bytes(mau.clone())],
        Span::new(0, 0),
    )
    .ok()
    .and_then(|v| match v {
        Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
            Value::Bytes(b) => Some(b.clone()),
            _ => None,
        },
        _ => None,
    }) {
        Some(b) => b,
        None => panic!("không tạo được mẫu zlib"),
    };
    let df = match compress::goi(
        StdId::CompressDeflateEncode,
        &[Value::Bytes(mau.clone())],
        Span::new(0, 0),
    )
    .ok()
    .and_then(|v| match v {
        Value::Enum(e) if e.variant == "Ok" => match &e.args[0] {
            Value::Bytes(b) => Some(b.clone()),
            _ => None,
        },
        _ => None,
    }) {
        Some(b) => b,
        None => panic!("không tạo được mẫu deflate"),
    };
    let ct_mau = "multipart/form-data; boundary=vifuzz";
    let body_mau = "--vifuzz\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\nxin chào\r\n--vifuzz\r\nContent-Disposition: form-data; name=\"f\"; filename=\"x.txt\"\r\nContent-Type: text/plain\r\n\r\nnoi dung\r\n--vifuzz--\r\n";
    let (mut tong, mut gz_ok, mut zl_ok, mut df_ok, mut mp_ok, mut sh_ok) =
        (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut vi_pham: Vec<String> = Vec::new();
    loop {
        if giay > 0.0 {
            if bat_dau.elapsed() >= han {
                break;
            }
        } else if tong >= ca_toi_da {
            break;
        }
        tong += 1;
        // 1) Compress gzip/zlib/deflate: decode dữ liệu đột biến/ngẫu nhiên không panic, trả Value.
        for (id, goc, dem) in [
            (StdId::CompressGzipDecode, &gz, &mut gz_ok),
            (StdId::CompressZlibDecode, &zl, &mut zl_ok),
            (StdId::CompressDeflateDecode, &df, &mut df_ok),
        ] {
            let data = if rng.duoi(2) == 0 {
                dot_bien_bytes(&mut rng, goc)
            } else {
                let n = rng.duoi(64);
                (0..n).map(|_| (rng.next() & 0xff) as u8).collect()
            };
            let kq = catch_unwind(AssertUnwindSafe(|| goi_compress(id, &data)));
            match kq {
                Ok(Ok(ok)) => {
                    if ok {
                        *dem += 1;
                    }
                }
                Ok(Err(why)) => {
                    vi_pham.push(format!("COMPRESS {why} {id:?} data={data:?}"));
                    break;
                }
                Err(_) => {
                    vi_pham.push(format!("COMPRESS panic {id:?} data={data:?}"));
                    break;
                }
            }
        }
        if !vi_pham.is_empty() {
            break;
        }
        // 2) Shell quote/join/split: NUL ⇒ Err; không NUL ⇒ roundtrip join→split đúng argv.
        let args: Vec<String> = (0..rng.duoi(5))
            .map(|_| chuoi_ngau_nhien(&mut rng, 24))
            .collect();
        let co_nul = args.iter().any(|s| s.contains('\0'));
        let kq = catch_unwind(AssertUnwindSafe(|| {
            for a in &args {
                let _ = shell::quote_posix(a, "shell.quote_posix");
                let _ = shell::quote_windows(a, "shell.quote_windows");
            }
            let jp = shell::join_posix(&args, "shell.join_posix");
            let jw = shell::join_windows(&args, "shell.join_windows");
            if co_nul {
                return (jp.is_err() && jw.is_err(), String::new());
            }
            let (Ok(jp), Ok(jw)) = (jp, jw) else {
                return (false, format!("join lỗi không NUL: {args:?}"));
            };
            let (Ok(sp), Ok(sw)) = (
                shell::split_posix(&jp, "shell.split_posix"),
                shell::split_windows(&jw, "shell.split_windows"),
            ) else {
                return (
                    false,
                    format!("split lỗi: args={args:?} jp={jp:?} jw={jw:?}"),
                );
            };
            let (ok_p, ok_w) = (sp == args, sw == args);
            (
                ok_p && ok_w,
                format!("roundtrip args={args:?} jp={jp:?} sp={sp:?} jw={jw:?} sw={sw:?}"),
            )
        }));
        match kq {
            Ok((ok, why)) => {
                if ok {
                    sh_ok += 1;
                } else {
                    vi_pham.push(format!("SHELL lỗi ca={tong} {why}"));
                    break;
                }
            }
            Err(_) => {
                vi_pham.push(format!("SHELL panic args={args:?}"));
                break;
            }
        }
        // 3) Multipart: content-type/body đột biến không panic; Ok ⇒ mỗi phần có tên không rỗng
        // (parse đã bắt buộc `name`), số phần ≤ 1024.
        let ct = {
            let mut c = ct_mau.to_string();
            if rng.duoi(2) == 0 {
                let i = rng.duoi(c.len() + 1);
                c.insert(i, KY_TU[rng.duoi(KY_TU.len())]);
            } else {
                c = chuoi_ngau_nhien(&mut rng, 48);
            }
            c
        };
        let body = {
            let mut b: Vec<char> = body_mau.chars().collect();
            for _ in 0..(1 + rng.duoi(4)) {
                match rng.duoi(4) {
                    0 if !b.is_empty() => {
                        let i = rng.duoi(b.len());
                        b[i] = KY_TU[rng.duoi(KY_TU.len())];
                    }
                    1 => {
                        let i = rng.duoi(b.len() + 1);
                        b.insert(i, KY_TU[rng.duoi(KY_TU.len())]);
                    }
                    2 if !b.is_empty() => {
                        let i = rng.duoi(b.len());
                        b.remove(i);
                    }
                    _ => {
                        let n = rng.duoi(b.len() + 1);
                        b.truncate(n);
                    }
                }
            }
            b.into_iter().collect::<String>()
        };
        let kq = catch_unwind(AssertUnwindSafe(|| http_multipart::parse(&ct, &body)));
        match kq {
            Ok(Ok(parts)) => {
                mp_ok += 1;
                if parts.len() > 1024 {
                    vi_pham.push(format!(
                        "MULTIPART bất biến ca={tong} parts={} ct={ct:?}",
                        parts.len()
                    ));
                    break;
                }
            }
            Ok(Err(_)) => {}
            Err(_) => {
                vi_pham.push(format!("MULTIPART panic ca={tong} ct={ct:?} body={body:?}"));
                break;
            }
        }
    }
    let giay = bat_dau.elapsed().as_secs_f64();
    println!(
        "RUNTIME-FUZZ seed={seed} ca={tong} gz_dec_ok={gz_ok} zl_dec_ok={zl_ok} df_dec_ok={df_ok} sh_ok={sh_ok} mp_ok={mp_ok} vi_pham={} giay={:.2} ca_giay={:.0}",
        vi_pham.len(),
        giay,
        if giay > 0.0 { tong as f64 / giay } else { 0.0 }
    );
    assert!(vi_pham.is_empty(), "vi phạm: {vi_pham:?}");
}

/// **ST-1465** — fuzz no-panic cho các decoder/parser thuần khác: base64, url, csv, semver,
/// text.normalize, bytes.from_hex. Mọi đối số đúng kiểu; lỗi dữ liệu phải trả `Ok(Value)` (Err
/// data), không panic và không `Abort`. Chạy dài:
/// `VIS_MISC_FUZZ_SECONDS=7200 cargo test -p vis-runtime --lib fuzz_decode -- --nocapture`.
#[test]
fn fuzz_decoders_khac_khong_panic() {
    let seed = std::env::var("VIS_MISC_FUZZ_SEED")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0x5EED_2026_1222);
    let ca_toi_da = std::env::var("VIS_MISC_FUZZ_CA")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(1000);
    let giay = std::env::var("VIS_MISC_FUZZ_SECONDS")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|&n| n > 0.0)
        .unwrap_or(0.0);
    let bat_dau = Instant::now();
    let han = Duration::from_secs_f64(giay);
    let mut rng = Lcg(seed);
    const KY2: &[char] = &[
        'a', 'b', '1', '9', '+', '/', '=', '%', '2', 'E', 'F', '?', '#', '&', ';', ',', '"', '\'',
        '\\', ' ', '\t', '\r', '\n', '[', ']', '(', ')', '.', '-', '_', ':', '@', 'é', '中', '😀',
        '\u{0}',
    ];
    let seeds: &[&str] = &[
        "aGVsbG8=",
        "aHR0cHM6Ly9leGFtcGxlLmNvbS9hP2I9MQ==",
        "https://example.com/a/b?x=1&y=2",
        "NFC",
        "NFD",
        "NFKC",
        "NFKD",
        "123",
        "1.2.3",
        "a,b,\"c\"\n1,2,3",
        "deadbeef",
    ];
    let forms = ["NFC", "NFD", "NFKC", "NFKD", "nfc", "", "x"];
    let delim = [",", ";", "\t", "|", "é", "\n", "\r", "\0", "x", ""];
    let mut tong = 0u64;
    let mut ok = 0u64;
    let mut vi_pham: Vec<String> = Vec::new();
    loop {
        if giay > 0.0 {
            if bat_dau.elapsed() >= han {
                break;
            }
        } else if tong >= ca_toi_da {
            break;
        }
        tong += 1;
        let s = if rng.duoi(3) == 0 {
            let base = seeds[rng.duoi(seeds.len())];
            let mut cs: Vec<char> = base.chars().collect();
            for _ in 0..(1 + rng.duoi(4)) {
                match rng.duoi(3) {
                    0 if !cs.is_empty() => {
                        let i = rng.duoi(cs.len());
                        cs[i] = KY2[rng.duoi(KY2.len())];
                    }
                    1 => {
                        let i = rng.duoi(cs.len() + 1);
                        cs.insert(i, KY2[rng.duoi(KY2.len())]);
                    }
                    _ if !cs.is_empty() => {
                        let i = rng.duoi(cs.len());
                        cs.remove(i);
                    }
                    _ => {}
                }
            }
            cs.into_iter().collect::<String>()
        } else {
            let n = rng.duoi(64);
            (0..n).map(|_| KY2[rng.duoi(KY2.len())]).collect::<String>()
        };
        let s2 = if rng.duoi(2) == 0 {
            s.clone()
        } else {
            seeds[rng.duoi(seeds.len())].to_string()
        };
        let form = forms[rng.duoi(forms.len())];
        let dm = delim[rng.duoi(delim.len())];
        // Mỗi lời gọi trong catch_unwind; `goi` module trả `R<Value>` — Err(_) = Abort bất ngờ.
        let cases: Vec<(&str, StdId, Vec<Value>)> = vec![
            (
                "base64.decode",
                StdId::Base64Decode,
                vec![Value::Str(s.clone())],
            ),
            (
                "base64.decode_url",
                StdId::Base64DecodeUrl,
                vec![Value::Str(s.clone())],
            ),
            (
                "base64.decode_str",
                StdId::Base64DecodeStr,
                vec![Value::Str(s.clone())],
            ),
            (
                "bytes.from_hex",
                StdId::BytesFromHex,
                vec![Value::Str(s.clone())],
            ),
            (
                "semver.compare",
                StdId::SemverCompare,
                vec![Value::Str(s.clone()), Value::Str(s2.clone())],
            ),
            ("url.parse", StdId::UrlParse, vec![Value::Str(s.clone())]),
            (
                "url.parse_query",
                StdId::UrlParseQuery,
                vec![Value::Str(s.clone())],
            ),
            ("csv.parse", StdId::CsvParse, vec![Value::Str(s.clone())]),
            (
                "csv.parse_with",
                StdId::CsvParseWith,
                vec![Value::Str(s.clone()), Value::Str(dm.to_string())],
            ),
            (
                "text.normalize",
                StdId::TextNormalize,
                vec![Value::Str(s.clone()), Value::Str(form.to_string())],
            ),
        ];
        for (ten, id, args) in cases {
            let kq = catch_unwind(AssertUnwindSafe(|| match id {
                StdId::Base64Decode | StdId::Base64DecodeUrl | StdId::Base64DecodeStr => {
                    base64::goi(id, &args, Span::new(0, 0))
                }
                StdId::BytesFromHex => bytes::goi(id, &args, Span::new(0, 0)),
                StdId::SemverCompare => semver::goi(id, &args, Span::new(0, 0)),
                StdId::UrlParse | StdId::UrlParseQuery => url::goi(id, &args, Span::new(0, 0)),
                StdId::CsvParse | StdId::CsvParseWith => csv::goi(id, &args, Span::new(0, 0)),
                StdId::TextNormalize => text::goi(id, &args, Span::new(0, 0)),
                _ => unreachable!(),
            }));
            match kq {
                Ok(Ok(_)) => ok += 1,
                Ok(Err(e)) => {
                    vi_pham.push(format!("{ten} Abort ca={tong} args={args:?}: {e:?}"));
                    break;
                }
                Err(_) => {
                    vi_pham.push(format!("{ten} panic ca={tong} args={args:?}"));
                    break;
                }
            }
        }
        if !vi_pham.is_empty() {
            break;
        }
    }
    let giay = bat_dau.elapsed().as_secs_f64();
    println!(
        "MISC-FUZZ seed={seed} ca={tong} goi_ok={ok} vi_pham={} giay={:.2} ca_giay={:.0}",
        vi_pham.len(),
        giay,
        if giay > 0.0 { tong as f64 / giay } else { 0.0 }
    );
    assert!(vi_pham.is_empty(), "vi phạm: {vi_pham:?}");
}
