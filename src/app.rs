//! Reaction-diffusion shell: keys, time-boxed stepping, changed-cell drawing.
//! The Gray-Scott engine, presets and diffing are in `reaction-core`.

use gam::menu::Point;
use gam::PixelColor;
use precursor_appkit::keys::Key;
use precursor_appkit::layout::ListState;
use precursor_appkit::rng::Trng;
use precursor_appkit::screen::Screen;
use reaction_core::{dark_runs, diff_runs, Sim, GRID_H, GRID_W, PRESETS, STEPS_MAX, STEPS_MIN};

/// Pixels per cell edge.
const CELL: isize = 4;
/// Stop stepping a frame after this long so keys stay responsive.
const FRAME_BUDGET_MS: u64 = 150;
/// Random B seeds per (re)start.
const BLOBS: usize = 8;

#[derive(PartialEq, Eq)]
pub enum Action {
    Stay,
    Leave,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Gallery,
    Running,
}

pub struct App {
    screen: Screen,
    trng: Trng,
    tt: ticktimer_server::Ticktimer,
    view: View,
    list: ListState,
    visible: usize,
    steps_per_frame: u32,
    sim: Sim,
    preset: usize,
    paused: bool,
    /// Dark/light state currently on screen (for changed-cell drawing).
    shown: Vec<u8>,
    scratch: Vec<u8>,
}

impl App {
    pub fn new(screen: Screen, trng: Trng) -> Self {
        let sim = Sim::new(PRESETS[0].params());
        Self {
            screen,
            trng,
            tt: ticktimer_server::Ticktimer::new().expect("reaction: no ticktimer"),
            view: View::Gallery,
            list: ListState::default(),
            visible: 1,
            steps_per_frame: 10,
            sim,
            preset: 0,
            paused: false,
            shown: Vec::new(),
            scratch: Vec::new(),
        }
    }

    pub fn screen(&self) -> &Screen { &self.screen }

    /// True while the simulation is stepping (the pump runs only then).
    pub fn animating(&self) -> bool { self.view == View::Running && !self.paused }

    fn seed(&mut self) -> u32 {
        // Cosmetic randomness only; fall back to uptime rather than fail.
        self.trng.try_u32().unwrap_or_else(|_| self.tt.elapsed_ms() as u32)
    }

    fn start(&mut self, preset: usize) {
        self.preset = preset;
        let seed = self.seed();
        self.sim.reset(PRESETS[preset].params(), seed, BLOBS);
        self.paused = false;
        self.shown.clear();
        self.view = View::Running;
    }

    pub fn on_key(&mut self, key: Key) -> Action {
        match self.view {
            View::Gallery => match key {
                Key::Up => self.list.step(-1, PRESETS.len(), self.visible),
                Key::Down => self.list.step(1, PRESETS.len(), self.visible),
                Key::Left => self.steps_per_frame = self.steps_per_frame.saturating_sub(5).max(STEPS_MIN),
                Key::Right => self.steps_per_frame = (self.steps_per_frame + 5).min(STEPS_MAX),
                Key::Enter => self.start(self.list.selected),
                k if k.is_back() => return Action::Leave,
                _ => {}
            },
            View::Running => match key {
                Key::Enter => self.paused = !self.paused,
                // Step a batch by hand only while paused.
                Key::Right if self.paused => self.run_steps(),
                Key::Up => self.steps_per_frame = (self.steps_per_frame + 5).min(STEPS_MAX),
                Key::Down => self.steps_per_frame = self.steps_per_frame.saturating_sub(5).max(STEPS_MIN),
                Key::F(1) | Key::Char('r') => self.start(self.preset),
                k if k.is_back() => self.view = View::Gallery,
                _ => {}
            },
        }
        Action::Stay
    }

    pub fn on_foreground(&mut self) {
        self.screen.refresh_size();
        self.shown.clear();
    }

    /// Run up to `steps_per_frame` steps, stopping early at the time budget.
    fn run_steps(&mut self) {
        let start = self.tt.elapsed_ms();
        for _ in 0..self.steps_per_frame {
            self.sim.step();
            if self.tt.elapsed_ms() - start >= FRAME_BUDGET_MS {
                break;
            }
        }
    }

    pub fn on_tick(&mut self) {
        if !self.animating() {
            return;
        }
        self.run_steps();
        self.draw_cells(false);
        self.draw_status();
        self.screen.flush();
    }

    fn origin_x(&self) -> isize { ((self.screen.size().x - GRID_W as isize * CELL) / 2).max(0) }

    fn run_rects(&self, runs: &[(usize, usize, usize)]) -> Vec<(Point, Point)> {
        let x0 = self.origin_x();
        runs.iter()
            .map(|&(x, y, len)| {
                let tl = Point::new(x0 + x as isize * CELL, y as isize * CELL);
                (tl, Point::new(tl.x + len as isize * CELL - 1, tl.y + CELL - 1))
            })
            .collect()
    }

    /// Draw only the cells that changed since the last frame (everything dark
    /// if `full`, which the caller has cleared the canvas for).
    fn draw_cells(&mut self, full: bool) {
        let mut now = core::mem::take(&mut self.scratch);
        self.sim.snapshot(&mut now);
        if full || self.shown.len() != now.len() {
            self.screen.fill_rects(self.run_rects(&dark_runs(&now, GRID_W, GRID_H)), PixelColor::Dark);
        } else {
            let (dark, light) = diff_runs(&self.shown, &now, GRID_W, GRID_H);
            self.screen.fill_rects(self.run_rects(&dark), PixelColor::Dark);
            self.screen.fill_rects(self.run_rects(&light), PixelColor::Light);
        }
        self.scratch = core::mem::replace(&mut self.shown, now);
    }

    fn draw_status(&self) {
        let state = if self.paused { "paused" } else { "running" };
        self.screen.footer(&format!(
            "{} {} x{}  ⏎ {}  ↑↓ speed  F1 reseed  ⌫ back",
            PRESETS[self.preset].name,
            self.sim.steps(),
            self.steps_per_frame,
            state
        ));
    }

    pub fn draw(&mut self) {
        self.screen.clear();
        match self.view {
            View::Gallery => {
                let top = self.screen.header(&format!("Reaction  speed {}", self.steps_per_frame));
                let bottom = self.screen.footer("↑↓ pick  ←→ speed  ⏎ run  ⌫ quit");
                let items: Vec<String> = PRESETS.iter().map(|p| format!("{}: {}", p.name, p.desc)).collect();
                self.visible = self.screen.list(top, bottom, &items, &self.list);
            }
            View::Running => {
                self.draw_cells(true);
                self.draw_status();
            }
        }
        self.screen.flush();
    }
}
