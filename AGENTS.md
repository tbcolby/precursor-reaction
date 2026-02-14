# Reaction-Diffusion — Agent Evolution Report

## Agents Used
1. **ideation.md** — Gray-Scott model, parameter presets, pattern types
2. **architecture.md** — Grid simulation, timer-driven stepping, reduced resolution
3. **graphics.md** — 4x upscaling, bitmap rendering, run-length display

## New Patterns
- **Gray-Scott simulation on microcontroller**: Reduced-resolution grid (84×114) with 4x block upscaling. Balances visual quality with RISC-V performance. ~9,500 cells per Laplacian step.
- **Timer-driven simulation loop**: ticktimer alarm at 500ms drives auto-stepping. AppOp::Tick message triggers N simulation steps + redraw. Pause/resume via state flag.
- **Fixed-point concentrations**: Chemical concentrations as i32 fixed-point (0..65536 = 0.0..1.0). Reaction A*B*B requires two fp_mul calls. Clamped to valid range.
- **Parameter space presets**: Different (f, k) pairs map to visually distinct pattern types (spots, stripes, maze, etc.) in Gray-Scott parameter space.

## Metrics
| Metric | Value |
|--------|-------|
| Source files | 4 |
| Estimated LOC | ~850 |
| States | 2 |
| Grid size | 84×114 (9,576 cells) |
| Presets | 8 |
| Toolkit agents used | 3 of 12 |
