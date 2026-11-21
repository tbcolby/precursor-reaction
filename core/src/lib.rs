//! Pure Gray-Scott reaction-diffusion for the Precursor app. Integer maths
//! only, no Xous dependencies; everything runs under `cargo test`.
//!
//! ```text
//! A' = A + Da lap(A) - A B^2 + f (1 - A)
//! B' = B + Db lap(B) + A B^2 - (f + k) B
//! ```
//!
//! Concentrations are `u16` in Q0.16 (65535 is 1.0). The four grids (A, B and
//! their next-step buffers) are allocated once and swapped, so a step does no
//! allocation, and the inner loop has no `%` (audit: it allocated 76 KB and
//! did eight modulo operations per cell, per step).

use precursor_appkit_core::entropy::{below, SimRng};

/// Default grid: 4x4-pixel cells, 336 x 416 px.
pub const GRID_W: usize = 84;
pub const GRID_H: usize = 104;
/// A cell is drawn dark when B exceeds this (Q0.16, about 0.2; steady-state
/// B peaks are 0.3 to 0.45, so edges don't flicker as they did at 0.25).
pub const THRESHOLD: u16 = 13_107;
/// Display steps per frame limits (the shell also time-boxes each frame).
pub const STEPS_MIN: u32 = 5;
pub const STEPS_MAX: u32 = 50;

const ONE: i32 = 1 << 16;
const MAX: i32 = u16::MAX as i32;

/// Value `n / 10000` in Q16.16 (for diffusion and rates).
pub const fn q(ten_thousandths: i32) -> i32 { ((ten_thousandths as i64 * ONE as i64 + 5000) / 10_000) as i32 }

/// Reaction parameters in Q16.16.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Params {
    pub da: i32,
    pub db: i32,
    pub f: i32,
    pub k: i32,
}

/// Named (f, k) pairs; feed and kill in ten-thousandths.
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub desc: &'static str,
    pub f: i32,
    pub k: i32,
}

impl Preset {
    /// Standard diffusion (Pearson 1993: Da = 0.2, Db = 0.1, dt = 1).
    pub fn params(&self) -> Params { Params { da: q(2000), db: q(1000), f: q(self.f), k: q(self.k) } }
}

/// Presets verified by `tests::every_preset_develops_a_pattern`.
pub const PRESETS: &[Preset] = &[
    Preset { name: "Mitosis", desc: "Cell-like splitting", f: 367, k: 649 },
    Preset { name: "Coral", desc: "Branching growth", f: 545, k: 620 },
    Preset { name: "Fingerprint", desc: "Winding stripes", f: 370, k: 600 },
    Preset { name: "Spots", desc: "Stable dots", f: 340, k: 630 },
    Preset { name: "Worms", desc: "Wandering tubes", f: 780, k: 610 },
    Preset { name: "Maze", desc: "Labyrinthine paths", f: 290, k: 570 },
    Preset { name: "Holes", desc: "Swiss cheese pattern", f: 390, k: 580 },
    Preset { name: "Waves", desc: "Broad bands", f: 300, k: 550 },
];

/// The simulation: persistent double buffers on a torus.
pub struct Sim {
    w: usize,
    h: usize,
    a: Vec<u16>,
    b: Vec<u16>,
    na: Vec<u16>,
    nb: Vec<u16>,
    params: Params,
    steps: u32,
}

impl Sim {
    /// Fresh grid (A = 1, B = 0) of `w` x `h` cells; both at least 3.
    pub fn with_size(w: usize, h: usize, params: Params) -> Self {
        let (w, h) = (w.max(3), h.max(3));
        let n = w * h;
        Self { w, h, a: vec![u16::MAX; n], b: vec![0; n], na: vec![0; n], nb: vec![0; n], params, steps: 0 }
    }

    pub fn new(params: Params) -> Self { Self::with_size(GRID_W, GRID_H, params) }

    pub fn width(&self) -> usize { self.w }

    pub fn height(&self) -> usize { self.h }

    pub fn steps(&self) -> u32 { self.steps }

    pub fn params(&self) -> Params { self.params }

    /// Heap held by the four grids (constant for the life of the sim).
    pub fn heap_bytes(&self) -> usize { 4 * self.w * self.h * core::mem::size_of::<u16>() }

    /// Restart with `params`: clear the grid and seed `blobs` random 4x4 squares of B.
    pub fn reset(&mut self, params: Params, seed: u32, blobs: usize) {
        self.params = params;
        self.steps = 0;
        self.a.fill(u16::MAX);
        self.b.fill(0);
        let mut rng = SimRng::new(seed);
        let mut below = |n: usize| below(&mut rng, n as u32).unwrap_or(0) as usize;
        for _ in 0..blobs.max(1) {
            let (x, y) = (below(self.w), below(self.h));
            for dy in 0..4 {
                for dx in 0..4 {
                    let i = ((y + dy) % self.h) * self.w + (x + dx) % self.w;
                    self.b[i] = u16::MAX;
                    self.a[i] = 0;
                }
            }
        }
    }

    /// One time step. Allocation-free; no division or modulo in the loops.
    pub fn step(&mut self) {
        let (w, h) = (self.w, self.h);
        let Params { da, db, f, k } = self.params;
        let fk = f + k;
        for y in 0..h {
            let up = (if y == 0 { h - 1 } else { y - 1 }) * w;
            let down = (if y + 1 == h { 0 } else { y + 1 }) * w;
            let row = y * w;
            for x in 0..w {
                let l = if x == 0 { w - 1 } else { x - 1 };
                let r = if x + 1 == w { 0 } else { x + 1 };
                let i = row + x;
                let (a, b) = (self.a[i] as i32, self.b[i] as i32);
                let lap_a = self.a[up + x] as i32 + self.a[down + x] as i32 + self.a[row + l] as i32 + self.a[row + r] as i32 - 4 * a;
                let lap_b = self.b[up + x] as i32 + self.b[down + x] as i32 + self.b[row + l] as i32 + self.b[row + r] as i32 - 4 * b;
                let bb = ((b as u32 * b as u32) + (1 << 15)) >> 16; // < 2^32, no overflow
                let abb = ((a as u32 * bb) + (1 << 15)) >> 16;
                let abb = abb as i32;
                let na = a + mul(da, lap_a) - abb + mul(f, MAX - a);
                let nb = b + mul(db, lap_b) + abb - mul(fk, b);
                self.na[i] = na.clamp(0, MAX) as u16;
                self.nb[i] = nb.clamp(0, MAX) as u16;
            }
        }
        core::mem::swap(&mut self.a, &mut self.na);
        core::mem::swap(&mut self.b, &mut self.nb);
        self.steps += 1;
    }

    /// Set cell `(x, y)` to the given A and B values (Q0.16).
    pub fn set_cell(&mut self, x: usize, y: usize, a: u16, b: u16) {
        let i = y * self.w + x;
        self.a[i] = a;
        self.b[i] = b;
    }

    /// Raw B value of cell `(x, y)`.
    pub fn b_at(&self, x: usize, y: usize) -> u16 { self.b[y * self.w + x] }

    /// Raw A value of cell `(x, y)`.
    pub fn a_at(&self, x: usize, y: usize) -> u16 { self.a[y * self.w + x] }

    /// True where the cell is drawn dark.
    pub fn on(&self, x: usize, y: usize) -> bool { self.b[y * self.w + x] > THRESHOLD }

    /// Fraction of dark cells in permille.
    pub fn coverage_permille(&self) -> usize { self.b.iter().filter(|&&v| v > THRESHOLD).count() * 1000 / self.b.len() }

    /// Largest B anywhere (Q0.16).
    pub fn max_b(&self) -> u16 { self.b.iter().copied().max().unwrap_or(0) }

    /// Write the current dark/light state into `bits` (one bit per cell,
    /// row-major, `ceil(w*h/8)` bytes).
    pub fn snapshot(&self, bits: &mut Vec<u8>) {
        bits.clear();
        bits.resize((self.w * self.h).div_ceil(8), 0);
        for (i, &v) in self.b.iter().enumerate() {
            if v > THRESHOLD {
                bits[i / 8] |= 1 << (i % 8);
            }
        }
    }
}

/// `(x * c) >> 16` rounded, for a Q16.16 constant `c` and a plain integer `x`.
fn mul(c: i32, x: i32) -> i32 { (((c as i64) * (x as i64) + (1 << 15)) >> 16) as i32 }

/// Horizontal runs as `(x, y, len)`.
pub type Runs = Vec<(usize, usize, usize)>;

/// Horizontal runs of cells that changed between two snapshots, as
/// `(x, y, len)` triples, split into `(became_dark, became_light)`. The shell
/// fills each list with one batched GAM call, so a frame costs only what
/// changed, not the whole board.
pub fn diff_runs(old: &[u8], new: &[u8], w: usize, h: usize) -> (Runs, Runs) {
    let bit = |v: &[u8], i: usize| v.get(i / 8).is_some_and(|b| b >> (i % 8) & 1 == 1);
    let (mut dark, mut light) = (Vec::new(), Vec::new());
    for y in 0..h {
        let mut x = 0;
        while x < w {
            let i = y * w + x;
            let (o, n) = (bit(old, i), bit(new, i));
            if o == n {
                x += 1;
                continue;
            }
            let start = x;
            while x < w && bit(old, y * w + x) == o && bit(new, y * w + x) == n {
                x += 1;
            }
            let list = if n { &mut dark } else { &mut light };
            list.push((start, y, x - start));
        }
    }
    (dark, light)
}

/// Horizontal runs of dark cells in a snapshot (for a full redraw).
pub fn dark_runs(bits: &[u8], w: usize, h: usize) -> Runs {
    diff_runs(&vec![0; bits.len()], bits, w, h).0
}

#[cfg(test)]
mod tests;
