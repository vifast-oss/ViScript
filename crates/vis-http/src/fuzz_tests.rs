// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1464 (0.16-4)** — fuzz tất định cho parser HTTP/1.1 của `vis-http`:
//! `doc_header_day_du`, `ghep_chunked`, `giai_nen_than`, `tach_url`, `noi_location`,
//! `chuan_hoa_target`, `kiem_header_nguoi_dung` và helper `header_gia_tri_*`.
//! Mặc định 1.000 ca gate; chạy dài:
//! `VIS_HTTP_FUZZ_SECONDS=7200 cargo test -p vis-http --lib fuzz_tests -- --nocapture`.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use crate::header::{doc_header_day_du, ghep_chunked, giai_nen_than};
use crate::request::{
    chuan_hoa_target, header_gia_tri_ce, header_gia_tri_duy_nhat, kiem_header_nguoi_dung,
    la_token_header, noi_location,
};
use crate::url::tach_url;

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

const KY: &[u8] = b"abcXYZ019 \t\r\n:/?#[]@!$&'()*+,;=%.-_\\\"<>{}";

fn chuoi(rng: &mut Lcg, max: usize) -> String {
    let n = rng.duoi(max + 1);
    (0..n).map(|_| KY[rng.duoi(KY.len())] as char).collect()
}

fn dot_bien(rng: &mut Lcg, goc: &[u8]) -> Vec<u8> {
    let mut v = goc.to_vec();
    for _ in 0..(1 + rng.duoi(3)) {
        match rng.duoi(4) {
            0 if !v.is_empty() => {
                let i = rng.duoi(v.len());
                v[i] ^= 1 << rng.duoi(8);
            }
            1 => {
                let i = rng.duoi(v.len() + 1);
                v.insert(i, KY[rng.duoi(KY.len())]);
            }
            2 if !v.is_empty() => {
                let i = rng.duoi(v.len());
                v.remove(i);
            }
            _ => {
                let n = rng.duoi(v.len() + 1);
                v.truncate(n);
            }
        }
    }
    if v.len() > 4096 {
        v.truncate(4096);
    }
    v
}

#[test]
fn fuzz_http_parsers_khong_panic() {
    let seed = std::env::var("VIS_HTTP_FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0x5EED_2026_1222);
    let ca_toi_da = std::env::var("VIS_HTTP_FUZZ_CA")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(1000);
    let giay = std::env::var("VIS_HTTP_FUZZ_SECONDS")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|&n| n > 0.0)
        .unwrap_or(0.0);
    let bat_dau = Instant::now();
    let han = Duration::from_secs_f64(giay);
    let mut rng = Lcg(seed);

    let mau_header: &[&[u8]] = &[
        b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close",
        b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Encoding: gzip",
        b"HTTP/1.0 302 Found\r\nLocation: /x\r\nSet-Cookie: a=1; Path=/",
        b"HTTP/1.1 204 No Content\r\nX-A: 1\r\nX-A: 2",
        b"HTTP/1.1 304 Not Modified\r\nETag: \"v1\"",
    ];
    let mau_chunk: &[&[u8]] = &[
        b"4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n",
        b"4;ext=1\r\nWiki\r\n0\r\nX-T: 1\r\n\r\n",
        b"0\r\n\r\n",
        b"a\r\n0123456789\r\n0\r\n\r\n",
    ];
    let gz = crate::header::nen_gzip(b"ViScript HTTP fuzz body 0123456789 ".repeat(8).as_slice());
    let mau_url = "http://127.0.0.1:8080/a/b?x=1#frag";
    let mau_loc = [
        "/x",
        "../a",
        "?q=1",
        "//127.0.0.1/a",
        "http://127.0.0.1:80/a",
        "",
        "#frag",
        "/a%20b",
    ];
    let mut tong = 0u64;
    let mut header_ok = 0u64;
    let mut chunk_ok = 0u64;
    let mut gzip_ok = 0u64;
    let mut url_ok = 0u64;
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

        // 1) Header response: đột biến mẫu/ngẫu nhiên.
        let hdr = if rng.duoi(4) == 0 {
            let n = rng.duoi(128);
            (0..n).map(|_| KY[rng.duoi(KY.len())]).collect::<Vec<u8>>()
        } else {
            let idx = rng.duoi(mau_header.len());
            dot_bien(&mut rng, mau_header[idx])
        };
        let kq = catch_unwind(AssertUnwindSafe(|| {
            let r = doc_header_day_du(&hdr);
            // Các helper header con không được panic kể cả khi Ok.
            if let Ok(d) = &r {
                let _ = header_gia_tri_duy_nhat(&d.headers, "location");
                let _ = header_gia_tri_ce(&d.headers);
            }
            r.is_ok()
        }));
        match kq {
            Ok(ok) => {
                if ok {
                    header_ok += 1;
                }
            }
            Err(_) => {
                vi_pham.push(format!("HEADER panic ca={tong} data={hdr:?}"));
                break;
            }
        }

        // 2) Chunked decoder.
        let ch = if rng.duoi(4) == 0 {
            let n = rng.duoi(96);
            (0..n).map(|_| KY[rng.duoi(KY.len())]).collect::<Vec<u8>>()
        } else {
            let idx = rng.duoi(mau_chunk.len());
            dot_bien(&mut rng, mau_chunk[idx])
        };
        let kq = catch_unwind(AssertUnwindSafe(|| ghep_chunked(&ch)));
        match kq {
            Ok(Ok(v)) => {
                if let Some((body, dung)) = v {
                    if dung > ch.len() || body.len() > crate::MAX_HTTP {
                        vi_pham.push(format!(
                            "CHUNK bất biến ca={tong} dung={dung} len={} body={}",
                            ch.len(),
                            body.len()
                        ));
                        break;
                    }
                    chunk_ok += 1;
                }
            }
            Ok(Err(_)) => {}
            Err(_) => {
                vi_pham.push(format!("CHUNK panic ca={tong} data={ch:?}"));
                break;
            }
        }

        // 3) Giải nén gzip HTTP + content-encoding lạ.
        let data = if rng.duoi(3) == 0 {
            dot_bien(&mut rng, &gz)
        } else {
            let n = rng.duoi(64);
            (0..n).map(|_| (rng.next() & 0xff) as u8).collect()
        };
        let ce = match rng.duoi(5) {
            0 => Some("gzip"),
            1 => Some("x-gzip"),
            2 => Some("identity"),
            3 => Some("gzip, identity"),
            _ => Some("br, deflate"),
        };
        let kq = catch_unwind(AssertUnwindSafe(|| giai_nen_than(&data, ce)));
        match kq {
            Ok(Ok(v)) => {
                if v.len() > crate::MAX_HTTP {
                    vi_pham.push(format!(
                        "GZIP bất biến ca={tong} len={} > MAX_HTTP",
                        v.len()
                    ));
                    break;
                }
                gzip_ok += 1;
            }
            Ok(Err(_)) => {}
            Err(_) => {
                vi_pham.push(format!("GZIP panic ca={tong} ce={ce:?} data={data:?}"));
                break;
            }
        }

        // 4) URL/location/header người dùng.
        let u = if rng.duoi(3) == 0 {
            chuoi(&mut rng, 96)
        } else {
            let base: Vec<char> = mau_url.chars().collect();
            let mut cs = base;
            for _ in 0..(1 + rng.duoi(3)) {
                match rng.duoi(3) {
                    0 if !cs.is_empty() => {
                        let i = rng.duoi(cs.len());
                        cs[i] = KY[rng.duoi(KY.len())] as char;
                    }
                    1 => {
                        let i = rng.duoi(cs.len() + 1);
                        cs.insert(i, KY[rng.duoi(KY.len())] as char);
                    }
                    _ if !cs.is_empty() => {
                        let i = rng.duoi(cs.len());
                        cs.remove(i);
                    }
                    _ => {}
                }
            }
            cs.into_iter().collect()
        };
        let kq = catch_unwind(AssertUnwindSafe(|| match tach_url(&u) {
            Ok(p) => {
                let _ = p.authority();
                let _ = p.dia_chi();
                let _ = p.url();
                // location tương đối/ tuyệt đối phải trả URL parse lại được.
                for loc in mau_loc {
                    if let Ok(Some(u2)) = noi_location(&p, loc) {
                        if tach_url(&u2).is_err() {
                            return (true, format!("noi_location trả URL hỏng {u2:?} từ {u:?}"));
                        }
                    }
                }
                (true, String::new())
            }
            Err(_) => (false, String::new()),
        }));
        match kq {
            Ok((ok, why)) => {
                if ok {
                    url_ok += 1;
                }
                if !why.is_empty() {
                    vi_pham.push(format!("URL bất biến ca={tong}: {why}"));
                    break;
                }
            }
            Err(_) => {
                vi_pham.push(format!("URL panic ca={tong} u={u:?}"));
                break;
            }
        }

        let target = chuoi(&mut rng, 64);
        let _ = chuan_hoa_target(&target);
        let mut pairs: Vec<(String, String)> = Vec::new();
        for _ in 0..rng.duoi(4) {
            pairs.push((chuoi(&mut rng, 16), chuoi(&mut rng, 24)));
        }
        let kq = catch_unwind(AssertUnwindSafe(|| kiem_header_nguoi_dung(&pairs)));
        match kq {
            Ok(Ok(())) => {
                if pairs
                    .iter()
                    .any(|(k, v)| !la_token_header(k) || v.contains(['\r', '\n']))
                {
                    vi_pham.push(format!("HEADER-USER chấp nhận phi token/CRLF: {pairs:?}"));
                    break;
                }
            }
            Ok(Err(_)) => {}
            Err(_) => {
                vi_pham.push(format!("HEADER-USER panic pairs={pairs:?}"));
                break;
            }
        }
    }

    let giay = bat_dau.elapsed().as_secs_f64();
    println!(
        "HTTP-FUZZ seed={seed} ca={tong} header_ok={header_ok} chunk_ok={chunk_ok} gzip_ok={gzip_ok} url_ok={url_ok} vi_pham={} giay={:.2} ca_giay={:.0}",
        vi_pham.len(),
        giay,
        if giay > 0.0 { tong as f64 / giay } else { 0.0 }
    );
    assert!(vi_pham.is_empty(), "vi phạm: {vi_pham:?}");
}
