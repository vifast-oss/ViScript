// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1459 (0.16-4)** — fuzz tất định cho các decoder thuần của `vis-core` (`json`, `toml`, `ini`):
//! không panic trên chuỗi rác/đột biến; nếu decode thành công thì encode/roundtrip không panic và
//! decode lại được. Chạy dài bằng biến môi trường:
//! `VIS_DECODER_CA=5000000` hoặc `VIS_DECODER_SECONDS=7200 cargo test -p vis-core --test core_it
//! fuzz_decoders -- --nocapture`.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use vis_core::ini;
use vis_core::json::{decode as json_decode, decode_strict_boc, json as json_encode};
use vis_core::toml;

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
    std::env::var("VIS_DECODER_SEED")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0x5EED_2026_1221)
}

fn so_ca() -> u64 {
    std::env::var("VIS_DECODER_CA")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(5000)
}

fn so_giay() -> f64 {
    std::env::var("VIS_DECODER_SECONDS")
        .ok()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .filter(|&n| n > 0.0)
        .unwrap_or(0.0)
}

const MAU: &[&str] = &[
    r#"{"a":1,"b":[true,false,null,"x\u00e9"],"c":{"d":-1.5e3}}"#,
    "a = 1\n[b]\nc = \"x\\n\"\nd = 2026-12-19\ne = [1, 2, 3]\n",
    "[s]\na = \"x\"\nb = 1\n; comment\n# another\n",
];

const KY_TU: &[char] = &[
    'a', 'b', 'z', '0', '1', '9', '-', '+', '_', '.', ',', ':', ';', '=', '[', ']', '{', '}', '"',
    '\'', '\\', '/', ' ', '\t', '\n', '\r', '\u{0}', '\u{1f}', '\u{7f}', 'é', '中', '😀',
];

fn sinh_rong(rng: &mut Lcg) -> String {
    let n = rng.duoi(96);
    let mut s = String::with_capacity(n);
    for _ in 0..n {
        s.push(KY_TU[rng.duoi(KY_TU.len())]);
    }
    s
}

fn dot_bien(rng: &mut Lcg, goc: &str) -> String {
    let mut cs: Vec<char> = goc.chars().collect();
    match rng.duoi(6) {
        0 => return sinh_rong(rng),
        1 => {
            // Chèn ký tự ngẫu nhiên.
            let n = 1 + rng.duoi(4);
            for _ in 0..n {
                let i = rng.duoi(cs.len() + 1);
                cs.insert(i, KY_TU[rng.duoi(KY_TU.len())]);
            }
        }
        2 => {
            // Xoá một đoạn.
            if !cs.is_empty() {
                let a = rng.duoi(cs.len());
                let b = (a + 1 + rng.duoi(8)).min(cs.len());
                cs.drain(a..b);
            }
        }
        3 => {
            // Đổi một ký tự.
            if !cs.is_empty() {
                let i = rng.duoi(cs.len());
                cs[i] = KY_TU[rng.duoi(KY_TU.len())];
            }
        }
        4 => {
            // Nhân đôi một đoạn (lặp khoá/mảng/nesting).
            if !cs.is_empty() {
                let a = rng.duoi(cs.len());
                let b = (a + 1 + rng.duoi(12)).min(cs.len());
                let doan: Vec<char> = cs[a..b].to_vec();
                let i = rng.duoi(cs.len() + 1);
                for (k, c) in doan.into_iter().enumerate() {
                    cs.insert(i + k, c);
                }
            }
        }
        _ => {
            // Cắt cụt đầu/cuối.
            if !cs.is_empty() {
                let a = rng.duoi(cs.len());
                if rng.duoi(2) == 0 {
                    cs.truncate(a);
                } else {
                    cs.drain(..a);
                }
            }
        }
    }
    if cs.len() > 4096 {
        cs.truncate(4096);
    }
    cs.into_iter().collect()
}

#[test]
fn fuzz_decoders_json_toml_ini_khong_panic_va_roundtrip() {
    let bat_dau = Instant::now();
    let seed = seed();
    let ca_toi_da = so_ca();
    let giay = so_giay();
    let han = Duration::from_secs_f64(giay);
    let mut rng = Lcg(seed);
    let (mut tong, mut json_ok, mut toml_ok, mut ini_ok) = (0u64, 0u64, 0u64, 0u64);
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
        let goc = MAU[rng.duoi(MAU.len())];
        let s = dot_bien(&mut rng, goc);
        // JSON: decode / strict-boc không panic; Ok ⇒ encode rồi decode lại được.
        let kq = catch_unwind(AssertUnwindSafe(|| {
            let _ = decode_strict_boc(&s);
            match json_decode(&s) {
                Ok(v) => {
                    let mut out = String::new();
                    json_encode(&v, rng.duoi(2) == 0, &mut out);
                    let back = json_decode(&out);
                    (true, back.is_ok(), Some(v))
                }
                Err(_) => (false, true, None),
            }
        }));
        match kq {
            Ok((ok, rt, _)) => {
                if ok {
                    json_ok += 1;
                }
                if !rt {
                    vi_pham.push(format!("JSON roundtrip lỗi ca={tong} input={s:?}"));
                    break;
                }
            }
            Err(_) => {
                vi_pham.push(format!("JSON panic ca={tong} input={s:?}"));
                break;
            }
        }
        // TOML: decode / encode không panic; decode Ok ⇒ encode Ok (root Obj) và decode lại được.
        let kq = catch_unwind(AssertUnwindSafe(|| match toml::decode(&s) {
            Ok(v) => match toml::encode(&v) {
                Ok(t) => match toml::decode(&t) {
                    Ok(_) => (true, true, String::new()),
                    Err(e) => (true, false, format!("decode lại: {e}")),
                },
                Err(e) => (true, false, format!("encode: {e}")),
            },
            Err(_) => (false, true, String::new()),
        }));
        match kq {
            Ok((ok, rt_ok, why)) => {
                if ok {
                    toml_ok += 1;
                }
                if !rt_ok {
                    vi_pham.push(format!(
                        "TOML roundtrip lỗi ca={tong} why={why} input={s:?}"
                    ));
                    break;
                }
            }
            Err(_) => {
                vi_pham.push(format!("TOML panic ca={tong} input={s:?}"));
                break;
            }
        }
        // INI: parse / encode không panic; parse Ok ⇒ encode Ok và parse lại đúng cặp khoá/giá trị.
        let kq = catch_unwind(AssertUnwindSafe(|| match ini::parse(&s) {
            Ok(pairs) => match ini::encode(&pairs) {
                Ok(t) => match ini::parse(&t) {
                    // `encode` sắp xếp tất định nên thứ tự parse lại khác thứ tự xuất hiện ban đầu;
                    // so theo ánh xạ khoá→giá trị (khoá duy nhất do parse last-wins).
                    Ok(p2) => {
                        let goc: std::collections::BTreeMap<_, _> = pairs.iter().cloned().collect();
                        let lai: std::collections::BTreeMap<_, _> = p2.iter().cloned().collect();
                        let ok = goc == lai;
                        (
                            true,
                            ok,
                            if ok {
                                String::new()
                            } else {
                                format!("goc={pairs:?} lai={p2:?} enc={t:?}")
                            },
                        )
                    }
                    Err(e) => (true, false, format!("parse lại: {e}")),
                },
                Err(e) => (true, false, format!("encode: {e}")),
            },
            Err(_) => (false, true, String::new()),
        }));
        match kq {
            Ok((ok, rt_ok, why)) => {
                if ok {
                    ini_ok += 1;
                }
                if !rt_ok {
                    vi_pham.push(format!("INI roundtrip lỗi ca={tong} why={why} input={s:?}"));
                    break;
                }
            }
            Err(_) => {
                vi_pham.push(format!("INI panic ca={tong} input={s:?}"));
                break;
            }
        }
    }
    let giay = bat_dau.elapsed().as_secs_f64();
    println!(
        "DECODER-FUZZ seed={seed} ca={tong} json_ok={json_ok} toml_ok={toml_ok} ini_ok={ini_ok} vi_pham={} giay={:.2} ca_giay={:.0}",
        vi_pham.len(),
        giay,
        if giay > 0.0 { tong as f64 / giay } else { 0.0 }
    );
    assert!(vi_pham.is_empty(), "vi phạm: {vi_pham:?}");
}
