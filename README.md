# precursor-reaction

A Gray-Scott reaction-diffusion simulator for [Precursor](https://precursor.dev): eight presets grow spots, stripes and mazes on an 84x104 grid of 4-pixel cells.

## How it works

```
A' = A + Da lap(A) - A B^2 + f (1 - A)        Da = 0.2, Db = 0.1, dt = 1
B' = B + Db lap(B) + A B^2 - (f + k) B
```

- Concentrations are 16-bit fixed point (Q0.16); everything is integer. A cell is drawn dark where B is above about 0.2.
- The grid is a torus. Four 16-bit grids (A, B and their next-step buffers) are allocated once and swapped: about 70 KB, no allocation per step (an earlier version allocated 76 KB per step and held about 172 KB).
- The inner loop has no `%` or division; borders are handled with a branch.
- Each start seeds eight random 4x4 blobs of B from the TRNG (cosmetic randomness only). F1 or R re-seeds.
- Only cells that changed since the last frame are redrawn, as batched rectangles.
- Each frame steps up to the chosen number of steps (5 to 50) but stops after about 150 ms so keys stay responsive; the step counter shows what was actually done.
- The pump runs only while the app is in front and the simulation is running (not paused, not in the preset list).

## Presets

Retuned with the host test harness (the old Spots and Waves faded to a blank screen and Fingerprint stayed frozen at its seed). `tests::every_preset_develops_a_pattern` keeps each between 5 % and 80 % dark from step 500 to 2000, and `patterns_keep_evolving_rather_than_freezing_at_the_seed` checks they keep changing.

| Name | f | k | Character |
|---|---|---|---|
| Mitosis | 0.0367 | 0.0649 | Cell-like splitting |
| Coral | 0.0545 | 0.0620 | Branching growth |
| Fingerprint | 0.0370 | 0.0600 | Winding stripes |
| Spots | 0.0340 | 0.0630 | Stable dots |
| Worms | 0.0780 | 0.0610 | Wandering tubes (slow to develop) |
| Maze | 0.0290 | 0.0570 | Labyrinthine paths |
| Holes | 0.0390 | 0.0580 | Swiss cheese |
| Waves | 0.0300 | 0.0550 | Broad bands |

"Waves" is no longer an expanding wavefront; it settles into broad bands.

## Keys

| Screen | Keys |
|---|---|
| Presets | Up/Down pick, Left/Right steps per frame, Enter run, Backspace or F4 quit |
| Running | Enter pause/resume, Right step one batch (paused only), Up/Down steps per frame, F1 or R re-seed, Backspace or F4 back |

The menu key (centre of the D-pad) is consumed by Xous and never reaches the app.

## Storage

None. Nothing is saved.

## Limitations

- Frame rate depends on the device CPU; the 150 ms frame budget has not been measured on hardware, so the steps-per-frame setting is an upper bound. Renode capture not yet run: `capture.py` is written but not executed; verification so far is the hosted build, clippy, lint and host tests.
- Slow presets (Worms) take a few thousand steps to fill the board.
- Output is a hard threshold, not dithered.

## Building

```bash
bin/integrate --xous-root ~/xous-core --grade ~/Dev/precursor/precursor-reaction
```

Host tests alone: `cd core && cargo test`.

## Layout

```
core/src/lib.rs     Gray-Scott engine, presets, snapshot and changed-cell runs
core/src/tests.rs   preset behaviour, steady state, diffusion conservation, torus, memory, diff
src/main.rs, app.rs GAM registration, pump control, time-boxed stepping, drawing
capture.py          Renode capture sequence (not yet run)
```

## Author

Tyler Colby, [Colby's Data Movers, LLC](https://colbysdatamovers.com). Licensed under the Apache License, Version 2.0 (see [LICENSE](LICENSE)).
