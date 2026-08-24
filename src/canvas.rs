use std::{collections::VecDeque, f32::consts::PI};

use macroquad::{
    color::{BLACK, Color, WHITE},
    math::{UVec2, uvec2},
    rand,
    shapes::{draw_circle, draw_line},
};

use crate::{
    bresenham::b_draw_line, constants::{ANIMATION_DURATION, FADE_AMOUNT, LINE_COLOR, LINE_THICKNESS, PIN_DRAW_RADIUS}, image::load_image,
};

pub struct Canvas {
    // the coordinate stored here will be relative to the corner of the canvas,
    // assuming that the top left corner is (0,0)
    pub pins: Vec<UVec2>,
    pub lines: Vec<(usize, usize)>,
    pub radius: u32,
    tl: UVec2,
    lines_per_tick: usize,
    current_pin: usize
}

impl Canvas {
    pub fn new(pins: usize, radius: u32, tl: UVec2) -> Self {
        Self {
            pins: Canvas::init_pins(radius, pins),
            lines: Vec::new(),
            radius,
            tl,
            lines_per_tick: 1,
            current_pin: 0
        }
    }

    fn init_pins(radius: u32, pins: usize) -> Vec<UVec2> {
        let center = uvec2(radius, radius);
        let mut output = vec![];
        // Pins lie on a circle of radius r centered at (r, r), so coordinates
        // span [0, 2r]. Clamp to 2r - 1 so they stay inside the (2r x 2r)
        // residual buffer, whose valid indices are 0..2r-1.
        let max_coord = radius * 2 - 1;
        let radius = radius as f32;
        let theta_interval = 2. * PI / pins as f32;
        for i in 0..pins {
            // minus pi/2 here to that the first pin is the one at the very top
            let theta = theta_interval * i as f32 - (PI / 2.);
            let x = theta.cos() * radius + center.x as f32;
            let y = theta.sin() * radius + center.y as f32;
            // coordinates are always non-negative, and `as u32` saturates any
            // tiny float rounding error to 0 rather than underflowing
            output.push(uvec2((x as u32).min(max_coord), (y as u32).min(max_coord)));
        }
        output
    }

    pub fn get_lines(&mut self) {
        for i in 0..self.pins.len() {
            let other = i * 2;
            let other = other % self.pins.len();
            self.lines.push((i, other));
        }
    }

    pub fn get_lines_from_img(&mut self, img: &str, num_lines: usize) {
        let mut residual = load_image(img, self.radius * 2);

        let num_pins = self.pins.len();
        let mut p1 = rand::gen_range(0, num_pins);
        let mut recent = VecDeque::new();

        for _ in 0..num_lines {
            let mut best_score = f32::MIN;
            let mut best_line = (0, 0);
            let mut best_pixels = Vec::new();

            for i in 0..num_pins {
                if i == p1 || recent.contains(&i) {
                    continue;
                }
                let line_pixels = self.get_line(p1, i);
                let score = self.score_line(&line_pixels, &residual);
                if score > best_score {
                    best_score = score;
                    best_line = (p1, i);
                    best_pixels = line_pixels;
                }
            }

            recent.push_back(best_line.1);
            if recent.len() > 20 {
                recent.pop_front();
            }

            p1 = best_line.1;
            self.lines.push(best_line);
            // Only fade the residual for the line that was actually drawn,
            // after all candidates have been scored.
            self.fade_residual(best_pixels, &mut residual);
        }

        self.lines_per_tick = (self.lines.len() as f32 / ANIMATION_DURATION / 60.) as usize // assume 60 fps 
    }

    fn get_line(&self, p1: usize, p2: usize) -> Vec<(usize, f32)> {
        let p1 = self.pins[p1];
        let p2 = self.pins[p2];
        // The residual buffer has side length 2 * radius, matching the pin
        // coordinate space [0, 2r] x [0, 2r]. The bresenham index must use
        // the same dim or every index lands in the wrong row.
        b_draw_line(p1, p2, (self.radius * 2) as usize)
    }

    fn score_line(&self, line_pixels: &Vec<(usize, f32)>, residual: &Vec<f32>) -> f32 {
        let mut score = 0.0;
        let line_len = line_pixels.len();
        for (index, intensity) in line_pixels {
            let dist = residual[*index] * intensity;
            score += dist;
        }

        score / line_len as f32
    }

    fn fade_residual(&self, pixels: Vec<(usize, f32)>, residual: &mut Vec<f32>) {
        for (index, intensity) in pixels {
            residual[index] = residual[index] - (intensity * FADE_AMOUNT);
        }
    }

    pub fn draw(&self) {
        self.draw_lines();
        self.draw_pins();
    }

    pub fn draw_lines(&self) {
        for line in &self.lines {
            let p1 = self.pins[line.0] + self.tl;
            let p2 = self.pins[line.1] + self.tl;
            draw_line(
                p1.x as f32,
                p1.y as f32,
                p2.x as f32,
                p2.y as f32,
                LINE_THICKNESS,
                Color::from_rgba(LINE_COLOR.0, LINE_COLOR.1, LINE_COLOR.2, LINE_COLOR.3),
            );
        }
    }

    pub fn draw_lines_procedually(&mut self) {
        self.current_pin += self.lines_per_tick;
        self.current_pin = self.current_pin.clamp(0, self.lines.len());
        let slice = &self.lines[0..self.current_pin];
        for line in slice {
            let p1 = self.pins[line.0] + self.tl;
            let p2 = self.pins[line.1] + self.tl;
            draw_line(
                p1.x as f32,
                p1.y as f32,
                p2.x as f32,
                p2.y as f32,
                LINE_THICKNESS,
                Color::from_rgba(LINE_COLOR.0, LINE_COLOR.1, LINE_COLOR.2, LINE_COLOR.3),
            );
        }
    }

    pub fn draw_pins(&self) {
        for pin in &self.pins {
            let pos = *pin + self.tl;
            draw_circle(pos.x as f32, pos.y as f32, PIN_DRAW_RADIUS, BLACK);
        }
    }
}
