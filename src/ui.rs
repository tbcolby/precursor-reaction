//! UI rendering for Reaction-Diffusion.

extern crate alloc;
use alloc::format;
use alloc::string::String;

use gam::{Gam, Point, Line, TextView, TextBounds, GlyphStyle};

use crate::app::{ReactionApp, AppState};
use crate::simulation;

const SCREEN_W: i16 = 336;
const HEADER_H: i16 = 30;
const FOOTER_Y: i16 = 490;
const DISP_W: i32 = 336; // GRID_W * 4

fn draw_header(gam: &Gam, title: &str) {
    gam.draw_rectangle(Point::new(0, 0), Point::new(SCREEN_W, HEADER_H)).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, 2), Point::new(SCREEN_W - 8, HEADER_H)),
    );
    tv.style = GlyphStyle::Bold;
    tv.invert = true;
    tv.text = String::from(title);
    gam.post_textview(&mut tv).ok();
}

fn draw_footer(gam: &Gam, text: &str) {
    gam.draw_line(Line::new(Point::new(0, FOOTER_Y), Point::new(SCREEN_W, FOOTER_Y))).ok();
    let mut tv = TextView::new(
        TextBounds::BoundingBox(Point::new(8, FOOTER_Y + 4), Point::new(SCREEN_W - 8, FOOTER_Y + 40)),
    );
    tv.style = GlyphStyle::Small;
    tv.text = String::from(text);
    gam.post_textview(&mut tv).ok();
}

pub fn draw(gam: &Gam, app: &ReactionApp) {
    gam.clear().ok();

    match app.state {
        AppState::Gallery => draw_gallery(gam, app),
        AppState::Running => draw_running(gam, app),
    }

    gam.redraw().ok();
}

fn draw_gallery(gam: &Gam, app: &ReactionApp) {
    draw_header(gam, "Reaction-Diffusion");

    let start_y: i16 = 42;
    let line_h: i16 = 42;

    for (i, preset) in simulation::PRESETS.iter().enumerate() {
        let y = start_y + (i as i16) * line_h;
        let selected = i == app.cursor;

        if selected {
            gam.draw_rectangle(
                Point::new(4, y - 2),
                Point::new(SCREEN_W - 4, y + line_h - 6),
            ).ok();
        }

        let label = format!("{}: {}", preset.name, preset.desc);

        let mut tv = TextView::new(
            TextBounds::BoundingBox(
                Point::new(12, y),
                Point::new(SCREEN_W - 12, y + line_h),
            ),
        );
        tv.style = GlyphStyle::Regular;
        if selected { tv.invert = true; }
        tv.text = label;
        gam.post_textview(&mut tv).ok();
    }

    let info_y = start_y + (simulation::PRESETS.len() as i16) * line_h + 8;
    let mut tv = TextView::new(
        TextBounds::BoundingBox(
            Point::new(12, info_y),
            Point::new(SCREEN_W - 12, info_y + 40),
        ),
    );
    tv.style = GlyphStyle::Small;
    tv.text = format!("Steps/frame: {} (Left/Right)", app.steps_per_frame);
    gam.post_textview(&mut tv).ok();

    draw_footer(gam, "Enter: start  Menu: quit");
}

fn draw_running(gam: &Gam, app: &ReactionApp) {
    let preset = &simulation::PRESETS[app.cursor];
    let status = if app.auto_running { "RUN" } else { "PAUSE" };
    let title = format!("{} step={} [{}]", preset.name, app.total_steps, status);
    draw_header(gam, &title);

    // Render bitmap
    let content_y: i16 = HEADER_H + 2;
    let row_bytes = (DISP_W / 8) as usize;
    let disp_h = simulation::GRID_H * 4;

    for py in 0..disp_h {
        let screen_y = content_y + py as i16;
        if screen_y >= FOOTER_Y { break; }

        let row_start = py * row_bytes;
        let mut x = 0i16;
        while (x as i32) < DISP_W {
            let byte_idx = row_start + (x as usize / 8);
            if byte_idx >= app.bitmap.len() { break; }
            let byte = app.bitmap[byte_idx];
            let bit = 7 - (x as usize % 8);

            if (byte >> bit) & 1 == 1 {
                let run_start = x;
                while (x as i32) < DISP_W {
                    let bi = row_start + (x as usize / 8);
                    if bi >= app.bitmap.len() { break; }
                    let b = app.bitmap[bi];
                    let bt = 7 - (x as usize % 8);
                    if (b >> bt) & 1 == 0 { break; }
                    x += 1;
                }
                gam.draw_line(Line::new(
                    Point::new(run_start, screen_y),
                    Point::new(x - 1, screen_y),
                )).ok();
            } else {
                x += 1;
            }
        }
    }

    draw_footer(gam, "Enter: pause/run  Right: step  Left: back");
}
