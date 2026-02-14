# Reaction-Diffusion

A Gray-Scott reaction-diffusion simulator for the [Precursor](https://precursor.dev) handheld, generating emergent biological-looking patterns on the 336×536 monochrome 1-bit display.

## Features

- **Gray-Scott model** — Two-chemical reaction-diffusion with feed and kill rates
- **8 pattern presets** — Mitosis, Coral, Fingerprint, Spots, Worms, Maze, Holes, Waves
- **Live simulation** — Auto-stepping with pause/resume control
- **Adjustable speed** — 5 to 50 simulation steps per frame
- **84×114 grid** — 4x upscaled to full display resolution

## Presets

| Name | Pattern | Description |
|------|---------|-------------|
| Mitosis | Cell-like | Splitting and dividing blobs |
| Coral | Branching | Organic branching growth |
| Fingerprint | Stripes | Winding labyrinthine stripes |
| Spots | Dots | Stable isolated dots |
| Worms | Tubes | Wandering tube-like structures |
| Maze | Labyrinth | Dense maze-like paths |
| Holes | Swiss cheese | Solid with expanding holes |
| Waves | Expanding | Concentric wave fronts |

## Controls

| Key | Action |
|-----|--------|
| Up/Down | Browse presets |
| Left/Right | Adjust steps/frame in gallery |
| Enter | Start simulation / pause-resume |
| Right | Manual step (when paused) |
| Left/Menu | Return to gallery |

## Architecture

- `simulation.rs` — Gray-Scott model, Laplacian diffusion, 16.16 fixed-point, 8 presets with (f,k) parameters, grid→bitmap conversion
- `app.rs` — 2-state machine (Gallery → Running), auto-step with tick timer
- `ui.rs` — Gallery with descriptions, run-length bitmap display, step counter
- `main.rs` — Xous event loop with 500ms tick timer for auto-stepping

---

## Development

This app was developed using the methodology described in [xous-dev-toolkit](https://github.com/tbcolby/xous-dev-toolkit) — an LLM-assisted approach to Precursor app development on macOS ARM64.

---

## Author

Made by Tyler Colby — [Colby's Data Movers, LLC](https://colbysdatamovers.com)

Contact: [tyler@colbysdatamovers.com](mailto:tyler@colbysdatamovers.com) | [GitHub Issues](https://github.com/tbcolby/precursor-reaction/issues)

---

## License

Licensed under the Apache License, Version 2.0.

See [LICENSE](LICENSE) for the full text.
