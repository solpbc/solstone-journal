// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Deterministic, zero-dependency RFC 1951 DEFLATE compressor and companion
//! Inflate decoder for embedded Rust i18n catalogs.

use crate::fault::Fault;

pub(crate) const DEFLATE_MAX_DECOMPRESSED_BYTES: usize = 64 * 1024 * 1024;

const MAX_DIST: usize = 32_768;
const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;
const HASH_BITS: usize = 15;
const HASH_SIZE: usize = 1 << HASH_BITS;
const HASH_MASK: usize = HASH_SIZE - 1;
const WINDOW_MASK: usize = MAX_DIST - 1;
const MAX_CHAIN: usize = 32;
const GOOD_MATCH: usize = 8;
const NICE_MATCH: usize = 64;
const BLOCK_MAX_TOKENS: usize = 32_768;

const LEN_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEN_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
const CL_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

#[derive(Clone, Copy)]
enum Token {
    Lit(u8),
    Match { len: u16, dist: u16 },
}

struct BitWriter {
    out: Vec<u8>,
    buf: u64,
    bits: u32,
}

impl BitWriter {
    fn new(cap: usize) -> Self {
        Self {
            out: Vec::with_capacity(cap),
            buf: 0,
            bits: 0,
        }
    }

    #[inline]
    fn write_bits(&mut self, val: u32, count: u32) {
        self.buf |= (val as u64) << self.bits;
        self.bits += count;
        while self.bits >= 8 {
            self.out.push((self.buf & 0xff) as u8);
            self.buf >>= 8;
            self.bits -= 8;
        }
    }

    fn align_to_byte(&mut self) {
        if self.bits > 0 {
            self.out.push((self.buf & 0xff) as u8);
            self.buf = 0;
            self.bits = 0;
        }
    }

    fn write_bytes_aligned(&mut self, bytes: &[u8]) {
        self.align_to_byte();
        self.out.extend_from_slice(bytes);
    }

    fn finish(mut self) -> Vec<u8> {
        self.align_to_byte();
        self.out
    }
}

#[inline]
fn reverse_bits(mut code: u16, len: u8) -> u16 {
    let mut rev = 0u16;
    for _ in 0..len {
        rev = (rev << 1) | (code & 1);
        code >>= 1;
    }
    rev
}

fn canonical_codes(lengths: &[u8]) -> Vec<u16> {
    let mut bl_count = [0u16; 16];
    for &l in lengths {
        if l > 0 {
            bl_count[l as usize] += 1;
        }
    }
    let mut next_code = [0u16; 16];
    let mut code = 0u16;
    for bits in 1..=15 {
        code = (code + bl_count[bits - 1]) << 1;
        next_code[bits] = code;
    }
    let mut codes = vec![0u16; lengths.len()];
    for (sym, &len) in lengths.iter().enumerate() {
        if len > 0 {
            let c = next_code[len as usize];
            next_code[len as usize] += 1;
            codes[sym] = reverse_bits(c, len);
        }
    }
    codes
}

/// Optimal deterministic length-limited Huffman code lengths via package-merge.
pub(crate) fn limited_huffman_lengths(freqs: &[u64], max_bits: usize) -> Vec<u8> {
    let mut active: Vec<(u64, usize)> = freqs
        .iter()
        .enumerate()
        .filter_map(|(sym, &f)| (f > 0).then_some((f, sym)))
        .collect();
    let mut lengths = vec![0u8; freqs.len()];
    if active.is_empty() {
        return lengths;
    }
    if active.len() == 1 {
        lengths[active[0].1] = 1;
        return lengths;
    }
    active.sort_by_key(|&(f, sym)| (f, sym));
    let n = active.len();

    let mut prev_packages: Vec<(u64, Vec<u16>)> = Vec::new();
    for _ in 0..(max_bits - 1) {
        let merged = merge_singletons_and_packages(&active, &prev_packages);
        let mut next_packages = Vec::with_capacity(merged.len() / 2);
        let mut idx = 0;
        while idx + 1 < merged.len() {
            let (w0, ref l0) = merged[idx];
            let (w1, ref l1) = merged[idx + 1];
            let mut combined = Vec::with_capacity(l0.len() + l1.len());
            combined.extend_from_slice(l0);
            combined.extend_from_slice(l1);
            next_packages.push((w0.saturating_add(w1), combined));
            idx += 2;
        }
        prev_packages = next_packages;
    }

    let final_merged = merge_singletons_and_packages(&active, &prev_packages);
    let take_count = 2 * n - 2;
    let mut counts = vec![0u8; n];
    for (_, leaves) in final_merged.into_iter().take(take_count) {
        for active_idx in leaves {
            counts[active_idx as usize] += 1;
        }
    }
    for (active_idx, &(_, sym)) in active.iter().enumerate() {
        lengths[sym] = counts[active_idx];
    }
    lengths
}

fn merge_singletons_and_packages(
    active: &[(u64, usize)],
    packages: &[(u64, Vec<u16>)],
) -> Vec<(u64, Vec<u16>)> {
    let mut merged = Vec::with_capacity(active.len() + packages.len());
    let mut a = 0usize;
    let mut p = 0usize;
    while a < active.len() && p < packages.len() {
        if active[a].0 <= packages[p].0 {
            merged.push((active[a].0, vec![a as u16]));
            a += 1;
        } else {
            merged.push(packages[p].clone());
            p += 1;
        }
    }
    while a < active.len() {
        merged.push((active[a].0, vec![a as u16]));
        a += 1;
    }
    while p < packages.len() {
        merged.push(packages[p].clone());
        p += 1;
    }
    merged
}

#[inline]
fn length_to_code(len: u16) -> (usize, u32, u32) {
    if len == 258 {
        return (285, 0, 0);
    }
    let mut idx = 0usize;
    while idx + 1 < 28 && len >= LEN_BASE[idx + 1] {
        idx += 1;
    }
    let extra_bits = LEN_EXTRA[idx] as u32;
    let extra_val = (len - LEN_BASE[idx]) as u32;
    (257 + idx, extra_val, extra_bits)
}

#[inline]
fn dist_to_code(dist: u16) -> (usize, u32, u32) {
    let mut lo = 0usize;
    let mut hi = 29usize;
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if DIST_BASE[mid] <= dist {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    (lo, (dist - DIST_BASE[lo]) as u32, DIST_EXTRA[lo] as u32)
}

fn fixed_lengths() -> ([u8; 288], [u8; 30]) {
    let mut ll = [0u8; 288];
    for item in &mut ll[0..144] {
        *item = 8;
    }
    for item in &mut ll[144..256] {
        *item = 9;
    }
    for item in &mut ll[256..280] {
        *item = 7;
    }
    for item in &mut ll[280..288] {
        *item = 8;
    }
    let dist = [5u8; 30];
    (ll, dist)
}

fn rle_code_lengths(lens: &[u8]) -> Vec<(u8, u32, u32)> {
    let mut ops = Vec::with_capacity(lens.len());
    let mut i = 0usize;
    while i < lens.len() {
        let cur = lens[i];
        let mut run = 1usize;
        while i + run < lens.len() && lens[i + run] == cur {
            run += 1;
        }
        if cur == 0 {
            while run >= 11 {
                let take = run.min(138);
                ops.push((18, (take - 11) as u32, 7));
                run -= take;
            }
            while run >= 3 {
                let take = run.min(10);
                ops.push((17, (take - 3) as u32, 3));
                run -= take;
            }
            for _ in 0..run {
                ops.push((0, 0, 0));
            }
        } else {
            ops.push((cur, 0, 0));
            run -= 1;
            while run >= 3 {
                let take = run.min(6);
                ops.push((16, (take - 3) as u32, 2));
                run -= take;
            }
            for _ in 0..run {
                ops.push((cur, 0, 0));
            }
        }
        i += lens[i..].iter().take_while(|&&v| v == cur).count();
    }
    ops
}

struct FixedTables {
    ll_len: [u8; 288],
    ll_code: Vec<u16>,
    dist_len: [u8; 30],
    dist_code: Vec<u16>,
}

fn write_block(
    bw: &mut BitWriter,
    raw: &[u8],
    tokens: &[Token],
    is_final: bool,
    fixed: &FixedTables,
) {
    let mut ll_freqs = [0u64; 286];
    let mut dist_freqs = [0u64; 30];
    ll_freqs[256] = 1; // EOB
    let mut fixed_bits = 3u64 + fixed.ll_len[256] as u64;
    for &tok in tokens {
        match tok {
            Token::Lit(b) => {
                ll_freqs[b as usize] += 1;
                fixed_bits += fixed.ll_len[b as usize] as u64;
            }
            Token::Match { len, dist } => {
                let (lc, _, le) = length_to_code(len);
                let (dc, _, de) = dist_to_code(dist);
                ll_freqs[lc] += 1;
                dist_freqs[dc] += 1;
                fixed_bits +=
                    fixed.ll_len[lc] as u64 + le as u64 + fixed.dist_len[dc] as u64 + de as u64;
            }
        }
    }

    // Stored block cost (including up to 7 alignment bits + 4-byte LEN/NLEN per 65535 chunk).
    let pad_bits = (8 - ((bw.bits + 3) % 8)) % 8;
    let stored_chunks = raw.len().div_ceil(65_535).max(1);
    let stored_bits = if stored_chunks == 1 {
        3 + pad_bits as u64 + 32 + (raw.len() as u64) * 8
    } else {
        u64::MAX
    };

    // Dynamic Huffman tables.
    let ll_lens = limited_huffman_lengths(&ll_freqs, 15);
    let dist_lens = limited_huffman_lengths(&dist_freqs, 15);
    let mut hlit = 286usize;
    while hlit > 257 && ll_lens[hlit - 1] == 0 {
        hlit -= 1;
    }
    let mut hdist = 30usize;
    while hdist > 1 && dist_lens[hdist - 1] == 0 {
        hdist -= 1;
    }
    let mut combined_lens = Vec::with_capacity(hlit + hdist);
    combined_lens.extend_from_slice(&ll_lens[..hlit]);
    combined_lens.extend_from_slice(&dist_lens[..hdist]);
    let cl_ops = rle_code_lengths(&combined_lens);
    let mut cl_freqs = [0u64; 19];
    for &(sym, _, _) in &cl_ops {
        cl_freqs[sym as usize] += 1;
    }
    let cl_lens = limited_huffman_lengths(&cl_freqs, 7);
    let mut hclen = 19usize;
    while hclen > 4 && cl_lens[CL_ORDER[hclen - 1]] == 0 {
        hclen -= 1;
    }

    let mut dyn_bits = 3u64 + 5 + 5 + 4 + (hclen as u64) * 3;
    for &(sym, _, extra_bits) in &cl_ops {
        dyn_bits += cl_lens[sym as usize] as u64 + extra_bits as u64;
    }
    dyn_bits += ll_lens[256] as u64;
    for &tok in tokens {
        match tok {
            Token::Lit(b) => dyn_bits += ll_lens[b as usize] as u64,
            Token::Match { len, dist } => {
                let (lc, _, le) = length_to_code(len);
                let (dc, _, de) = dist_to_code(dist);
                dyn_bits += ll_lens[lc] as u64 + le as u64 + dist_lens[dc] as u64 + de as u64;
            }
        }
    }

    let bfinal = u32::from(is_final);
    if stored_bits <= fixed_bits && stored_bits <= dyn_bits {
        bw.write_bits(bfinal, 1);
        bw.write_bits(0, 2);
        bw.align_to_byte();
        let len_u16 = raw.len() as u16;
        let nlen_u16 = !len_u16;
        bw.write_bytes_aligned(&len_u16.to_le_bytes());
        bw.write_bytes_aligned(&nlen_u16.to_le_bytes());
        bw.write_bytes_aligned(raw);
    } else if fixed_bits <= dyn_bits {
        bw.write_bits(bfinal, 1);
        bw.write_bits(1, 2);
        write_tokens(
            bw,
            tokens,
            &fixed.ll_len,
            &fixed.ll_code,
            &fixed.dist_len,
            &fixed.dist_code,
        );
    } else {
        let cl_codes = canonical_codes(&cl_lens);
        let ll_codes = canonical_codes(&ll_lens);
        let dist_codes = canonical_codes(&dist_lens);
        bw.write_bits(bfinal, 1);
        bw.write_bits(2, 2);
        bw.write_bits((hlit - 257) as u32, 5);
        bw.write_bits((hdist - 1) as u32, 5);
        bw.write_bits((hclen - 4) as u32, 4);
        for &sym in &CL_ORDER[..hclen] {
            bw.write_bits(cl_lens[sym] as u32, 3);
        }
        for &(sym, extra_val, extra_bits) in &cl_ops {
            bw.write_bits(cl_codes[sym as usize] as u32, cl_lens[sym as usize] as u32);
            if extra_bits > 0 {
                bw.write_bits(extra_val, extra_bits);
            }
        }
        write_tokens(bw, tokens, &ll_lens, &ll_codes, &dist_lens, &dist_codes);
    }
}

fn write_tokens(
    bw: &mut BitWriter,
    tokens: &[Token],
    ll_lens: &[u8],
    ll_codes: &[u16],
    dist_lens: &[u8],
    dist_codes: &[u16],
) {
    for &tok in tokens {
        match tok {
            Token::Lit(b) => {
                bw.write_bits(ll_codes[b as usize] as u32, ll_lens[b as usize] as u32);
            }
            Token::Match { len, dist } => {
                let (lc, lv, le) = length_to_code(len);
                bw.write_bits(ll_codes[lc] as u32, ll_lens[lc] as u32);
                if le > 0 {
                    bw.write_bits(lv, le);
                }
                let (dc, dv, de) = dist_to_code(dist);
                bw.write_bits(dist_codes[dc] as u32, dist_lens[dc] as u32);
                if de > 0 {
                    bw.write_bits(dv, de);
                }
            }
        }
    }
    bw.write_bits(ll_codes[256] as u32, ll_lens[256] as u32);
}

#[inline]
fn hash3(input: &[u8], pos: usize) -> usize {
    let v = (input[pos] as usize)
        | ((input[pos + 1] as usize) << 8)
        | ((input[pos + 2] as usize) << 16);
    ((v.wrapping_mul(0x1e35_a7bd)) >> (32 - HASH_BITS)) & HASH_MASK
}

#[inline]
fn insert_hash(input: &[u8], pos: usize, head: &mut [u32], prev: &mut [u32]) -> u32 {
    let h = hash3(input, pos);
    let old = head[h];
    prev[pos & WINDOW_MASK] = old;
    head[h] = pos as u32;
    old
}

fn find_best_match(
    input: &[u8],
    pos: usize,
    mut cand: u32,
    prev: &[u32],
    prev_len: usize,
) -> Option<(u16, u16)> {
    let max_len = (input.len() - pos).min(MAX_MATCH);
    if max_len < MIN_MATCH {
        return None;
    }
    let mut best_len = prev_len.max(MIN_MATCH - 1);
    let mut best_dist = 0usize;
    let chain_limit = if prev_len >= GOOD_MATCH {
        MAX_CHAIN / 4
    } else {
        MAX_CHAIN
    };
    let mut steps = 0usize;
    while cand != u32::MAX && steps < chain_limit {
        let cpos = cand as usize;
        let dist = pos - cpos;
        if dist == 0 || dist > MAX_DIST {
            break;
        }
        if best_len < max_len
            && input[cpos + best_len] == input[pos + best_len]
            && input[cpos] == input[pos]
            && input[cpos + 1] == input[pos + 1]
            && input[cpos + 2] == input[pos + 2]
        {
            let mut mlen = MIN_MATCH;
            while mlen < max_len && input[cpos + mlen] == input[pos + mlen] {
                mlen += 1;
            }
            if mlen > best_len {
                best_len = mlen;
                best_dist = dist;
                if best_len >= NICE_MATCH || best_len == max_len {
                    break;
                }
            }
        }
        let next = prev[cpos & WINDOW_MASK];
        if next >= cand {
            break;
        }
        cand = next;
        steps += 1;
    }
    if best_dist > 0 {
        Some((best_len as u16, best_dist as u16))
    } else {
        None
    }
}

/// Deterministic, zero-dependency RFC 1951 raw DEFLATE compressor.
pub(crate) fn compress_deflate(input: &[u8]) -> Result<Vec<u8>, Fault> {
    if input.len() > DEFLATE_MAX_DECOMPRESSED_BYTES {
        return Err(Fault::catalog("io-error"));
    }
    let (fixed_ll_len, fixed_dist_len) = fixed_lengths();
    let fixed = FixedTables {
        ll_code: canonical_codes(&fixed_ll_len),
        dist_code: canonical_codes(&fixed_dist_len),
        ll_len: fixed_ll_len,
        dist_len: fixed_dist_len,
    };
    let mut bw = BitWriter::new(input.len() / 4 + 16);

    if input.is_empty() {
        write_block(&mut bw, b"", &[], true, &fixed);
        return Ok(bw.finish());
    }

    let mut head = vec![u32::MAX; HASH_SIZE];
    let mut prev = vec![u32::MAX; MAX_DIST];
    let mut tokens: Vec<Token> = Vec::with_capacity(BLOCK_MAX_TOKENS);
    let mut block_start = 0usize;
    let mut pos = 0usize;

    while pos < input.len() {
        if pos + MIN_MATCH <= input.len() {
            let cand = insert_hash(input, pos, &mut head, &mut prev);
            if let Some((mut mlen, mut mdist)) = find_best_match(input, pos, cand, &prev, 0) {
                // Lazy match: check if pos + 1 yields a strictly better match.
                if (mlen as usize) < NICE_MATCH && pos + 1 + MIN_MATCH <= input.len() {
                    let next_cand = insert_hash(input, pos + 1, &mut head, &mut prev);
                    if let Some((nlen, ndist)) =
                        find_best_match(input, pos + 1, next_cand, &prev, mlen as usize)
                    {
                        tokens.push(Token::Lit(input[pos]));
                        pos += 1;
                        mlen = nlen;
                        mdist = ndist;
                        // pos has already been inserted into the hash chain.
                        tokens.push(Token::Match {
                            len: mlen,
                            dist: mdist,
                        });
                        let end = pos + mlen as usize;
                        for p in (pos + 1)..end {
                            if p + MIN_MATCH <= input.len() {
                                insert_hash(input, p, &mut head, &mut prev);
                            }
                        }
                        pos = end;
                        if tokens.len() >= BLOCK_MAX_TOKENS && pos < input.len() {
                            write_block(&mut bw, &input[block_start..pos], &tokens, false, &fixed);
                            tokens.clear();
                            block_start = pos;
                        }
                        continue;
                    }
                    // Lazy match did not beat current match; pos + 1 is already hashed.
                    tokens.push(Token::Match {
                        len: mlen,
                        dist: mdist,
                    });
                    let end = pos + mlen as usize;
                    for p in (pos + 2)..end {
                        if p + MIN_MATCH <= input.len() {
                            insert_hash(input, p, &mut head, &mut prev);
                        }
                    }
                    pos = end;
                } else {
                    tokens.push(Token::Match {
                        len: mlen,
                        dist: mdist,
                    });
                    let end = pos + mlen as usize;
                    for p in (pos + 1)..end {
                        if p + MIN_MATCH <= input.len() {
                            insert_hash(input, p, &mut head, &mut prev);
                        }
                    }
                    pos = end;
                }
            } else {
                tokens.push(Token::Lit(input[pos]));
                pos += 1;
            }
        } else {
            tokens.push(Token::Lit(input[pos]));
            pos += 1;
        }

        if tokens.len() >= BLOCK_MAX_TOKENS && pos < input.len() {
            write_block(&mut bw, &input[block_start..pos], &tokens, false, &fixed);
            tokens.clear();
            block_start = pos;
        }
    }

    write_block(&mut bw, &input[block_start..pos], &tokens, true, &fixed);
    Ok(bw.finish())
}

/// Companion RFC 1951 Inflate decoder matching `EMITTED_INFLATE_FN` in generated `api.rs`.
pub(crate) fn decompress_deflate(input: &[u8]) -> Result<Vec<u8>, ()> {
    inflate_raw_bytes(input)
}

fn inflate_raw_bytes(input: &[u8]) -> Result<Vec<u8>, ()> {
    const MAX_OUT: usize = DEFLATE_MAX_DECOMPRESSED_BYTES;
    const LUT_BITS: u32 = 9;
    const LUT_SIZE: usize = 1 << LUT_BITS;
    const LUT_MASK: u32 = (LUT_SIZE as u32) - 1;
    const LEN_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    const CL_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    struct BitReader<'a> {
        data: &'a [u8],
        pos: usize,
        buf: u64,
        bits: u32,
    }
    impl<'a> BitReader<'a> {
        #[inline]
        fn ensure(&mut self, n: u32) -> bool {
            while self.bits < n && self.pos < self.data.len() {
                self.buf |= (self.data[self.pos] as u64) << self.bits;
                self.pos += 1;
                self.bits += 8;
            }
            self.bits >= n
        }
        #[inline]
        fn read_bits(&mut self, n: u32) -> Result<u32, ()> {
            if n == 0 {
                return Ok(0);
            }
            if !self.ensure(n) {
                return Err(());
            }
            let val = (self.buf as u32) & ((1u32 << n) - 1);
            self.buf >>= n;
            self.bits -= n;
            Ok(val)
        }
        fn align_to_byte(&mut self) {
            let drop = self.bits & 7;
            self.buf >>= drop;
            self.bits -= drop;
        }
        fn read_aligned_u16(&mut self) -> Result<u16, ()> {
            let lo = self.read_bits(8)? as u16;
            let hi = self.read_bits(8)? as u16;
            Ok(lo | (hi << 8))
        }
        fn read_aligned_slice(&mut self, len: usize) -> Result<&'a [u8], ()> {
            self.align_to_byte();
            let buffered_bytes = (self.bits / 8) as usize;
            self.pos -= buffered_bytes;
            self.buf = 0;
            self.bits = 0;
            let end = self.pos.checked_add(len).ok_or(())?;
            if end > self.data.len() {
                return Err(());
            }
            let slice = &self.data[self.pos..end];
            self.pos = end;
            Ok(slice)
        }
        fn has_trailing_bytes(&self) -> bool {
            let remaining_whole_bytes = (self.data.len() - self.pos) + (self.bits / 8) as usize;
            remaining_whole_bytes > 0
        }
    }

    struct HuffTree {
        counts: [u16; 16],
        symbols: Vec<u16>,
        lut: Vec<u32>, // Heap-allocated 512-entry primary LUT: (len << 16) | sym
        empty: bool,
    }
    impl HuffTree {
        fn build(lengths: &[u8], allow_empty: bool, allow_single_len1: bool) -> Result<Self, ()> {
            let mut counts = [0u16; 16];
            let mut used = 0usize;
            for &l in lengths {
                if l > 15 {
                    return Err(());
                }
                if l > 0 {
                    counts[l as usize] += 1;
                    used += 1;
                }
            }
            if used == 0 {
                return if allow_empty {
                    Ok(Self {
                        counts,
                        symbols: Vec::new(),
                        lut: Vec::new(),
                        empty: true,
                    })
                } else {
                    Err(())
                };
            }
            let mut left = 1i32;
            for &c in &counts[1..=15] {
                left = (left << 1) - (c as i32);
                if left < 0 {
                    return Err(());
                }
            }
            if left > 0 && !(allow_single_len1 && used == 1 && counts[1] == 1) {
                return Err(());
            }
            let mut offsets = [0usize; 16];
            let mut sum = 0usize;
            for bits in 1..=15 {
                offsets[bits] = sum;
                sum += counts[bits] as usize;
            }
            let mut symbols = vec![0u16; sum];
            let mut cursor = offsets;
            for (sym, &l) in lengths.iter().enumerate() {
                if l > 0 {
                    symbols[cursor[l as usize]] = sym as u16;
                    cursor[l as usize] += 1;
                }
            }
            let mut lut = vec![0u32; LUT_SIZE];
            let mut code = 0u32;
            let mut sym_idx = 0usize;
            for (bits, &count) in counts
                .iter()
                .enumerate()
                .take(LUT_BITS as usize + 1)
                .skip(1)
            {
                let c = count as usize;
                for _ in 0..c {
                    let sym = symbols[sym_idx] as u32;
                    sym_idx += 1;
                    let mut rev = 0u32;
                    let mut tmp = code;
                    for _ in 0..bits {
                        rev = (rev << 1) | (tmp & 1);
                        tmp >>= 1;
                    }
                    let step = 1usize << bits;
                    let entry = ((bits as u32) << 16) | sym;
                    let mut fill = rev as usize;
                    while fill < LUT_SIZE {
                        lut[fill] = entry;
                        fill += step;
                    }
                    code += 1;
                }
                code <<= 1;
            }
            Ok(Self {
                counts,
                symbols,
                lut,
                empty: false,
            })
        }

        #[inline]
        fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, ()> {
            if self.empty {
                return Err(());
            }
            if br.bits < LUT_BITS {
                br.ensure(LUT_BITS);
            }
            if br.bits > 0 {
                let entry = self.lut[(br.buf as u32 & LUT_MASK) as usize];
                let len = entry >> 16;
                if len > 0 && len <= br.bits {
                    br.buf >>= len;
                    br.bits -= len;
                    return Ok((entry & 0xffff) as u16);
                }
            }
            let mut code = 0i32;
            let mut first = 0i32;
            let mut index = 0usize;
            for bits in 1..=15 {
                code |= br.read_bits(1)? as i32;
                let count = self.counts[bits] as i32;
                if code - count < first {
                    return Ok(self.symbols[index + (code - first) as usize]);
                }
                index += count as usize;
                first = (first + count) << 1;
                code <<= 1;
            }
            Err(())
        }
    }

    let mut br = BitReader {
        data: input,
        pos: 0,
        buf: 0,
        bits: 0,
    };
    let mut out = Vec::new();
    let mut fixed_trees: Option<(HuffTree, HuffTree)> = None;

    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => {
                br.align_to_byte();
                let len = br.read_aligned_u16()? as usize;
                let nlen = br.read_aligned_u16()?;
                if (len as u16) != !nlen {
                    return Err(());
                }
                if out.len().checked_add(len).is_none_or(|n| n > MAX_OUT) {
                    return Err(());
                }
                let raw = br.read_aligned_slice(len)?;
                out.extend_from_slice(raw);
            }
            1 | 2 => {
                let dyn_trees;
                let (ll_tree, dist_tree) = if btype == 1 {
                    let (ll, dist) = fixed_trees.get_or_insert_with(|| {
                        let mut ll_lens = [0u8; 288];
                        ll_lens[0..144].fill(8);
                        ll_lens[144..256].fill(9);
                        ll_lens[256..280].fill(7);
                        ll_lens[280..288].fill(8);
                        let dist_lens = [5u8; 32];
                        (
                            HuffTree::build(&ll_lens, false, false).expect("fixed ll"),
                            HuffTree::build(&dist_lens, false, false).expect("fixed dist"),
                        )
                    });
                    (&*ll, &*dist)
                } else {
                    let hlit = br.read_bits(5)? as usize + 257;
                    let hdist = br.read_bits(5)? as usize + 1;
                    let hclen = br.read_bits(4)? as usize + 4;
                    if hlit > 286 || hdist > 30 {
                        return Err(());
                    }
                    let mut cl_lens = [0u8; 19];
                    for &sym in &CL_ORDER[..hclen] {
                        cl_lens[sym] = br.read_bits(3)? as u8;
                    }
                    let cl_tree = HuffTree::build(&cl_lens, false, true)?;
                    let total = hlit + hdist;
                    let mut all_lens = Vec::with_capacity(total);
                    while all_lens.len() < total {
                        let sym = cl_tree.decode(&mut br)?;
                        match sym {
                            0..=15 => all_lens.push(sym as u8),
                            16 => {
                                let &prev = all_lens.last().ok_or(())?;
                                let rep = br.read_bits(2)? as usize + 3;
                                if all_lens.len() + rep > total {
                                    return Err(());
                                }
                                all_lens.resize(all_lens.len() + rep, prev);
                            }
                            17 => {
                                let rep = br.read_bits(3)? as usize + 3;
                                if all_lens.len() + rep > total {
                                    return Err(());
                                }
                                all_lens.resize(all_lens.len() + rep, 0);
                            }
                            18 => {
                                let rep = br.read_bits(7)? as usize + 11;
                                if all_lens.len() + rep > total {
                                    return Err(());
                                }
                                all_lens.resize(all_lens.len() + rep, 0);
                            }
                            _ => return Err(()),
                        }
                    }
                    if all_lens.get(256).copied().unwrap_or(0) == 0 {
                        return Err(());
                    }
                    let ll = HuffTree::build(&all_lens[..hlit], false, true)?;
                    let dist = HuffTree::build(&all_lens[hlit..], true, true)?;
                    dyn_trees = (ll, dist);
                    (&dyn_trees.0, &dyn_trees.1)
                };

                loop {
                    let sym = ll_tree.decode(&mut br)?;
                    match sym {
                        0..=255 => {
                            if out.len() >= MAX_OUT {
                                return Err(());
                            }
                            out.push(sym as u8);
                        }
                        256 => break,
                        257..=285 => {
                            let lidx = (sym - 257) as usize;
                            let mlen = LEN_BASE[lidx] + br.read_bits(LEN_EXTRA[lidx])? as usize;
                            let dsym = dist_tree.decode(&mut br)?;
                            if dsym >= 30 {
                                return Err(());
                            }
                            let didx = dsym as usize;
                            let dist = DIST_BASE[didx] + br.read_bits(DIST_EXTRA[didx])? as usize;
                            if dist == 0 || dist > out.len() {
                                return Err(());
                            }
                            if out.len().checked_add(mlen).is_none_or(|n| n > MAX_OUT) {
                                return Err(());
                            }
                            let start = out.len() - dist;
                            if dist >= mlen {
                                out.extend_from_within(start..start + mlen);
                            } else {
                                out.reserve(mlen);
                                for i in 0..mlen {
                                    let b = out[start + i];
                                    out.push(b);
                                }
                            }
                        }
                        _ => return Err(()),
                    }
                }
            }
            _ => return Err(()),
        }
        if bfinal == 1 {
            break;
        }
    }

    if br.has_trailing_bytes() {
        return Err(());
    }
    Ok(out)
}

/// Self-contained RFC 1951 Inflate decoder emitted directly into generated `api.rs`.
/// Uses heap-allocated decode tables to stay well within 512 KiB / Windows 1 MiB stacks.
pub(crate) const EMITTED_DECOMPRESS_DEFLATE_RS: &str = r#"fn decompress_deflate(input: &[u8]) -> Result<String, RenderError> {
    const MAX_OUT: usize = 64 * 1024 * 1024;
    const LUT_BITS: u32 = 9;
    const LUT_SIZE: usize = 1 << LUT_BITS;
    const LUT_MASK: u32 = (LUT_SIZE as u32) - 1;
    const LEN_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    const CL_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    struct BitReader<'a> {
        data: &'a [u8],
        pos: usize,
        buf: u64,
        bits: u32,
    }
    impl<'a> BitReader<'a> {
        #[inline]
        fn ensure(&mut self, n: u32) -> bool {
            while self.bits < n && self.pos < self.data.len() {
                self.buf |= (self.data[self.pos] as u64) << self.bits;
                self.pos += 1;
                self.bits += 8;
            }
            self.bits >= n
        }
        #[inline]
        fn read_bits(&mut self, n: u32) -> Result<u32, RenderError> {
            if n == 0 {
                return Ok(0);
            }
            if !self.ensure(n) {
                return Err(RenderError::FormatFailed);
            }
            let val = (self.buf as u32) & ((1u32 << n) - 1);
            self.buf >>= n;
            self.bits -= n;
            Ok(val)
        }
        fn align_to_byte(&mut self) {
            let drop = self.bits & 7;
            self.buf >>= drop;
            self.bits -= drop;
        }
        fn read_aligned_u16(&mut self) -> Result<u16, RenderError> {
            let lo = self.read_bits(8)? as u16;
            let hi = self.read_bits(8)? as u16;
            Ok(lo | (hi << 8))
        }
        fn read_aligned_slice(&mut self, len: usize) -> Result<&'a [u8], RenderError> {
            self.align_to_byte();
            let buffered_bytes = (self.bits / 8) as usize;
            self.pos -= buffered_bytes;
            self.buf = 0;
            self.bits = 0;
            let end = self.pos.checked_add(len).ok_or(RenderError::FormatFailed)?;
            if end > self.data.len() {
                return Err(RenderError::FormatFailed);
            }
            let slice = &self.data[self.pos..end];
            self.pos = end;
            Ok(slice)
        }
        fn has_trailing_bytes(&self) -> bool {
            ((self.data.len() - self.pos) + (self.bits / 8) as usize) > 0
        }
    }

    struct HuffTree {
        counts: [u16; 16],
        symbols: Vec<u16>,
        lut: Vec<u32>,
        empty: bool,
    }
    impl HuffTree {
        fn build(
            lengths: &[u8],
            allow_empty: bool,
            allow_single_len1: bool,
        ) -> Result<Self, RenderError> {
            let mut counts = [0u16; 16];
            let mut used = 0usize;
            for &l in lengths {
                if l > 15 {
                    return Err(RenderError::FormatFailed);
                }
                if l > 0 {
                    counts[l as usize] += 1;
                    used += 1;
                }
            }
            if used == 0 {
                return if allow_empty {
                    Ok(Self {
                        counts,
                        symbols: Vec::new(),
                        lut: Vec::new(),
                        empty: true,
                    })
                } else {
                    Err(RenderError::FormatFailed)
                };
            }
            let mut left = 1i32;
            for &c in &counts[1..=15] {
                left = (left << 1) - (c as i32);
                if left < 0 {
                    return Err(RenderError::FormatFailed);
                }
            }
            if left > 0 && !(allow_single_len1 && used == 1 && counts[1] == 1) {
                return Err(RenderError::FormatFailed);
            }
            let mut offsets = [0usize; 16];
            let mut sum = 0usize;
            for bits in 1..=15 {
                offsets[bits] = sum;
                sum += counts[bits] as usize;
            }
            let mut symbols = vec![0u16; sum];
            let mut cursor = offsets;
            for (sym, &l) in lengths.iter().enumerate() {
                if l > 0 {
                    symbols[cursor[l as usize]] = sym as u16;
                    cursor[l as usize] += 1;
                }
            }
            let mut lut = vec![0u32; LUT_SIZE];
            let mut code = 0u32;
            let mut sym_idx = 0usize;
            for (bits, &count) in counts
                .iter()
                .enumerate()
                .take(LUT_BITS as usize + 1)
                .skip(1)
            {
                let c = count as usize;
                for _ in 0..c {
                    let sym = symbols[sym_idx] as u32;
                    sym_idx += 1;
                    let mut rev = 0u32;
                    let mut tmp = code;
                    for _ in 0..bits {
                        rev = (rev << 1) | (tmp & 1);
                        tmp >>= 1;
                    }
                    let step = 1usize << bits;
                    let entry = ((bits as u32) << 16) | sym;
                    let mut fill = rev as usize;
                    while fill < LUT_SIZE {
                        lut[fill] = entry;
                        fill += step;
                    }
                    code += 1;
                }
                code <<= 1;
            }
            Ok(Self {
                counts,
                symbols,
                lut,
                empty: false,
            })
        }

        #[inline]
        fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, RenderError> {
            if self.empty {
                return Err(RenderError::FormatFailed);
            }
            if br.bits < LUT_BITS {
                br.ensure(LUT_BITS);
            }
            if br.bits > 0 {
                let entry = self.lut[(br.buf as u32 & LUT_MASK) as usize];
                let len = entry >> 16;
                if len > 0 && len <= br.bits {
                    br.buf >>= len;
                    br.bits -= len;
                    return Ok((entry & 0xffff) as u16);
                }
            }
            let mut code = 0i32;
            let mut first = 0i32;
            let mut index = 0usize;
            for bits in 1..=15 {
                code |= br.read_bits(1)? as i32;
                let count = self.counts[bits] as i32;
                if code - count < first {
                    return Ok(self.symbols[index + (code - first) as usize]);
                }
                index += count as usize;
                first = (first + count) << 1;
                code <<= 1;
            }
            Err(RenderError::FormatFailed)
        }
    }

    let mut br = BitReader {
        data: input,
        pos: 0,
        buf: 0,
        bits: 0,
    };
    let mut out = Vec::new();
    let mut fixed_trees: Option<(HuffTree, HuffTree)> = None;

    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => {
                br.align_to_byte();
                let len = br.read_aligned_u16()? as usize;
                let nlen = br.read_aligned_u16()?;
                if (len as u16) != !nlen {
                    return Err(RenderError::FormatFailed);
                }
                if out.len().checked_add(len).is_none_or(|n| n > MAX_OUT) {
                    return Err(RenderError::FormatFailed);
                }
                let raw = br.read_aligned_slice(len)?;
                out.extend_from_slice(raw);
            }
            1 | 2 => {
                let dyn_trees;
                let (ll_tree, dist_tree) = if btype == 1 {
                    let (ll, dist) = fixed_trees.get_or_insert_with(|| {
                        let mut ll_lens = [0u8; 288];
                        ll_lens[0..144].fill(8);
                        ll_lens[144..256].fill(9);
                        ll_lens[256..280].fill(7);
                        ll_lens[280..288].fill(8);
                        let dist_lens = [5u8; 32];
                        (
                            HuffTree::build(&ll_lens, false, false).expect("fixed ll"),
                            HuffTree::build(&dist_lens, false, false).expect("fixed dist"),
                        )
                    });
                    (&*ll, &*dist)
                } else {
                    let hlit = br.read_bits(5)? as usize + 257;
                    let hdist = br.read_bits(5)? as usize + 1;
                    let hclen = br.read_bits(4)? as usize + 4;
                    if hlit > 286 || hdist > 30 {
                        return Err(RenderError::FormatFailed);
                    }
                    let mut cl_lens = [0u8; 19];
                    for &sym in &CL_ORDER[..hclen] {
                        cl_lens[sym] = br.read_bits(3)? as u8;
                    }
                    let cl_tree = HuffTree::build(&cl_lens, false, true)?;
                    let total = hlit + hdist;
                    let mut all_lens = Vec::with_capacity(total);
                    while all_lens.len() < total {
                        let sym = cl_tree.decode(&mut br)?;
                        match sym {
                            0..=15 => all_lens.push(sym as u8),
                            16 => {
                                let &prev = all_lens.last().ok_or(RenderError::FormatFailed)?;
                                let rep = br.read_bits(2)? as usize + 3;
                                if all_lens.len() + rep > total {
                                    return Err(RenderError::FormatFailed);
                                }
                                all_lens.resize(all_lens.len() + rep, prev);
                            }
                            17 => {
                                let rep = br.read_bits(3)? as usize + 3;
                                if all_lens.len() + rep > total {
                                    return Err(RenderError::FormatFailed);
                                }
                                all_lens.resize(all_lens.len() + rep, 0);
                            }
                            18 => {
                                let rep = br.read_bits(7)? as usize + 11;
                                if all_lens.len() + rep > total {
                                    return Err(RenderError::FormatFailed);
                                }
                                all_lens.resize(all_lens.len() + rep, 0);
                            }
                            _ => return Err(RenderError::FormatFailed),
                        }
                    }
                    if all_lens.get(256).copied().unwrap_or(0) == 0 {
                        return Err(RenderError::FormatFailed);
                    }
                    let ll = HuffTree::build(&all_lens[..hlit], false, true)?;
                    let dist = HuffTree::build(&all_lens[hlit..], true, true)?;
                    dyn_trees = (ll, dist);
                    (&dyn_trees.0, &dyn_trees.1)
                };

                loop {
                    let sym = ll_tree.decode(&mut br)?;
                    match sym {
                        0..=255 => {
                            if out.len() >= MAX_OUT {
                                return Err(RenderError::FormatFailed);
                            }
                            out.push(sym as u8);
                        }
                        256 => break,
                        257..=285 => {
                            let lidx = (sym - 257) as usize;
                            let mlen = LEN_BASE[lidx] + br.read_bits(LEN_EXTRA[lidx])? as usize;
                            let dsym = dist_tree.decode(&mut br)?;
                            if dsym >= 30 {
                                return Err(RenderError::FormatFailed);
                            }
                            let didx = dsym as usize;
                            let dist = DIST_BASE[didx] + br.read_bits(DIST_EXTRA[didx])? as usize;
                            if dist == 0 || dist > out.len() {
                                return Err(RenderError::FormatFailed);
                            }
                            if out.len().checked_add(mlen).is_none_or(|n| n > MAX_OUT) {
                                return Err(RenderError::FormatFailed);
                            }
                            let start = out.len() - dist;
                            if dist >= mlen {
                                out.extend_from_within(start..start + mlen);
                            } else {
                                out.reserve(mlen);
                                for i in 0..mlen {
                                    let b = out[start + i];
                                    out.push(b);
                                }
                            }
                        }
                        _ => return Err(RenderError::FormatFailed),
                    }
                }
            }
            _ => return Err(RenderError::FormatFailed),
        }
        if bfinal == 1 {
            break;
        }
    }

    if br.has_trailing_bytes() {
        return Err(RenderError::FormatFailed);
    }
    String::from_utf8(out).map_err(|_| RenderError::FormatFailed)
}"#;
