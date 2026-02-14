//! State machine for Reaction-Diffusion.
//!
//! States:
//!   Gallery   — choose a preset (f, k) pair
//!   Running   — simulation running, display updates periodically

extern crate alloc;
use alloc::vec::Vec;
use alloc::format;

use crate::simulation::{self, Grid, Params, GRID_W, GRID_H};

const KEY_UP: char = '\u{F700}';
const KEY_DOWN: char = '\u{F701}';
const KEY_LEFT: char = '\u{F702}';
const KEY_RIGHT: char = '\u{F703}';
const KEY_ENTER: char = '\u{000D}';
const KEY_MENU: char = '\u{2234}';

const FP_ONE: i32 = 1 << 16;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppState {
    Gallery,
    Running,
}

pub struct ReactionApp {
    pub state: AppState,
    pub needs_redraw: bool,

    pub cursor: usize,
    pub steps_per_frame: i32,

    // Simulation
    pub grid: Option<Grid>,
    pub params: Option<Params>,
    pub total_steps: i32,

    // Display bitmap
    pub bitmap: Vec<u8>,

    // Auto-step flag
    pub auto_running: bool,
}

impl ReactionApp {
    pub fn new() -> Self {
        Self {
            state: AppState::Gallery,
            needs_redraw: true,
            cursor: 0,
            steps_per_frame: 10,
            grid: None,
            params: None,
            total_steps: 0,
            bitmap: Vec::new(),
            auto_running: false,
        }
    }

    fn start_simulation(&mut self) {
        let preset = &simulation::PRESETS[self.cursor];
        let params = simulation::default_params(preset);
        let mut grid = Grid::new(GRID_W, GRID_H);
        grid.seed_center();
        self.grid = Some(grid);
        self.params = Some(params);
        self.total_steps = 0;
        self.auto_running = true;
        self.run_steps();
    }

    fn run_steps(&mut self) {
        if let (Some(grid), Some(params)) = (&mut self.grid, &self.params) {
            for _ in 0..self.steps_per_frame {
                grid.step(params);
            }
            self.total_steps += self.steps_per_frame;
            // Threshold at 0.25 for binarization
            self.bitmap = grid.to_bitmap(FP_ONE / 4);
        }
    }

    pub fn handle_key(&mut self, key: char) -> bool {
        self.needs_redraw = true;
        match self.state {
            AppState::Gallery => self.handle_gallery(key),
            AppState::Running => self.handle_running(key),
        }
    }

    fn handle_gallery(&mut self, key: char) -> bool {
        match key {
            KEY_MENU => return false,
            KEY_UP => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                }
            }
            KEY_DOWN => {
                if self.cursor < simulation::PRESETS.len() - 1 {
                    self.cursor += 1;
                }
            }
            KEY_LEFT | KEY_RIGHT => {
                let delta = if key == KEY_RIGHT { 5 } else { -5 };
                self.steps_per_frame = (self.steps_per_frame + delta).max(5).min(50);
            }
            KEY_ENTER => {
                self.start_simulation();
                self.state = AppState::Running;
            }
            _ => {}
        }
        true
    }

    fn handle_running(&mut self, key: char) -> bool {
        match key {
            KEY_MENU | KEY_LEFT => {
                self.auto_running = false;
                self.state = AppState::Gallery;
            }
            KEY_ENTER => {
                // Toggle auto-step
                self.auto_running = !self.auto_running;
            }
            KEY_RIGHT => {
                // Manual single step batch
                self.run_steps();
            }
            _ => {}
        }
        true
    }

    /// Called from main loop on timer tick.
    pub fn tick(&mut self) {
        if self.auto_running && self.state == AppState::Running {
            self.run_steps();
            self.needs_redraw = true;
        }
    }
}
