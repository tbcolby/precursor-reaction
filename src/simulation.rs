//! Gray-Scott reaction-diffusion simulation.
//!
//! Two chemicals A and B interact:
//!   A + 2B → 3B  (reaction)
//!   A replenished at rate f (feed)
//!   B removed at rate f+k (kill)
//!   Both diffuse: Da for A, Db for B (Da > Db)
//!
//! All math in fixed-point (16.16) to avoid floating-point.

extern crate alloc;
use alloc::vec::Vec;

const FP_SHIFT: i32 = 16;
const FP_ONE: i32 = 1 << FP_SHIFT;

fn fp_mul(a: i32, b: i32) -> i32 {
    ((a as i64 * b as i64) >> FP_SHIFT) as i32
}

/// Simulation parameters.
#[derive(Debug, Clone, Copy)]
pub struct Params {
    pub da: i32,   // Diffusion rate A (FP)
    pub db: i32,   // Diffusion rate B (FP)
    pub f: i32,    // Feed rate (FP)
    pub k: i32,    // Kill rate (FP)
}

/// Grid dimensions (smaller for performance on RISC-V).
pub const GRID_W: usize = 84;  // 336/4
pub const GRID_H: usize = 114; // ~456/4

/// Simulation state: two grids of fixed-point values.
pub struct Grid {
    pub a: Vec<i32>,   // Chemical A concentration (0..FP_ONE)
    pub b: Vec<i32>,   // Chemical B concentration (0..FP_ONE)
    pub width: usize,
    pub height: usize,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        let mut a = alloc::vec![FP_ONE; size]; // A starts at 1.0
        let b = alloc::vec![0i32; size];       // B starts at 0.0
        Self { a, b, width, height }
    }

    /// Seed B in a square region at center.
    pub fn seed_center(&mut self) {
        let cx = self.width / 2;
        let cy = self.height / 2;
        let size = 5;
        for dy in 0..size {
            for dx in 0..size {
                let x = cx - size / 2 + dx;
                let y = cy - size / 2 + dy;
                if x < self.width && y < self.height {
                    let idx = y * self.width + x;
                    self.b[idx] = FP_ONE;
                    self.a[idx] = 0;
                }
            }
        }
    }

    /// Seed B in multiple random-ish spots.
    pub fn seed_scattered(&mut self, seed: u32) {
        let mut rng = seed;
        for _ in 0..8 {
            rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
            let x = ((rng >> 16) as usize) % self.width;
            rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
            let y = ((rng >> 16) as usize) % self.height;
            for dy in 0..3 {
                for dx in 0..3 {
                    let px = (x + dx).min(self.width - 1);
                    let py = (y + dy).min(self.height - 1);
                    let idx = py * self.width + px;
                    self.b[idx] = FP_ONE;
                    self.a[idx] = 0;
                }
            }
        }
    }

    /// Run one simulation step.
    pub fn step(&mut self, params: &Params) {
        let w = self.width;
        let h = self.height;
        let size = w * h;

        // Allocate next-state buffers
        let mut na = alloc::vec![0i32; size];
        let mut nb = alloc::vec![0i32; size];

        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let a = self.a[idx];
                let b = self.b[idx];

                // Laplacian with wrapping boundary
                let up    = self.a[((y + h - 1) % h) * w + x];
                let down  = self.a[((y + 1) % h) * w + x];
                let left  = self.a[y * w + (x + w - 1) % w];
                let right = self.a[y * w + (x + 1) % w];
                let lap_a = up + down + left + right - 4 * a;

                let up_b    = self.b[((y + h - 1) % h) * w + x];
                let down_b  = self.b[((y + 1) % h) * w + x];
                let left_b  = self.b[y * w + (x + w - 1) % w];
                let right_b = self.b[y * w + (x + 1) % w];
                let lap_b = up_b + down_b + left_b + right_b - 4 * b;

                // Reaction term: A*B*B
                let abb = fp_mul(a, fp_mul(b, b));

                // Update equations:
                // A' = A + Da*lap_A - A*B*B + f*(1-A)
                // B' = B + Db*lap_B + A*B*B - (f+k)*B
                let new_a = a + fp_mul(params.da, lap_a) - abb + fp_mul(params.f, FP_ONE - a);
                let new_b = b + fp_mul(params.db, lap_b) + abb - fp_mul(params.f + params.k, b);

                na[idx] = new_a.max(0).min(FP_ONE);
                nb[idx] = new_b.max(0).min(FP_ONE);
            }
        }

        self.a = na;
        self.b = nb;
    }

    /// Convert to 1-bit bitmap (4x upscaled to display size).
    /// Pixel is black where B > threshold.
    pub fn to_bitmap(&self, threshold: i32) -> Vec<u8> {
        let disp_w = self.width * 4;
        let disp_h = self.height * 4;
        let row_bytes = disp_w / 8;
        let mut bitmap = alloc::vec![0u8; row_bytes * disp_h];

        for gy in 0..self.height {
            for gx in 0..self.width {
                let idx = gy * self.width + gx;
                if self.b[idx] > threshold {
                    // Fill 4x4 block
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let px = gx * 4 + dx;
                            let py = gy * 4 + dy;
                            let bit_idx = py * disp_w + px;
                            bitmap[bit_idx / 8] |= 0x80 >> (bit_idx % 8);
                        }
                    }
                }
            }
        }

        bitmap
    }
}

/// Named presets with different (f, k) values producing different patterns.
#[derive(Debug, Clone, Copy)]
pub struct Preset {
    pub name: &'static str,
    pub f: i32,    // Feed rate (FP 16.16)
    pub k: i32,    // Kill rate (FP 16.16)
    pub desc: &'static str,
}

/// Helper: fixed-point from thousandths.
const fn fpf(thousandths: i32) -> i32 {
    (thousandths as i64 * FP_ONE as i64 / 1000) as i32
}

pub const PRESETS: &[Preset] = &[
    Preset { name: "Mitosis",      f: fpf(37), k: fpf(60), desc: "Cell-like splitting" },
    Preset { name: "Coral",        f: fpf(55), k: fpf(62), desc: "Branching growth" },
    Preset { name: "Fingerprint",  f: fpf(35), k: fpf(65), desc: "Winding stripes" },
    Preset { name: "Spots",        f: fpf(30), k: fpf(63), desc: "Stable dots" },
    Preset { name: "Worms",        f: fpf(78), k: fpf(61), desc: "Wandering tubes" },
    Preset { name: "Maze",         f: fpf(29), k: fpf(57), desc: "Labyrinthine paths" },
    Preset { name: "Holes",        f: fpf(39), k: fpf(58), desc: "Swiss cheese pattern" },
    Preset { name: "Waves",        f: fpf(14), k: fpf(45), desc: "Expanding wavefronts" },
];

/// Standard diffusion rates.
pub fn default_params(preset: &Preset) -> Params {
    Params {
        da: fpf(200),  // 0.2 — A diffuses faster
        db: fpf(100),  // 0.1 — B diffuses slower
        f: preset.f,
        k: preset.k,
    }
}
