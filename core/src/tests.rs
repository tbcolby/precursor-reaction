use super::*;

const ALL: u16 = u16::MAX;

fn run(p: &Preset, w: usize, h: usize, seed: u32, blobs: usize, steps: u32) -> Sim {
    let mut s = Sim::with_size(w, h, p.params());
    s.reset(p.params(), seed, blobs);
    for _ in 0..steps {
        s.step();
    }
    s
}

#[test]
fn q_converts_ten_thousandths() {
    assert_eq!(q(10_000), 65_536);
    assert_eq!(q(2000), 13_107);
    assert_eq!(q(0), 0);
    assert_eq!(q(367), 2405);
}

#[test]
fn every_preset_develops_a_pattern() {
    // Audit: Spots and Waves died out to a blank screen and Fingerprint froze at its
    // seed. Each preset must keep between 5% and 80% of the board dark, with B
    // clearly above the draw threshold, at several points in time.
    for p in PRESETS {
        for seed in [7u32] {
            let mut s = Sim::with_size(32, 32, p.params());
            s.reset(p.params(), seed, 4);
            for t in 1..=1500u32 {
                s.step();
                if [500, 1000, 1500].contains(&t) {
                    let c = s.coverage_permille();
                    assert!((50..=800).contains(&c), "{} seed {seed} t={t}: coverage {c} permille", p.name);
                    assert!(s.max_b() > THRESHOLD * 5 / 4, "{} t={t}: B peak {}", p.name, s.max_b());
                }
            }
        }
    }
}

#[test]
fn patterns_keep_evolving_rather_than_freezing_at_the_seed() {
    // Fingerprint used to stay at its 45-cell seed. Compare the board early and late.
    for p in PRESETS {
        let early = run(p, 32, 32, 3, 4, 150);
        let late = run(p, 32, 32, 3, 4, 500);
        let differ = (0..32 * 32).filter(|&i| (early.b[i] > THRESHOLD) != (late.b[i] > THRESHOLD)).count();
        assert!(differ > 20, "{} frozen: only {differ} cells changed", p.name);
    }
}

#[test]
fn empty_world_stays_empty() {
    // A = 1, B = 0 is the trivial steady state: no spontaneous B for any preset.
    for p in PRESETS {
        let mut s = Sim::with_size(16, 16, p.params());
        for _ in 0..200 {
            s.step();
        }
        assert!(s.a.iter().all(|&a| a == ALL), "{}", p.name);
        assert!(s.b.iter().all(|&b| b == 0), "{}", p.name);
    }
}

#[test]
fn pure_diffusion_conserves_a() {
    // f = k = 0 and B = 0: only the Laplacian acts, which conserves the total.
    let none = Params { da: q(2000), db: q(1000), f: 0, k: 0 };
    let mut s = Sim::with_size(16, 12, none);
    for i in 0..16 * 12 {
        s.a[i] = ((i * 2654435761usize) >> 8) as u16;
    }
    let total = |s: &Sim| s.a.iter().map(|&v| v as i64).sum::<i64>();
    let before = total(&s);
    for _ in 0..200 {
        s.step();
    }
    // Rounding may drift a little; it must not leak or create mass.
    assert!((total(&s) - before).abs() < 16 * 12 * 40, "{} -> {}", before, total(&s));
    // And it smooths: the spread shrinks.
    let spread = |s: &Sim| *s.a.iter().max().unwrap() as i32 - *s.a.iter().min().unwrap() as i32;
    assert!(spread(&s) < 20_000);
}

#[test]
fn values_stay_in_range_with_overflow_checks_on() {
    // Debug builds trap integer overflow; hammer the extremes (all-B, all-A, noisy).
    let p = PRESETS[0].params();
    for fill in [(ALL, ALL), (0, ALL), (ALL, 0), (0, 0), (30_000, 40_000)] {
        let mut s = Sim::with_size(10, 10, p);
        for y in 0..10 {
            for x in 0..10 {
                s.set_cell(x, y, fill.0, fill.1);
            }
        }
        for _ in 0..50 {
            s.step();
        }
    }
}

#[test]
fn wraps_on_a_torus() {
    // A blob across the corner evolves exactly like the same blob moved to the middle.
    let p = PRESETS[0].params();
    let mut corner = Sim::with_size(30, 30, p);
    let mut middle = Sim::with_size(30, 30, p);
    for (dx, dy) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1), (2, 1), (1, 2)] {
        corner.set_cell((28 + dx) % 30, (28 + dy) % 30, 0, ALL);
        middle.set_cell(13 + dx, 13 + dy, 0, ALL);
    }
    for _ in 0..80 {
        corner.step();
        middle.step();
    }
    for y in 0..30 {
        for x in 0..30 {
            assert_eq!(corner.b_at((x + 15) % 30, (y + 15) % 30), middle.b_at(x, y), "({x},{y})");
        }
    }
}

#[test]
fn memory_is_fixed_and_buffers_are_reused() {
    let s0 = Sim::new(PRESETS[0].params());
    assert_eq!(s0.heap_bytes(), 4 * GRID_W * GRID_H * 2);
    assert!(s0.heap_bytes() < 80_000, "{} bytes (audit: ~172 KB peak before)", s0.heap_bytes());
    let mut s = Sim::with_size(20, 20, PRESETS[0].params());
    s.reset(PRESETS[0].params(), 1, 3);
    let ptrs = |s: &Sim| {
        let mut p = [s.a.as_ptr() as usize, s.na.as_ptr() as usize, s.b.as_ptr() as usize, s.nb.as_ptr() as usize];
        p.sort();
        p
    };
    let before = ptrs(&s);
    for _ in 0..25 {
        s.step();
    }
    assert_eq!(ptrs(&s), before, "step must swap buffers, not allocate");
}

#[test]
fn reset_is_deterministic_and_restarts() {
    let p = PRESETS[1].params();
    let mut a = Sim::with_size(24, 24, p);
    let mut b = Sim::with_size(24, 24, p);
    a.reset(p, 5, 4);
    b.reset(p, 5, 4);
    for _ in 0..30 {
        a.step();
        b.step();
    }
    assert_eq!(a.b, b.b);
    assert_eq!(a.steps(), 30);
    b.reset(p, 6, 4);
    assert_eq!(b.steps(), 0);
    let mut c = Sim::with_size(24, 24, p);
    c.reset(p, 6, 4);
    assert_eq!(b.b, c.b);
    let mut d = Sim::with_size(24, 24, p);
    d.reset(p, 5, 4);
    assert_ne!(d.b, c.b);
}

#[test]
fn snapshot_matches_threshold() {
    let mut s = Sim::with_size(5, 4, PRESETS[0].params());
    s.set_cell(1, 0, 0, THRESHOLD + 1);
    s.set_cell(2, 0, 0, THRESHOLD); // not above: stays light
    s.set_cell(4, 3, 0, ALL);
    let mut bits = Vec::new();
    s.snapshot(&mut bits);
    assert_eq!(bits.len(), 3);
    let bit = |i: usize| bits[i / 8] >> (i % 8) & 1;
    assert_eq!((bit(1), bit(2), bit(3 * 5 + 4), bit(0)), (1, 0, 1, 0));
    assert_eq!(s.coverage_permille(), 2 * 1000 / 20);
    assert!(s.on(1, 0) && !s.on(2, 0));
}

#[test]
fn diff_runs_cover_exactly_the_changed_cells() {
    let (w, h) = (9usize, 4usize);
    let mut old = vec![0u8; (w * h).div_ceil(8)];
    let mut new = old.clone();
    let set = |v: &mut Vec<u8>, i: usize| v[i / 8] |= 1 << (i % 8);
    for x in 2..6 {
        set(&mut new, x); // dark run in row 0
    }
    set(&mut new, 9 + 8); // row 1, last column
    set(&mut new, 18); // row 2, first column (must not merge with the previous cell)
    for x in 0..9 {
        set(&mut old, 27 + x); // row 3 fully dark in old, light in new
    }
    let (dark, light) = diff_runs(&old, &new, w, h);
    assert_eq!(dark, vec![(2, 0, 4), (8, 1, 1), (0, 2, 1)]);
    assert_eq!(light, vec![(0, 3, 9)]);
    assert_eq!(diff_runs(&new, &new, w, h), (vec![], vec![]));
    assert_eq!(dark_runs(&new, w, h), vec![(2, 0, 4), (8, 1, 1), (0, 2, 1)]);
}

#[test]
fn diff_applied_to_old_gives_new_on_a_live_sim() {
    let p = PRESETS[0].params();
    let mut s = Sim::with_size(30, 20, p);
    s.reset(p, 4, 5);
    let (mut old, mut new) = (Vec::new(), Vec::new());
    s.snapshot(&mut old);
    for _ in 0..40 {
        s.step();
    }
    s.snapshot(&mut new);
    let (dark, light) = diff_runs(&old, &new, 30, 20);
    let mut cells = vec![false; 600];
    for i in 0..600 {
        cells[i] = old[i / 8] >> (i % 8) & 1 == 1;
    }
    for &(x, y, n) in &dark {
        for i in 0..n {
            assert!(!cells[y * 30 + x + i]);
            cells[y * 30 + x + i] = true;
        }
    }
    for &(x, y, n) in &light {
        for i in 0..n {
            assert!(cells[y * 30 + x + i]);
            cells[y * 30 + x + i] = false;
        }
    }
    for (i, &c) in cells.iter().enumerate() {
        assert_eq!(c, new[i / 8] >> (i % 8) & 1 == 1, "cell {i}");
    }
}

#[test]
fn presets_are_sane() {
    for (i, p) in PRESETS.iter().enumerate() {
        assert!((100..800).contains(&p.f) && (400..700).contains(&p.k), "{}", p.name);
        assert!(PRESETS[i + 1..].iter().all(|o| o.name != p.name));
        // Da is twice Db (Pearson), within rounding.
        assert!((p.params().da - 2 * p.params().db).abs() <= 1);
    }
}
