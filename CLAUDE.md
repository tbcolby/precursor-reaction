# Reaction-Diffusion — Build Notes

## What This Is
Gray-Scott reaction-diffusion simulator for Precursor. Two chemicals interact and diffuse, producing emergent patterns.

## Key Decisions
- **Reduced grid (84×114)**: Full 336×456 would be too slow on 100MHz RISC-V. Grid is 1/4 resolution, upscaled 4x for display. Each cell = 4×4 pixel block.
- **16.16 fixed-point**: All concentrations and parameters in fixed-point. Feed/kill rates in thousandths via fpf() helper.
- **Wrapping boundaries**: Grid edges wrap (torus topology) for clean patterns without edge artifacts.
- **Tick-based auto-step**: 500ms timer fires Tick message, runs steps_per_frame iterations, refreshes display. Pause/resume via Enter.
- **Threshold binarization**: B > 0.25 → black pixel. Good contrast for 1-bit display.
- **8 parameter presets**: Each (f, k) pair produces a distinct pattern type. Values chosen from known Gray-Scott parameter space.

## Architecture
- 2 states: Gallery, Running
- Simulation state in Grid struct (separate from app)
- Timer-driven auto-step pattern — reusable for any real-time simulation
