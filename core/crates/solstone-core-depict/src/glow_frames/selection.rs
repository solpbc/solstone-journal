// SPDX-License-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A contiguous one-Hz run of one lens. The thresholds are calibrated together
//! on 64 x 48 thumbnails. Never compare pixels across a lens switch or gap.
use image::{GrayImage, RgbImage, imageops};
use std::sync::LazyLock;

const W: usize = 64;
const H: usize = 48;
const N: usize = W * H;

pub(super) struct Frame {
    rgb: RgbImage,
    gray: GrayImage,
    hash: u64,
    palette: [f32; 512],
    patches: Vec<f32>,
    pub(super) quality: Option<f32>,
}

fn median(v: &mut [f32]) -> f32 {
    v.sort_unstable_by(f32::total_cmp);
    (v[v.len() / 2] + v[(v.len() - 1) / 2]) * 0.5
}

// Only the eight lowest frequencies on each axis enter the perceptual hash.
fn phash(gray: &GrayImage) -> u64 {
    static BASIS: LazyLock<[[f32; 32]; 8]> = LazyLock::new(|| {
        std::array::from_fn(|k| {
            std::array::from_fn(|i| {
                ((2 * i + 1) as f32 * k as f32 * std::f32::consts::PI / 64.).cos()
                    * if k == 0 {
                        std::f32::consts::FRAC_1_SQRT_2
                    } else {
                        1.
                    }
            })
        })
    });
    let small = imageops::thumbnail(gray, 32, 32);
    let mut coef = [0.; 64];
    for (x, basis) in BASIS.iter().enumerate() {
        let rows: [f32; 32] = std::array::from_fn(|i| {
            small.as_raw()[32 * i..][..32]
                .iter()
                .zip(basis)
                .map(|(&a, b)| a as f32 * b)
                .sum()
        });
        for (y, basis) in BASIS.iter().enumerate() {
            coef[y * 8 + x] = rows.iter().zip(basis).map(|(a, b)| a * b).sum();
        }
    }
    let middle = median(&mut coef.clone());
    coef.iter()
        .fold(0, |h, &x| (h << 1) | u64::from(x > middle))
}

fn palette(rgb: &RgbImage, gray: &GrayImage) -> [f32; 512] {
    // Smooth the joint Y,Cr,Cb histogram so crossing a bin edge is cheap.
    let mut hist = [0.; 512];
    for (pixel, &luma) in rgb.pixels().zip(gray.as_raw()) {
        let bin = |v: f32| (v.round() as u8 / 32) as usize;
        let cr = bin(128. + 0.713 * (pixel[0] as f32 - luma as f32));
        let cb = bin(128. + 0.564 * (pixel[2] as f32 - luma as f32));
        hist[64 * (luma as usize / 32) + 8 * cr + cb] += 1. / N as f32;
    }
    for step in [1, 8, 64] {
        hist = std::array::from_fn(|i| {
            let group = i & !(7 * step);
            let neighbor = |d| hist[group | ((i + d) & (7 * step))];
            0.6 * hist[i] + 0.2 * (neighbor(step) + neighbor(7 * step))
        });
    }
    hist
}

impl Frame {
    pub(super) fn decode(bytes: &[u8]) -> Option<Self> {
        let mut reader =
            image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Jpeg);
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(32 * 1024 * 1024);
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        reader.limits(limits);
        let rgb = reader
            .decode()
            .ok()?
            .thumbnail_exact(W as u32, H as u32)
            .into_rgb8();
        let gray = GrayImage::from_fn(W as u32, H as u32, |x, y| {
            let [r, g, b] = rgb.get_pixel(x, y).0;
            image::Luma([((299 * r as u32 + 587 * g as u32 + 114 * b as u32 + 500) / 1000) as u8])
        });
        let g = gray.as_raw();
        let mean = g.iter().map(|&v| v as f32).sum::<f32>() / N as f32;
        let var = g.iter().map(|&v| (v as f32 - mean).powi(2)).sum::<f32>() / N as f32;
        let mut sharp = 0.;
        for y in 1..H - 1 {
            for i in y * W + 1..y * W + W - 1 {
                let lap = g[i - W] as f32 + g[i + W] as f32 + g[i - 1] as f32 + g[i + 1] as f32
                    - 4. * g[i] as f32;
                sharp += lap * lap;
            }
        }
        let quality =
            (var >= 9. && mean > 4. && mean < 250.).then(|| (sharp / N as f32).ln_1p() * 0.25);
        let patches = imageops::thumbnail(&gray, 12, 9)
            .as_raw()
            .iter()
            .map(|&v| v as f32 - mean)
            .collect();
        Some(Self {
            hash: phash(&gray),
            palette: palette(&rgb, &gray),
            patches,
            quality,
            gray,
            rgb,
        })
    }

    fn distance(&self, other: &Self) -> (f32, f32) {
        let shape = (self.hash ^ other.hash).count_ones() as f32 / 24.;
        let color = self
            .palette
            .iter()
            .zip(&other.palette)
            .map(|(a, b)| (a - b).abs())
            .sum::<f32>()
            / 0.36;
        (shape, color)
    }

    fn correlated(&self, other: &Self) -> bool {
        let (mut x, mut y, mut xx, mut yy, mut xy) = (0., 0., 0., 0., 0.);
        for (&a, &b) in self.gray.as_raw().iter().zip(other.gray.as_raw()) {
            let (a, b) = (a as f64, b as f64);
            x += a;
            y += b;
            xx += a * a;
            yy += b * b;
            xy += a * b;
        }
        let n = N as f64;
        xy * n - x * y > 0.8 * ((xx * n - x * x) * (yy * n - y * y)).sqrt()
    }

    fn change(&self, other: &Self, threshold: f32) -> f32 {
        let (shape, color) = self.distance(other);
        let mut patches = self
            .patches
            .iter()
            .zip(&other.patches)
            .map(|(a, b)| (a - b).abs())
            .collect::<Vec<_>>();
        let exposure = shape < 0.5 && color > 1.4 && self.correlated(other);
        let mut score = if exposure {
            0.25 // Exposure step with stable structure.
        } else {
            0.5 * (shape + color.min(3.2))
        };
        if !exposure && median(&mut patches) < 10. {
            score = score.max(patches[patches.len() - 3] / 79.);
        }
        if score < threshold && locally_new(&self.rgb, &other.rgb) {
            1.25
        } else {
            score
        }
    }
}

// A small object can appear and disappear between two identical views.
// Discount hand jitter by allowing a two-pixel neighborhood in either direction.
fn locally_new(a: &RgbImage, b: &RgbImage) -> bool {
    let changed = a
        .pixels()
        .zip(b.pixels())
        .filter(|(p, q)| (0..3).any(|c| p[c].abs_diff(q[c]) > 20))
        .count();
    if changed == 0 || changed * 100 > N * 37 {
        return false;
    }
    for (old, new) in [(a, b), (b, a)] {
        let mut delta = vec![0u8; N];
        for (i, p) in new.pixels().enumerate() {
            let (x, y) = (i % W, i / W);
            for c in 0..3 {
                if p[c].abs_diff(old.as_raw()[3 * i + c]) < delta[i].max(1) {
                    continue;
                }
                let (mut low, mut high) = (255, 0);
                for row in y.saturating_sub(2)..=(y + 2).min(H - 1) {
                    for col in x.saturating_sub(2)..=(x + 2).min(W - 1) {
                        let v = old.as_raw()[3 * (row * W + col) + c];
                        low = low.min(v);
                        high = high.max(v);
                    }
                }
                delta[i] = delta[i]
                    .max(low.saturating_sub(p[c]))
                    .max(p[c].saturating_sub(high));
            }
        }
        for (i, rows) in delta.windows(4 * W + 5).enumerate() {
            if i % W > W - 5 {
                continue;
            }
            let sum: u32 = (0..5)
                .map(|r| {
                    rows[r * W..r * W + 5]
                        .iter()
                        .map(|&v| v as u32)
                        .sum::<u32>()
                })
                .sum();
            if sum > 77 * 25 {
                return true;
            }
        }
    }
    false
}

pub(super) fn select(frames: &[Frame], front: bool) -> Vec<usize> {
    let good: Vec<_> = (0..frames.len())
        .filter(|&i| frames[i].quality.is_some())
        .collect();
    let Some(&first) = good.first() else {
        return vec![];
    };
    let threshold = if front { 1.12 } else { 1. };
    let mut scores = vec![None; frames.len()];
    for pair in good.windows(2) {
        scores[pair[1]] = Some(frames[pair[0]].change(&frames[pair[1]], threshold));
    }
    let mut start = first;
    let mut cuts = vec![first];
    for &j in &good[1..] {
        let score = scores[j].unwrap();
        let mut nearby = (j.saturating_sub(4)..=(j + 4).min(frames.len() - 1))
            .filter(|&i| i != j)
            .filter_map(|i| scores[i])
            .collect::<Vec<_>>();
        // High motion throughout a pan is not a new shot every second.
        let cut = score >= threshold
            && (nearby.len() < 4 || score >= 1.32 * median(&mut nearby) || (front && score > 1.6));
        let drift = || {
            let (shape, color) = frames[start].distance(&frames[j]);
            let distance = 0.5 * (shape + color.min(3.2));
            let recent = scores[j - 3..=j].iter().flatten();
            if front && j - start < 30 {
                distance > threshold && recent.filter(|&&s| s > 0.6).count() >= 2
            } else {
                distance >= 0.96 * threshold
                    || (!front && recent.clone().sum::<f32>() > 0.9 * recent.count() as f32)
            }
        };
        if cut || (j - start >= 4 && drift()) {
            cuts.push(j);
            start = j;
        }
    }
    cuts.push(good.last().unwrap() + 1);
    cuts.windows(2)
        .map(|bounds| {
            let (a, b) = (bounds[0], bounds[1]);
            let mid = (a + b - 1) as f32 / 2.;
            let valid = (a..b).filter(|&i| frames[i].quality.is_some());
            let count = valid.clone().count() as f32;
            let rank = |i: usize| frames[i].quality.unwrap() - (i as f32 - mid).abs() / count;
            valid
                .rev()
                .max_by(|&i, &j| rank(i).total_cmp(&rank(j)))
                .unwrap()
        })
        .collect()
}
