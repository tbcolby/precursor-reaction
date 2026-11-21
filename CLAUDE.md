# Reaction build notes

- Engine in `core/src/lib.rs`: Q0.16 `u16` grids, two buffers swapped per step, no `%`. Debug tests catch overflow (`b*b` must be computed in `u32`, not `i32`).
- Presets were tuned with an ignored exploration test over 48x48 grids; keep `every_preset_develops_a_pattern` green when changing them.
- The shell time-boxes each frame to 150 ms (ticktimer) and draws only changed cells (`diff_runs`). Pump runs only when foreground and `App::animating()`.
- Seeds come from the TRNG (cosmetic), through `SimRng`.
- Tests: `cd core && cargo test` (the preset test takes a while in debug; use `--release` for speed).
