// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1382 (VD-1007/ADR-039)** — BLAKE3 thuần Rust cho `std/crypto` (hash 32 byte mặc định).
//!
//! Triển khai theo đặc tả BLAKE3 cho chế độ **hash thường** (không keyed, không derive-key):
//! - Khối 64 byte, `CHUNK_LEN = 1024` byte (16 khối/chunk), 7 vòng nén với hoán vị thông điệp
//!   `MSG_PERMUTATION`, hằng số khởi tạo IV của SHA-256 và cờ `CHUNK_START`/`CHUNK_END`/`PARENT`/`ROOT`.
//! - **Đủ cây Merkle**: chunk được băm với bộ đếm `chunk_counter` 64-bit; các CV được gộp theo
//!   cây nhị phân cân bằng (stack CV như `Hasher` tham chiếu: gộp khi số chunk đã hoàn tất chẵn),
//!   nút cha nén `left_cv || right_cv` với cờ `PARENT`; nút gốc thêm cờ `ROOT` ở lần nén cuối.
//! - Hỗ trợ mọi độ dài đầu vào (kể cả rỗng, đúng biên 64/1024 byte); 0 `unsafe`, 0 dependency mới.
//!
//! Giới hạn có chủ ý: chỉ xuất 32 byte mặc định (`OUT_LEN = 32`); chưa mở keyed/derive-key/XOF
//! (không có trong API `crypto.blake3`/`crypto.blake3_bytes`).

const BLOCK_LEN: usize = 64;
const CHUNK_LEN: usize = 1024;

const CHUNK_START: u32 = 1 << 0;
const CHUNK_END: u32 = 1 << 1;
const PARENT: u32 = 1 << 2;
const ROOT: u32 = 1 << 3;
/// **ST-1429** — cờ chế độ `keyed_hash` (khóa 32 byte) theo đặc tả BLAKE3.
const KEYED_HASH: u32 = 1 << 4;

/// IV giống SHA-256 (BLAKE3 dùng nguyên hằng số này cho hash thường).
const IV: [u32; 8] = [
    0x6A09_E667,
    0xBB67_AE85,
    0x3C6E_F372,
    0xA54F_F53A,
    0x510E_527F,
    0x9B05_688C,
    0x1F83_D9AB,
    0x5BE0_CD19,
];

/// Hoán vị 16 từ thông điệp sau mỗi vòng.
const MSG_PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

#[inline]
fn g(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(mx);
    state[d] = (state[d] ^ state[a]).rotate_right(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(12);
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(my);
    state[d] = (state[d] ^ state[a]).rotate_right(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(7);
}

#[inline]
fn round(state: &mut [u32; 16], m: &[u32; 16]) {
    // Cột.
    g(state, 0, 4, 8, 12, m[0], m[1]);
    g(state, 1, 5, 9, 13, m[2], m[3]);
    g(state, 2, 6, 10, 14, m[4], m[5]);
    g(state, 3, 7, 11, 15, m[6], m[7]);
    // Đường chéo.
    g(state, 0, 5, 10, 15, m[8], m[9]);
    g(state, 1, 6, 11, 12, m[10], m[11]);
    g(state, 2, 7, 8, 13, m[12], m[13]);
    g(state, 3, 4, 9, 14, m[14], m[15]);
}

#[inline]
fn permute(m: &mut [u32; 16]) {
    let mut out = [0u32; 16];
    for i in 0..16 {
        out[i] = m[MSG_PERMUTATION[i]];
    }
    *m = out;
}

/// Nén 16 từ (64 byte) với chaining value 8 từ, bộ đếm 64-bit, độ dài khối và cờ.
/// Trả 16 từ sau phép XOR cuối (chỉ 8 từ đầu dùng cho CV/gốc 32 byte).
fn compress(
    cv: &[u32; 8],
    block_words: &[u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    let mut state = [
        cv[0],
        cv[1],
        cv[2],
        cv[3],
        cv[4],
        cv[5],
        cv[6],
        cv[7],
        IV[0],
        IV[1],
        IV[2],
        IV[3],
        counter as u32,
        (counter >> 32) as u32,
        block_len,
        flags,
    ];
    let mut m = *block_words;
    for r in 0..7 {
        round(&mut state, &m);
        if r < 6 {
            permute(&mut m);
        }
    }
    for i in 0..8 {
        state[i] ^= state[i + 8];
        state[i + 8] ^= cv[i];
    }
    state
}

fn first_8_words(words: [u32; 16]) -> [u32; 8] {
    [
        words[0], words[1], words[2], words[3], words[4], words[5], words[6], words[7],
    ]
}

/// Đọc 16 từ little-endian từ khối 64 byte đã được đệm 0.
fn words_from_block(block: &[u8; BLOCK_LEN]) -> [u32; 16] {
    let mut words = [0u32; 16];
    for (i, w) in words.iter_mut().enumerate() {
        let o = i * 4;
        *w = u32::from_le_bytes([block[o], block[o + 1], block[o + 2], block[o + 3]]);
    }
    words
}

/// Đầu ra một nút chưa nén (chunk cuối hoặc nút cha) — đủ để lấy CV hoặc hash gốc.
#[derive(Clone)]
struct Output {
    input_cv: [u32; 8],
    block_words: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
}

impl Output {
    fn chaining_value(&self) -> [u32; 8] {
        first_8_words(compress(
            &self.input_cv,
            &self.block_words,
            self.counter,
            self.block_len,
            self.flags,
        ))
    }

    /// Xuất 32 byte gốc: nén với cờ `ROOT`, bộ đếm khối đầu ra = 0, 8 từ little-endian.
    fn root_hash(&self) -> [u8; 32] {
        let words = compress(
            &self.input_cv,
            &self.block_words,
            0,
            self.block_len,
            self.flags | ROOT,
        );
        let mut out = [0u8; 32];
        for i in 0..8 {
            out[4 * i..4 * i + 4].copy_from_slice(&words[i].to_le_bytes());
        }
        out
    }
}

/// Đầu ra của một chunk (0..=1024 byte) với bộ đếm chunk tương ứng.
fn chunk_output(chunk: &[u8], chunk_counter: u64, cv_init: [u32; 8], mode_flags: u32) -> Output {
    debug_assert!(chunk.len() <= CHUNK_LEN);
    let mut cv = cv_init;
    let mut blocks_compressed = 0usize;
    let mut pos = 0usize;
    // Mọi khối đầy đủ trừ khối cuối (khối cuối có thể đủ 64 byte vẫn chưa nén).
    while chunk.len() - pos > BLOCK_LEN {
        let mut block = [0u8; BLOCK_LEN];
        block.copy_from_slice(&chunk[pos..pos + BLOCK_LEN]);
        let words = words_from_block(&block);
        let flags = mode_flags
            | if blocks_compressed == 0 {
                CHUNK_START
            } else {
                0
            };
        cv = first_8_words(compress(
            &cv,
            &words,
            chunk_counter,
            BLOCK_LEN as u32,
            flags,
        ));
        blocks_compressed += 1;
        pos += BLOCK_LEN;
    }
    let rem = &chunk[pos..];
    let mut block = [0u8; BLOCK_LEN];
    block[..rem.len()].copy_from_slice(rem);
    let mut flags = mode_flags | CHUNK_END;
    if blocks_compressed == 0 {
        flags |= CHUNK_START;
    }
    Output {
        input_cv: cv,
        block_words: words_from_block(&block),
        counter: chunk_counter,
        block_len: rem.len() as u32,
        flags,
    }
}

/// Đầu ra nút cha: `left_cv || right_cv`, cờ `PARENT`, bộ đếm 0, độ dài khối 64.
fn parent_output(
    left_cv: [u32; 8],
    right_cv: [u32; 8],
    cv_init: [u32; 8],
    mode_flags: u32,
) -> Output {
    let mut block_words = [0u32; 16];
    block_words[..8].copy_from_slice(&left_cv);
    block_words[8..].copy_from_slice(&right_cv);
    Output {
        input_cv: cv_init,
        block_words,
        counter: 0,
        block_len: BLOCK_LEN as u32,
        flags: mode_flags | PARENT,
    }
}

/// BLAKE3 32 byte cho một chế độ (`keyed = Some` ⇒ keyed_hash với khóa 32 byte).
fn blake3_chung(bytes: &[u8], keyed: Option<[u32; 8]>) -> [u8; 32] {
    let (cv_init, mode_flags) = match keyed {
        Some(k) => (k, KEYED_HASH),
        None => (IV, 0),
    };
    if bytes.is_empty() {
        return chunk_output(&[], 0, cv_init, mode_flags).root_hash();
    }
    let total_chunks = bytes.len().div_ceil(CHUNK_LEN);
    let mut cv_stack: Vec<[u32; 8]> = Vec::new();
    for (i, chunk) in bytes.chunks(CHUNK_LEN).enumerate() {
        if i + 1 == total_chunks {
            let mut output = chunk_output(chunk, i as u64, cv_init, mode_flags);
            while let Some(left) = cv_stack.pop() {
                output = parent_output(left, output.chaining_value(), cv_init, mode_flags);
            }
            return output.root_hash();
        }
        let mut new_cv = chunk_output(chunk, i as u64, cv_init, mode_flags).chaining_value();
        let mut total_chunks_done = (i + 1) as u64;
        while total_chunks_done & 1 == 0 {
            let left = cv_stack.pop().expect("stack CV có nút trái để gộp");
            new_cv = parent_output(left, new_cv, cv_init, mode_flags).chaining_value();
            total_chunks_done >>= 1;
        }
        cv_stack.push(new_cv);
    }
    unreachable!("bytes không rỗng luôn có chunk cuối")
}

/// BLAKE3 hash 32 byte mặc định (không keyed, không derive context).
pub(crate) fn blake3(bytes: &[u8]) -> [u8; 32] {
    blake3_chung(bytes, None)
}

/// Từ khóa 32 byte little-endian thành 8 từ khóa BLAKE3.
fn tu_khoa_words(key: &[u8; 32]) -> [u32; 8] {
    let mut w = [0u32; 8];
    for (i, x) in w.iter_mut().enumerate() {
        *x = u32::from_le_bytes([key[4 * i], key[4 * i + 1], key[4 * i + 2], key[4 * i + 3]]);
    }
    w
}

/// **ST-1429** — BLAKE3 `keyed_hash` 32 byte với khóa đúng 32 byte.
pub(crate) fn blake3_keyed(key: &[u8; 32], bytes: &[u8]) -> [u8; 32] {
    blake3_chung(bytes, Some(tu_khoa_words(key)))
}

fn hex_digest(digest: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut buf = [0u8; 64];
    for (i, &b) in digest.iter().enumerate() {
        buf[2 * i] = HEX[(b >> 4) as usize];
        buf[2 * i + 1] = HEX[(b & 0x0f) as usize];
    }
    std::str::from_utf8(&buf)
        .expect("hex ASCII luôn là UTF-8 hợp lệ")
        .to_string()
}

/// Helper hex thường 64 ký tự cho [`blake3`].
pub(crate) fn blake3_hex(bytes: &[u8]) -> String {
    hex_digest(&blake3(bytes))
}

/// Helper hex thường 64 ký tự cho [`blake3_keyed`].
pub(crate) fn blake3_keyed_hex(key: &[u8; 32], bytes: &[u8]) -> String {
    hex_digest(&blake3_keyed(key, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_rong_va_abc() {
        assert_eq!(
            blake3_hex(b""),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
        assert_eq!(
            blake3_hex(b"abc"),
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
    }

    #[test]
    fn vector_hello_world() {
        assert_eq!(
            blake3_hex(b"hello world"),
            "d74981efa70a0c880b8d8c1985d075dbcbf679b99a5f9914e5aaf96b831a9e24"
        );
    }

    /// Vector chính thức `test_vectors.json` (input `i % 251`) cùng kết quả đối chiếu bằng
    /// `cksum -a blake3` (uutils coreutils, BLAKE3 gốc): biên khối 64, biên chunk 1024 và cây
    /// Merkle nhiều chunk 1025/2048/3072/4096/8192/10240 byte.
    #[test]
    fn vector_chinh_thuc_theo_do_dai() {
        let mau = |n: usize| -> Vec<u8> { (0..n).map(|i| (i % 251) as u8).collect() };
        let vectors: &[(usize, &str)] = &[
            (
                1,
                "2d3adedff11b61f14c886e35afa036736dcd87a74d27b5c1510225d0f592e213",
            ),
            (
                2,
                "7b7015bb92cf0b318037702a6cdd81dee41224f734684c2c122cd6359cb1ee63",
            ),
            (
                3,
                "e1be4d7a8ab5560aa4199eea339849ba8e293d55ca0a81006726d184519e647f",
            ),
            (
                63,
                "e9bc37a594daad83be9470df7f7b3798297c3d834ce80ba85d6e207627b7db7b",
            ),
            (
                64,
                "4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98",
            ),
            (
                65,
                "de1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee",
            ),
            (
                1023,
                "10108970eeda3eb932baac1428c7a2163b0e924c9a9e25b35bba72b28f70bd11",
            ),
            (
                1024,
                "42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7",
            ),
            (
                1025,
                "d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444",
            ),
            (
                2047,
                "58830fbf51a4423c573b164471690570e544cfe793bead46225664796b4b1467",
            ),
            (
                2048,
                "e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a",
            ),
            (
                2049,
                "5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030",
            ),
            (
                3072,
                "b98cb0ff3623be03326b373de6b9095218513e64f1ee2edd2525c7ad1e5cffd2",
            ),
            (
                3073,
                "7124b49501012f81cc7f11ca069ec9226cecb8a2c850cfe644e327d22d3e1cd3",
            ),
            (
                4096,
                "015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969",
            ),
            (
                8192,
                "aae792484c8efe4f19e2ca7d371d8c467ffb10748d8a5a1ae579948f718a2a63",
            ),
            (
                10240,
                "dccc225642830d32489c56d1e65478fb790324dc9ebbcc0de9aaa64944e6fe7e",
            ),
        ];
        for &(n, mong_doi) in vectors {
            assert_eq!(blake3_hex(&mau(n)), mong_doi, "lệch vector n={n}");
        }
    }

    #[test]
    fn vector_quick_brown_fox() {
        assert_eq!(
            blake3_hex(b"The quick brown fox jumps over the lazy dog"),
            "2f1514181aadccd913abd94cfa592701a5686ab23f8df1dff1b74710febc6d4a"
        );
    }

    /// **ST-1429** — vector `keyed_hash` chính thức từ `test_vectors.json` (khóa ASCII 32 byte
    /// `whats the Elvish word for friend`), lấy 32 byte đầu (64 hex).
    #[test]
    fn vector_keyed_hash_chinh_thuc() {
        let key: [u8; 32] = *b"whats the Elvish word for friend";
        let mau = |n: usize| -> Vec<u8> { (0..n).map(|i| (i % 251) as u8).collect() };
        let vectors: &[(usize, &str)] = &[
            (
                0,
                "92b2b75604ed3c761f9d6f62392c8a9227ad0ea3f09573e783f1498a4ed60d26",
            ),
            (
                1,
                "6d7878dfff2f485635d39013278ae14f1454b8c0a3a2d34bc1ab38228a80c95b",
            ),
            (
                64,
                "ba8ced36f327700d213f120b1a207a3b8c04330528586f414d09f2f7d9ccb7e6",
            ),
            (
                1024,
                "75c46f6f3d9eb4f55ecaaee480db732e6c2105546f1e675003687c31719c7ba4",
            ),
            (
                1025,
                "357dc55de0c7e382c900fd6e320acc04146be01db6a8ce7210b7189bd664ea69",
            ),
            (
                2048,
                "879cf1fa2ea0e79126cb1063617a05b6ad9d0b696d0d757cf053439f60a99dd1",
            ),
            (
                4096,
                "befc660aea2f1718884cd8deb9902811d332f4fc4a38cf7c7300d597a081bfc0",
            ),
            (
                102400,
                "1c35d1a5811083fd7119f5d5d1ba027b4d01c0c6c49fb6ff2cf75393ea5db4a7",
            ),
        ];
        for &(n, mong_doi) in vectors {
            assert_eq!(
                blake3_keyed_hex(&key, &mau(n)),
                mong_doi,
                "lệch keyed vector n={n}"
            );
        }
        // Khóa khác ⇒ hash khác vector (khóa thực sự ảnh hưởng).
        let key2 = [0u8; 32];
        assert_ne!(
            blake3_keyed_hex(&key2, b"abc"),
            blake3_keyed_hex(&key, b"abc")
        );
    }

    #[test]
    fn hex_do_dai_va_ky_tu_hop_le() {
        for n in [
            0, 63, 64, 65, 1023, 1024, 1025, 2048, 2049, 3072, 4096, 8192, 10240,
        ] {
            let h = blake3_hex(&vec![0xabu8; n]);
            assert_eq!(h.len(), 64, "n={n}");
            assert!(h.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')));
        }
    }
}
