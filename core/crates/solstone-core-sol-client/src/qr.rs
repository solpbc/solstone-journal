// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Self-contained ISO/IEC 18004 byte-mode QR code encoder (versions 1–20) and
//! terminal renderers (UTF-8 half-block with optional ANSI black-on-white SGR,
//! and ASCII fallback) with a 4-module quiet zone.

use std::fmt;

/// Minimum supported QR version.
pub const MIN_VERSION: u8 = 1;
/// Maximum supported QR version (97×97 modules; larger symbols do not fit comfortably in terminals).
pub const MAX_VERSION: u8 = 20;
/// Maximum byte-mode payload capacity (version 20, EC level L).
pub const MAX_BYTES: usize = 858;
/// Standard ISO/IEC 18004 quiet zone width in modules on each side.
pub const QUIET_ZONE: usize = 4;

const ANSI_BLACK_ON_WHITE: &str = "\x1b[30;47m";
const ANSI_RESET: &str = "\x1b[0m";

/// Supported error-correction levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcLevel {
    /// Low (~7% recovery). Format bits `01`.
    L,
    /// Medium (~15% recovery). Format bits `00`.
    M,
}

impl EcLevel {
    const fn format_bits(self) -> u16 {
        match self {
            Self::M => 0b00,
            Self::L => 0b01,
        }
    }
}

/// Errors produced when encoding a QR code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrError {
    Empty,
    TooLarge { len: usize, max: usize },
}

impl fmt::Display for QrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "QR payload is empty"),
            Self::TooLarge { len, max } => {
                write!(f, "QR payload is {len} bytes (maximum {max} bytes)")
            }
        }
    }
}

impl std::error::Error for QrError {}

/// Encoded square QR code matrix (`true` = dark module, `false` = light module).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrCode {
    version: u8,
    ec_level: EcLevel,
    mask: u8,
    size: usize,
    modules: Vec<bool>,
}

impl QrCode {
    /// Encode `data` in ISO 18004 byte mode.
    ///
    /// Prefers error-correction level `M` (versions 1–20, up to 666 bytes) and
    /// steps down to level `L` (versions 1–20, up to 858 bytes) when needed.
    pub fn encode(data: &[u8]) -> Result<Self, QrError> {
        if data.is_empty() {
            return Err(QrError::Empty);
        }
        if let Some(version) = select_version(data.len(), EcLevel::M) {
            return Ok(encode_version(data, version, EcLevel::M, None));
        }
        if let Some(version) = select_version(data.len(), EcLevel::L) {
            return Ok(encode_version(data, version, EcLevel::L, None));
        }
        Err(QrError::TooLarge {
            len: data.len(),
            max: MAX_BYTES,
        })
    }

    /// Encode `data` at a specific error-correction level (versions 1–20).
    pub fn encode_with_ec(data: &[u8], ec_level: EcLevel) -> Result<Self, QrError> {
        if data.is_empty() {
            return Err(QrError::Empty);
        }
        let max = max_byte_capacity(MAX_VERSION, ec_level);
        let Some(version) = select_version(data.len(), ec_level) else {
            return Err(QrError::TooLarge {
                len: data.len(),
                max,
            });
        };
        Ok(encode_version(data, version, ec_level, None))
    }

    #[cfg(test)]
    pub(crate) fn encode_fixed(data: &[u8], version: u8, ec_level: EcLevel, mask: u8) -> Self {
        debug_assert!((MIN_VERSION..=MAX_VERSION).contains(&version));
        debug_assert!(mask < 8);
        debug_assert!(data.len() <= max_byte_capacity(version, ec_level));
        encode_version(data, version, ec_level, Some(mask))
    }

    #[must_use]
    pub const fn version(&self) -> u8 {
        self.version
    }

    #[must_use]
    pub const fn ec_level(&self) -> EcLevel {
        self.ec_level
    }

    #[must_use]
    pub const fn mask(&self) -> u8 {
        self.mask
    }

    #[must_use]
    pub const fn size(&self) -> usize {
        self.size
    }

    /// Return `true` if `(row, col)` is dark, or `false` if light / out of bounds.
    #[must_use]
    pub fn is_dark(&self, row: usize, col: usize) -> bool {
        if row >= self.size || col >= self.size {
            return false;
        }
        self.modules[row * self.size + col]
    }

    /// Module value with a [`QUIET_ZONE`]-module light border on all sides.
    fn bordered_dark(&self, row: usize, col: usize) -> bool {
        if row < QUIET_ZONE || col < QUIET_ZONE {
            return false;
        }
        self.is_dark(row - QUIET_ZONE, col - QUIET_ZONE)
    }

    /// Render the QR code using UTF-8 half-block glyphs (`▀`, `▄`, `█`, ` `) with a
    /// 4-module quiet zone.
    ///
    /// When `ansi_black_on_white` is `true`, each line is wrapped in explicit black
    /// foreground on white background SGR escapes so both dark and light terminal
    /// themes display dark modules inside a light border.
    #[must_use]
    pub fn render_half_block(&self, ansi_black_on_white: bool) -> String {
        let total = self.size + 2 * QUIET_ZONE;
        let rows = total.div_ceil(2);
        let mut out = String::with_capacity(rows * (total * 3 + 16));
        for pair in 0..rows {
            if pair > 0 {
                out.push('\n');
            }
            if ansi_black_on_white {
                out.push_str(ANSI_BLACK_ON_WHITE);
            }
            let r_top = pair * 2;
            let r_bot = r_top + 1;
            for col in 0..total {
                let top = self.bordered_dark(r_top, col);
                let bot = r_bot < total && self.bordered_dark(r_bot, col);
                let glyph = match (top, bot) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                };
                out.push(glyph);
            }
            if ansi_black_on_white {
                out.push_str(ANSI_RESET);
            }
        }
        out
    }

    /// Render the QR code using 2-character-wide ASCII cells (`##` dark, `  ` light)
    /// with a 4-module quiet zone.
    #[must_use]
    pub fn render_ascii(&self) -> String {
        let total = self.size + 2 * QUIET_ZONE;
        let mut out = String::with_capacity(total * (total * 2 + 1));
        for row in 0..total {
            if row > 0 {
                out.push('\n');
            }
            for col in 0..total {
                if self.bordered_dark(row, col) {
                    out.push_str("##");
                } else {
                    out.push_str("  ");
                }
            }
        }
        out
    }
}

/// Whether ANSI black-on-white contrast sequences should be used for terminal QR output.
#[must_use]
pub fn should_use_ansi_bw(stdout_is_tty: bool, no_color: Option<&str>) -> bool {
    stdout_is_tty && no_color.is_none_or(str::is_empty)
}

#[derive(Clone, Copy)]
struct RsSpec {
    g1_blocks: usize,
    g1_total: usize,
    g1_data: usize,
    g2_blocks: usize,
    g2_total: usize,
    g2_data: usize,
}

impl RsSpec {
    const fn new(
        g1_blocks: usize,
        g1_total: usize,
        g1_data: usize,
        g2_blocks: usize,
        g2_total: usize,
        g2_data: usize,
    ) -> Self {
        Self {
            g1_blocks,
            g1_total,
            g1_data,
            g2_blocks,
            g2_total,
            g2_data,
        }
    }

    const fn total_data_codewords(self) -> usize {
        self.g1_blocks * self.g1_data + self.g2_blocks * self.g2_data
    }

    const fn ec_codewords_per_block(self) -> usize {
        self.g1_total - self.g1_data
    }
}

// ISO/IEC 18004 Table 9 Reed-Solomon block schedules for versions 1–20.
const RS_M: [RsSpec; 20] = [
    RsSpec::new(1, 26, 16, 0, 0, 0),    // v1
    RsSpec::new(1, 44, 28, 0, 0, 0),    // v2
    RsSpec::new(1, 70, 44, 0, 0, 0),    // v3
    RsSpec::new(2, 50, 32, 0, 0, 0),    // v4
    RsSpec::new(2, 67, 43, 0, 0, 0),    // v5
    RsSpec::new(4, 43, 27, 0, 0, 0),    // v6
    RsSpec::new(4, 49, 31, 0, 0, 0),    // v7
    RsSpec::new(2, 60, 38, 2, 61, 39),  // v8
    RsSpec::new(3, 58, 36, 2, 59, 37),  // v9
    RsSpec::new(4, 69, 43, 1, 70, 44),  // v10
    RsSpec::new(1, 80, 50, 4, 81, 51),  // v11
    RsSpec::new(6, 58, 36, 2, 59, 37),  // v12
    RsSpec::new(8, 59, 37, 1, 60, 38),  // v13
    RsSpec::new(4, 64, 40, 5, 65, 41),  // v14
    RsSpec::new(5, 65, 41, 5, 66, 42),  // v15
    RsSpec::new(7, 73, 45, 3, 74, 46),  // v16
    RsSpec::new(10, 74, 46, 1, 75, 47), // v17
    RsSpec::new(9, 69, 43, 4, 70, 44),  // v18
    RsSpec::new(3, 70, 44, 11, 71, 45), // v19
    RsSpec::new(3, 67, 41, 13, 68, 42), // v20
];

const RS_L: [RsSpec; 20] = [
    RsSpec::new(1, 26, 19, 0, 0, 0),   // v1
    RsSpec::new(1, 44, 34, 0, 0, 0),   // v2
    RsSpec::new(1, 70, 55, 0, 0, 0),   // v3
    RsSpec::new(1, 100, 80, 0, 0, 0),  // v4
    RsSpec::new(1, 134, 108, 0, 0, 0), // v5
    RsSpec::new(2, 86, 68, 0, 0, 0),   // v6
    RsSpec::new(2, 98, 78, 0, 0, 0),   // v7
    RsSpec::new(2, 121, 97, 0, 0, 0),  // v8
    RsSpec::new(2, 146, 116, 0, 0, 0), // v9
    RsSpec::new(2, 86, 68, 2, 87, 69), // v10
    RsSpec::new(4, 101, 81, 0, 0, 0),  // v11
    RsSpec::new(2, 116, 92, 2, 117, 93),
    RsSpec::new(4, 133, 107, 0, 0, 0),
    RsSpec::new(3, 145, 115, 1, 146, 116),
    RsSpec::new(5, 109, 87, 1, 110, 88),
    RsSpec::new(5, 122, 98, 1, 123, 99),
    RsSpec::new(1, 135, 107, 5, 136, 108),
    RsSpec::new(5, 150, 120, 1, 151, 121),
    RsSpec::new(3, 141, 113, 4, 142, 114),
    RsSpec::new(3, 135, 107, 5, 136, 108),
];

// ISO/IEC 18004 Annex E alignment pattern center coordinates for versions 1–20.
const ALIGNMENT_COORDS: [&[usize]; 20] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
    &[6, 30, 54],
    &[6, 32, 58],
    &[6, 34, 62],
    &[6, 26, 46, 66],
    &[6, 26, 48, 70],
    &[6, 26, 50, 74],
    &[6, 30, 54, 78],
    &[6, 30, 56, 82],
    &[6, 30, 58, 86],
    &[6, 34, 62, 90],
];

const fn rs_spec(version: u8, ec_level: EcLevel) -> RsSpec {
    let index = (version - 1) as usize;
    match ec_level {
        EcLevel::M => RS_M[index],
        EcLevel::L => RS_L[index],
    }
}

const fn char_count_bits(version: u8) -> usize {
    if version <= 9 { 8 } else { 16 }
}

const fn max_byte_capacity(version: u8, ec_level: EcLevel) -> usize {
    let data_bytes = rs_spec(version, ec_level).total_data_codewords();
    let header_bits = 4 + char_count_bits(version);
    (data_bytes * 8 - header_bits) / 8
}

fn select_version(len: usize, ec_level: EcLevel) -> Option<u8> {
    (MIN_VERSION..=MAX_VERSION).find(|&version| len <= max_byte_capacity(version, ec_level))
}

fn encode_data_codewords(data: &[u8], version: u8, spec: RsSpec) -> Vec<u8> {
    let total_data = spec.total_data_codewords();
    let total_bits = total_data * 8;
    let mut bits = Vec::with_capacity(total_bits);

    // Byte mode indicator: 0100.
    push_bits(&mut bits, 0b0100, 4);
    // Character count indicator.
    push_bits(&mut bits, data.len() as u32, char_count_bits(version));
    for &byte in data {
        push_bits(&mut bits, u32::from(byte), 8);
    }

    // Up to 4 zero terminator bits.
    let terminator = (total_bits - bits.len()).min(4);
    push_bits(&mut bits, 0, terminator);

    // Pad to next byte boundary.
    while !bits.len().is_multiple_of(8) {
        bits.push(false);
    }

    let mut codewords = Vec::with_capacity(total_data);
    for chunk in bits.chunks_exact(8) {
        let mut byte = 0_u8;
        for &bit in chunk {
            byte = (byte << 1) | u8::from(bit);
        }
        codewords.push(byte);
    }

    // Pad with alternating 0xEC, 0x11 codewords.
    let mut pad_toggle = false;
    while codewords.len() < total_data {
        codewords.push(if pad_toggle { 0x11 } else { 0xEC });
        pad_toggle = !pad_toggle;
    }
    codewords
}

fn push_bits(out: &mut Vec<bool>, value: u32, width: usize) {
    for shift in (0..width).rev() {
        out.push(((value >> shift) & 1) != 0);
    }
}

fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    // GF(256) multiplication modulo x^8 + x^4 + x^3 + x^2 + 1 (0x11d).
    let mut result = 0_u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            result ^= a;
        }
        let carry = (a & 0x80) != 0;
        a <<= 1;
        if carry {
            a ^= 0x1d;
        }
        b >>= 1;
    }
    result
}

fn rs_generator(degree: usize) -> Vec<u8> {
    // Coefficients of prod_{i=0}^{degree-1} (x - alpha^i), highest degree omitted (always 1).
    let mut poly = vec![0_u8; degree];
    if let Some(last) = poly.last_mut() {
        *last = 1;
    }
    let mut root = 1_u8;
    for _ in 0..degree {
        for idx in 0..degree {
            let scaled = gf_mul(poly[idx], root);
            let next = if idx + 1 < degree { poly[idx + 1] } else { 0 };
            poly[idx] = scaled ^ next;
        }
        root = gf_mul(root, 2);
    }
    poly
}

fn rs_remainder(data: &[u8], generator: &[u8]) -> Vec<u8> {
    let degree = generator.len();
    let mut rem = vec![0_u8; degree];
    for &byte in data {
        let factor = byte ^ rem[0];
        rem.copy_within(1..degree, 0);
        rem[degree - 1] = 0;
        for idx in 0..degree {
            rem[idx] ^= gf_mul(generator[idx], factor);
        }
    }
    rem
}

fn interleave_codewords(data: &[u8], spec: RsSpec) -> Vec<u8> {
    let ec_len = spec.ec_codewords_per_block();
    let generator = rs_generator(ec_len);
    let block_count = spec.g1_blocks + spec.g2_blocks;
    let mut data_blocks: Vec<&[u8]> = Vec::with_capacity(block_count);
    let mut ec_blocks: Vec<Vec<u8>> = Vec::with_capacity(block_count);

    let mut offset = 0;
    for _ in 0..spec.g1_blocks {
        let slice = &data[offset..offset + spec.g1_data];
        offset += spec.g1_data;
        ec_blocks.push(rs_remainder(slice, &generator));
        data_blocks.push(slice);
    }
    for _ in 0..spec.g2_blocks {
        let slice = &data[offset..offset + spec.g2_data];
        offset += spec.g2_data;
        ec_blocks.push(rs_remainder(slice, &generator));
        data_blocks.push(slice);
    }

    let max_data_len = spec.g1_data.max(spec.g2_data);
    let total_codewords = spec.g1_blocks * spec.g1_total + spec.g2_blocks * spec.g2_total;
    let mut out = Vec::with_capacity(total_codewords);
    for col in 0..max_data_len {
        for block in &data_blocks {
            if let Some(&byte) = block.get(col) {
                out.push(byte);
            }
        }
    }
    for col in 0..ec_len {
        for block in &ec_blocks {
            out.push(block[col]);
        }
    }
    out
}

struct Matrix {
    size: usize,
    modules: Vec<bool>,
    function: Vec<bool>,
}

impl Matrix {
    fn new(version: u8) -> Self {
        let size = usize::from(version) * 4 + 17;
        Self {
            size,
            modules: vec![false; size * size],
            function: vec![false; size * size],
        }
    }

    fn set_function(&mut self, row: usize, col: usize, dark: bool) {
        let idx = row * self.size + col;
        self.modules[idx] = dark;
        self.function[idx] = true;
    }

    fn place_finder(&mut self, top: isize, left: isize) {
        let size = self.size as isize;
        for dr in -1..=7 {
            for dc in -1..=7 {
                let r = top + dr;
                let c = left + dc;
                if r < 0 || c < 0 || r >= size || c >= size {
                    continue;
                }
                let in_outer = (0..=6).contains(&dr) && (0..=6).contains(&dc);
                let border = dr == 0 || dr == 6 || dc == 0 || dc == 6;
                let center = (2..=4).contains(&dr) && (2..=4).contains(&dc);
                self.set_function(r as usize, c as usize, in_outer && (border || center));
            }
        }
    }

    fn place_alignment(&mut self, center_r: usize, center_c: usize) {
        for dr in -2_isize..=2 {
            for dc in -2_isize..=2 {
                let r = (center_r as isize + dr) as usize;
                let c = (center_c as isize + dc) as usize;
                let dist = dr.abs().max(dc.abs());
                self.set_function(r, c, dist != 1);
            }
        }
    }

    fn place_function_patterns(&mut self, version: u8) {
        let size = self.size;
        // Timing patterns.
        for i in 0..size {
            let dark = i % 2 == 0;
            self.set_function(6, i, dark);
            self.set_function(i, 6, dark);
        }

        // Three finder patterns + white separators.
        let far = (size - 7) as isize;
        self.place_finder(0, 0);
        self.place_finder(0, far);
        self.place_finder(far, 0);

        // Alignment patterns (skip corners occupied by finder patterns).
        let coords = ALIGNMENT_COORDS[(version - 1) as usize];
        let last = coords.len().saturating_sub(1);
        for (ri, &r) in coords.iter().enumerate() {
            for (ci, &c) in coords.iter().enumerate() {
                if (ri == 0 && ci == 0) || (ri == 0 && ci == last) || (ri == last && ci == 0) {
                    continue;
                }
                self.place_alignment(r, c);
            }
        }

        // Reserve format-information modules (actual bits written per mask).
        self.draw_format_bits(EcLevel::M, 0);
        // Permanent dark module.
        self.set_function(size - 8, 8, true);

        // Version information for versions 7..=20.
        if version >= 7 {
            self.draw_version_bits(version);
        }
    }

    fn draw_format_bits(&mut self, ec_level: EcLevel, mask: u8) {
        let data = (ec_level.format_bits() << 3) | u16::from(mask);
        let mut rem = data;
        for _ in 0..10 {
            rem = (rem << 1) ^ (((rem >> 9) & 1) * 0x537);
        }
        let bits = ((data << 10) | rem) ^ 0x5412;

        let size = self.size;
        // Around top-left finder pattern.
        for i in 0..=5 {
            self.set_function(8, i, ((bits >> (14 - i)) & 1) != 0);
        }
        self.set_function(8, 7, ((bits >> 8) & 1) != 0);
        self.set_function(8, 8, ((bits >> 7) & 1) != 0);
        self.set_function(7, 8, ((bits >> 6) & 1) != 0);
        for i in 9..15 {
            self.set_function(14 - i, 8, ((bits >> (14 - i)) & 1) != 0);
        }

        // Split copy along top-right and bottom-left finder patterns.
        for i in 0..8 {
            self.set_function(8, size - 1 - i, ((bits >> i) & 1) != 0);
        }
        for i in 8..15 {
            self.set_function(size - 15 + i, 8, ((bits >> i) & 1) != 0);
        }
        self.set_function(size - 8, 8, true);
    }

    fn draw_version_bits(&mut self, version: u8) {
        let v = u32::from(version);
        let mut rem = v;
        for _ in 0..12 {
            rem = (rem << 1) ^ (((rem >> 11) & 1) * 0x1F25);
        }
        let bits = (v << 12) | rem;
        let size = self.size;
        for i in 0..18 {
            let dark = ((bits >> i) & 1) != 0;
            let a = size - 11 + (i % 3);
            let b = i / 3;
            self.set_function(a, b, dark);
            self.set_function(b, a, dark);
        }
    }

    fn place_codewords(&mut self, codewords: &[u8]) {
        let size = self.size;
        let total_bits = codewords.len() * 8;
        let mut bit_idx = 0_usize;
        let mut upward = true;
        let mut right = size as isize - 1;

        while right >= 1 {
            if right == 6 {
                right -= 1;
                continue;
            }
            for step in 0..size {
                let row = if upward { size - 1 - step } else { step };
                for dx in 0..2 {
                    let col = (right - dx) as usize;
                    let idx = row * size + col;
                    if !self.function[idx] {
                        let dark = if bit_idx < total_bits {
                            let byte = codewords[bit_idx / 8];
                            ((byte >> (7 - (bit_idx % 8))) & 1) != 0
                        } else {
                            false
                        };
                        self.modules[idx] = dark;
                        bit_idx += 1;
                    }
                }
            }
            upward = !upward;
            right -= 2;
        }
    }

    fn apply_mask(&self, ec_level: EcLevel, mask: u8) -> Vec<bool> {
        let size = self.size;
        let mut out = self.modules.clone();
        for row in 0..size {
            for col in 0..size {
                let idx = row * size + col;
                if !self.function[idx] && mask_condition(mask, row, col) {
                    out[idx] = !out[idx];
                }
            }
        }
        let mut copy = Self {
            size,
            modules: out,
            function: self.function.clone(),
        };
        copy.draw_format_bits(ec_level, mask);
        copy.modules
    }
}

const fn mask_condition(mask: u8, row: usize, col: usize) -> bool {
    match mask {
        0 => (row + col).is_multiple_of(2),
        1 => row.is_multiple_of(2),
        2 => col.is_multiple_of(3),
        3 => (row + col).is_multiple_of(3),
        4 => ((row / 2) + (col / 3)).is_multiple_of(2),
        5 => ((row * col) % 2) + ((row * col) % 3) == 0,
        6 => (((row * col) % 2) + ((row * col) % 3)).is_multiple_of(2),
        7 => (((row + col) % 2) + ((row * col) % 3)).is_multiple_of(2),
        _ => false,
    }
}

fn penalty_score(size: usize, modules: &[bool]) -> u32 {
    let mut score = 0_u32;

    // Rule 1: runs of 5 or more same-color modules in rows and columns.
    for row in 0..size {
        let mut run_color = modules[row * size];
        let mut run_len = 1_u32;
        for col in 1..size {
            let color = modules[row * size + col];
            if color == run_color {
                run_len += 1;
            } else {
                if run_len >= 5 {
                    score += 3 + (run_len - 5);
                }
                run_color = color;
                run_len = 1;
            }
        }
        if run_len >= 5 {
            score += 3 + (run_len - 5);
        }
    }
    for col in 0..size {
        let mut run_color = modules[col];
        let mut run_len = 1_u32;
        for row in 1..size {
            let color = modules[row * size + col];
            if color == run_color {
                run_len += 1;
            } else {
                if run_len >= 5 {
                    score += 3 + (run_len - 5);
                }
                run_color = color;
                run_len = 1;
            }
        }
        if run_len >= 5 {
            score += 3 + (run_len - 5);
        }
    }

    // Rule 2: 2×2 same-color blocks.
    for row in 0..size - 1 {
        for col in 0..size - 1 {
            let c = modules[row * size + col];
            if c == modules[row * size + col + 1]
                && c == modules[(row + 1) * size + col]
                && c == modules[(row + 1) * size + col + 1]
            {
                score += 3;
            }
        }
    }

    // Rule 3: finder-like 1:1:3:1:1 patterns with 4 light modules on either side.
    const P1: [bool; 11] = [
        true, false, true, true, true, false, true, false, false, false, false,
    ];
    const P2: [bool; 11] = [
        false, false, false, false, true, false, true, true, true, false, true,
    ];
    if size >= 11 {
        for row in 0..size {
            let base = row * size;
            for col in 0..=size - 11 {
                let slice = &modules[base + col..base + col + 11];
                if slice == P1 || slice == P2 {
                    score += 40;
                }
            }
        }
        for col in 0..size {
            for row in 0..=size - 11 {
                let mut match_p1 = true;
                let mut match_p2 = true;
                for k in 0..11 {
                    let m = modules[(row + k) * size + col];
                    match_p1 &= m == P1[k];
                    match_p2 &= m == P2[k];
                }
                if match_p1 || match_p2 {
                    score += 40;
                }
            }
        }
    }

    // Rule 4: dark/light balance deviation from 50%.
    let dark_count = modules.iter().filter(|&&m| m).count();
    let total = size * size;
    let diff = (dark_count * 20).abs_diff(total * 10);
    let steps = (diff / total) as u32;
    score + steps * 10
}

fn encode_version(data: &[u8], version: u8, ec_level: EcLevel, forced_mask: Option<u8>) -> QrCode {
    let spec = rs_spec(version, ec_level);
    let data_cw = encode_data_codewords(data, version, spec);
    let stream = interleave_codewords(&data_cw, spec);
    let mut base = Matrix::new(version);
    base.place_function_patterns(version);
    base.place_codewords(&stream);

    let (best_mask, best_modules) = if let Some(mask) = forced_mask {
        (mask, base.apply_mask(ec_level, mask))
    } else {
        let mut best_mask = 0_u8;
        let mut best_score = u32::MAX;
        let mut best_modules = Vec::new();
        for mask in 0..8 {
            let candidate = base.apply_mask(ec_level, mask);
            let score = penalty_score(base.size, &candidate);
            if score < best_score {
                best_score = score;
                best_mask = mask;
                best_modules = candidate;
            }
        }
        (best_mask, best_modules)
    };

    QrCode {
        version,
        ec_level,
        mask: best_mask,
        size: base.size,
        modules: best_modules,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_and_over_capacity_payloads() {
        assert_eq!(QrCode::encode(b""), Err(QrError::Empty));
        let over = vec![b'a'; MAX_BYTES + 1];
        assert_eq!(
            QrCode::encode(&over),
            Err(QrError::TooLarge {
                len: MAX_BYTES + 1,
                max: MAX_BYTES,
            })
        );
    }

    #[test]
    fn selects_ec_m_up_to_v20_m_then_steps_down_to_ec_l_up_to_858_bytes() {
        let short = QrCode::encode(b"https://example.com").expect("v2-M");
        assert_eq!(short.version(), 2);
        assert_eq!(short.ec_level(), EcLevel::M);
        assert_eq!(short.size(), 25);

        let boundary_m = vec![b'x'; 666];
        let qr_m = QrCode::encode(&boundary_m).expect("v20-M");
        assert_eq!(qr_m.version(), 20);
        assert_eq!(qr_m.ec_level(), EcLevel::M);
        assert_eq!(qr_m.size(), 97);

        let boundary_l_step = vec![b'x'; 667];
        let qr_l_step = QrCode::encode(&boundary_l_step).expect("v18-L");
        assert_eq!(qr_l_step.ec_level(), EcLevel::L);
        assert_eq!(qr_l_step.version(), 18);

        let max_payload = vec![b'z'; MAX_BYTES];
        let qr_max = QrCode::encode(&max_payload).expect("v20-L");
        assert_eq!(qr_max.version(), 20);
        assert_eq!(qr_max.ec_level(), EcLevel::L);
        assert_eq!(qr_max.size(), 97);
    }

    #[test]
    fn encodes_realistic_direct_relay_and_portal_urls_with_valid_finders_and_quiet_zone() {
        let urls = [
            "https://services.solstone.app/enable/backup?nonce=abcdefghijklmnopqrstuvwxyz0123456789ABCDEF&intent=restore-v2",
            "solstone://pair?n=abc123def4567890&fp=sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef&h=192.168.1.42:7657",
            "solstone://pair?n=abc123def4567890&fp=sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef&h=192.168.1.42:7657&h=10.0.0.18:7657&h=%5Bfe80::1%5D:7657&r=https://link.solstone.app/relay&jid=01234567-89ab-8cde-8f01-23456789abcd&label=phone",
        ];
        for url in urls {
            let qr = QrCode::encode(url.as_bytes()).expect("encode URL");
            let s = qr.size();
            // Finder cores at all three corners.
            for (r0, c0) in [(0, 0), (0, s - 7), (s - 7, 0)] {
                assert!(qr.is_dark(r0, c0), "outer corner {r0},{c0}");
                assert!(qr.is_dark(r0 + 3, c0 + 3), "center {r0},{c0}");
                assert!(!qr.is_dark(r0 + 1, c0 + 1), "inner light ring {r0},{c0}");
            }
            // Permanent dark module.
            assert!(qr.is_dark(s - 8, 8));

            // Half-block rendering with and without ANSI contrast.
            let plain = qr.render_half_block(false);
            assert!(!plain.contains('\x1b'));
            let lines: Vec<&str> = plain.lines().collect();
            let total = s + 2 * QUIET_ZONE;
            assert_eq!(lines.len(), total.div_ceil(2));
            // Top 2 half-block rows are the 4-module light quiet zone.
            assert!(lines[0].chars().all(|c| c == ' '));
            assert!(lines[1].chars().all(|c| c == ' '));
            // Left and right 4 columns are light quiet zone.
            for line in &lines {
                let chars: Vec<char> = line.chars().collect();
                assert_eq!(chars.len(), total);
                assert!(chars[..QUIET_ZONE].iter().all(|&c| c == ' '));
                assert!(chars[total - QUIET_ZONE..].iter().all(|&c| c == ' '));
            }

            let colored = qr.render_half_block(true);
            for line in colored.lines() {
                assert!(line.starts_with(ANSI_BLACK_ON_WHITE));
                assert!(line.ends_with(ANSI_RESET));
            }

            let ascii = qr.render_ascii();
            let ascii_lines: Vec<&str> = ascii.lines().collect();
            assert_eq!(ascii_lines.len(), total);
            assert!(ascii_lines[0].bytes().all(|b| b == b' '));
            assert!(ascii_lines[QUIET_ZONE - 1].bytes().all(|b| b == b' '));
            assert!(ascii_lines[total - 1].bytes().all(|b| b == b' '));
            assert!(ascii_lines[QUIET_ZONE].contains("##"));
        }
    }

    #[test]
    fn v7_and_v10_and_v20_include_bch_version_bits() {
        let v7 = QrCode::encode_fixed(&[b'A'; 120], 7, EcLevel::M, 0);
        assert_eq!(v7.size(), 45);
        // Version 7 BCH(18,6) code per ISO 18004 Annex D: 0x07C94.
        let expected_v7 = 0x07C94_u32;
        for i in 0..18 {
            let dark = ((expected_v7 >> i) & 1) != 0;
            let a = v7.size() - 11 + (i % 3);
            let b = i / 3;
            assert_eq!(v7.is_dark(a, b), dark, "v7 bottom-left bit {i}");
            assert_eq!(v7.is_dark(b, a), dark, "v7 top-right bit {i}");
        }

        // Version 20 BCH(18,6) code per ISO 18004 Annex D: 0x149A6.
        let v20 = QrCode::encode_fixed(&vec![b'B'; 858], 20, EcLevel::L, 2);
        let expected_v20 = 0x149A6_u32;
        for i in 0..18 {
            let dark = ((expected_v20 >> i) & 1) != 0;
            let a = v20.size() - 11 + (i % 3);
            let b = i / 3;
            assert_eq!(v20.is_dark(a, b), dark, "v20 bottom-left bit {i}");
            assert_eq!(v20.is_dark(b, a), dark, "v20 top-right bit {i}");
        }
    }

    #[test]
    fn ansi_contrast_respects_tty_and_no_color() {
        assert!(should_use_ansi_bw(true, None));
        assert!(should_use_ansi_bw(true, Some("")));
        assert!(!should_use_ansi_bw(true, Some("1")));
        assert!(!should_use_ansi_bw(false, None));
    }

    #[test]
    fn rs_generator_matches_iso_18004_v1_m_hello_world_example() {
        // ISO 18004 v1-M: 16 data codewords, 10 EC codewords.
        let spec = rs_spec(1, EcLevel::M);
        let data = encode_data_codewords(b"hello", 1, spec);
        assert_eq!(data.len(), 16);
        assert_eq!(data[0], 0x40); // mode 0100 + high nibble of len 5 (0000)
        assert_eq!(data[1], 0x56); // low nibble of len 5 (0101) + high nibble of 'h' (0110)
        let interleaved = interleave_codewords(&data, spec);
        assert_eq!(interleaved.len(), 26);
        // Verify RS remainder is identically zero when evaluating message polynomial at alpha^0..alpha^9.
        let mut root = 1_u8;
        for power in 0..10 {
            let mut eval = 0_u8;
            for &cw in &interleaved {
                eval = gf_mul(eval, root) ^ cw;
            }
            assert_eq!(eval, 0, "syndrome failed at alpha^{power}");
            root = gf_mul(root, 2);
        }
    }

    #[test]
    fn all_versions_1_through_20_pass_reed_solomon_syndrome_check() {
        for ec in [EcLevel::M, EcLevel::L] {
            for v in MIN_VERSION..=MAX_VERSION {
                let cap = max_byte_capacity(v, ec);
                let payload: Vec<u8> = (0..cap).map(|i| ((i * 37 + 13) % 95 + 32) as u8).collect();
                let spec = rs_spec(v, ec);
                let data_cw = encode_data_codewords(&payload, v, spec);
                let ec_len = spec.ec_codewords_per_block();
                let generator = rs_generator(ec_len);
                let mut offset = 0;
                for (blocks, data_len) in [
                    (spec.g1_blocks, spec.g1_data),
                    (spec.g2_blocks, spec.g2_data),
                ] {
                    for _ in 0..blocks {
                        let slice = &data_cw[offset..offset + data_len];
                        offset += data_len;
                        let ec_cw = rs_remainder(slice, &generator);
                        let mut root = 1_u8;
                        for _ in 0..ec_len {
                            let mut eval = 0_u8;
                            for &cw in slice.iter().chain(ec_cw.iter()) {
                                eval = gf_mul(eval, root) ^ cw;
                            }
                            assert_eq!(eval, 0, "syndrome failed v={v} ec={ec:?}");
                            root = gf_mul(root, 2);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn encoded_matrices_match_iso_18004_reference_vectors_bit_for_bit_across_versions() {
        fn fnv1a64(qr: &QrCode) -> u64 {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for r in 0..qr.size() {
                for c in 0..qr.size() {
                    let b = if qr.is_dark(r, c) { b'1' } else { b'0' };
                    h ^= u64::from(b);
                    h = h.wrapping_mul(0x0100_0000_01b3);
                }
            }
            h
        }

        let a362 = "A".repeat(362);
        let b858 = "B".repeat(858);
        let vectors: &[(&str, u8, EcLevel, u8, u64)] = &[
            ("hello", 1, EcLevel::M, 2, 0x42c2_aac2_748e_e26d),
            (
                "https://example.com",
                2,
                EcLevel::M,
                5,
                0x6a6a_0cf0_dbb8_4f38,
            ),
            (
                "https://services.solstone.app/enable/backup?nonce=abcdefghijklmnopqrstuvwxyz0123456789ABCDEF&intent=restore-v2",
                7,
                EcLevel::M,
                7,
                0x2dff_0054_756c_75e5,
            ),
            (
                "solstone://pair?n=abc123def4567890&fp=sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef&h=192.168.1.42:7657&h=10.0.0.18:7657&r=https://link.solstone.app/relay",
                10,
                EcLevel::M,
                3,
                0xfec3_5320_979b_df95,
            ),
            (
                "solstone://pair?n=abc123def4567890&fp=sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef&h=192.168.1.42:7657&h=10.0.0.18:7657&r=https://link.solstone.app/relay&jid=01234567-89ab-8cde-8f01-23456789abcd",
                11,
                EcLevel::M,
                5,
                0x9990_5d98_7b1f_ae9e,
            ),
            (&a362, 14, EcLevel::M, 3, 0xa5fd_3b52_2305_f03b),
            (&b858, 20, EcLevel::L, 3, 0x6e69_5bbc_40f3_3b81),
        ];

        for &(payload, version, ec, mask, expected) in vectors {
            let qr = QrCode::encode_fixed(payload.as_bytes(), version, ec, mask);
            assert_eq!(
                fnv1a64(&qr),
                expected,
                "matrix mismatch for v={version} ec={ec:?} mask={mask} len={}",
                payload.len()
            );

            // Round-trip verify half-block renderer back to exact module matrix.
            let plain = qr.render_half_block(false);
            let rows: Vec<Vec<char>> = plain.lines().map(|l| l.chars().collect()).collect();
            for r in 0..qr.size() {
                let br = r + QUIET_ZONE;
                for c in 0..qr.size() {
                    let bc = c + QUIET_ZONE;
                    let glyph = rows[br / 2][bc];
                    let decoded_dark = if br.is_multiple_of(2) {
                        matches!(glyph, '█' | '▀')
                    } else {
                        matches!(glyph, '█' | '▄')
                    };
                    assert_eq!(decoded_dark, qr.is_dark(r, c), "half-block ({r},{c})");
                }
            }
        }
    }
}
