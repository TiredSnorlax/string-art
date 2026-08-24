use std::mem::swap;

use macroquad::{
    color::{Color, RED},
    math::{UVec2, uvec2},
    shapes::{draw_line, draw_rectangle},
};

// Max perpendicular distance a bresenham-walked pixel center can be from the
// line. Beyond this the pixel is considered uncovered.
const COVERAGE_MAX_DISTANCE: f32 = 0.5;
const COVERAGE_THRESHOLD: f32 = 0.15;

// The minimum coverage is 0.1 and maximum is 1.
fn coverage(distance: f32) -> f32 {
    if distance <= COVERAGE_THRESHOLD {
        1.0
    } else if distance >= COVERAGE_MAX_DISTANCE {
        0.0
    } else {
        // Linearly interpolate from 1.0 (at threshold) down to 0.0 (at max).
        (COVERAGE_MAX_DISTANCE - distance) / (COVERAGE_MAX_DISTANCE - COVERAGE_THRESHOLD)
    }
}

/// Perpendicular distance (in pixels) from the pixel center `(px, py)` to the
/// line through endpoints `a` and `b` (in signed coordinates).
fn perpendicular_distance(a: (i64, i64), b: (i64, i64), px: i64, py: i64) -> f32 {
    let (ax, ay) = (a.0 as f32, a.1 as f32);
    let (bx, by) = (b.0 as f32, b.1 as f32);
    let (sx, sy) = (bx - ax, by - ay);
    let len = (sx * sx + sy * sy).sqrt();
    if len == 0.0 {
        return ((px as f32 - ax).powi(2) + (py as f32 - ay).powi(2)).sqrt();
    }
    let cross = (sx * (py as f32 - ay) - sy * (px as f32 - ax)).abs();
    cross / len
}

fn draw_line_v(one: UVec2, two: UVec2, dim: usize) -> Vec<(usize, f32)> {
    let mut one = one;
    let mut two = two;
    if one.y > two.y {
        swap(&mut one, &mut two);
    }

    // Work with signed coordinates internally so the intermediate
    // difference (dx / dy / p) may be negative without underflowing,
    // even though the public coordinates are always non-negative.
    let one = (one.x as i64, one.y as i64);
    let two = (two.x as i64, two.y as i64);

    let mut dx = two.0 - one.0;
    let dy = two.1 - one.1;

    let dir = if dx < 0 { -1 } else { 1 };
    dx *= dir;

    let mut result = Vec::new();
    if dy != 0 {
        let mut x = one.0;
        let mut p = 2 * dx - dy;
        for i in 0..dy + 1 {
            let index = ((one.1 + i) * dim as i64 + x) as usize;
            let distance = perpendicular_distance(one, two, x, one.1 + i);
            result.push((index, coverage(distance)));
            // result.push((index, 1.));
            if p >= 0 {
                x += dir;
                p = p - 2 * dy;
            }
            p += 2 * dx;
        }
    }
    result
}

fn draw_line_h(one: UVec2, two: UVec2, dim: usize) -> Vec<(usize, f32)> {
    let mut one = one;
    let mut two = two;
    if one.x > two.x {
        swap(&mut one, &mut two);
    }

    // Work with signed coordinates internally so the intermediate
    // difference (dx / dy / p) may be negative without underflowing,
    // even though the public coordinates are always non-negative.
    let one = (one.x as i64, one.y as i64);
    let two = (two.x as i64, two.y as i64);

    let dx = two.0 - one.0;
    let mut dy = two.1 - one.1;

    let dir = if dy < 0 { -1 } else { 1 };
    dy *= dir;

    let mut result = Vec::new();
    if dx != 0 {
        let mut y = one.1;
        let mut p = 2 * dy - dx;
        for i in 0..dx + 1 {
            let index = (y * dim as i64 + one.0 + i) as usize;
            let distance = perpendicular_distance(one, two, one.0 + i, y);
            result.push((index, coverage(distance)));
            // result.push((index, 1.));
            if p >= 0 {
                y += dir;
                p = p - 2 * dx;
            }
            p += 2 * dy;
        }
    }
    result
}

pub fn b_draw_line(one: UVec2, two: UVec2, dim: usize) -> Vec<(usize, f32)> {
    let dx = two.x as i64 - one.x as i64;
    let dy = two.y as i64 - one.y as i64;
    if dx.abs() > dy.abs() {
        draw_line_h(one, two, dim)
    } else {
        draw_line_v(one, two, dim)
    }
}

pub fn test_function() -> Vec<f32> {
    let mut buffer = vec![0.; 10000];

    let p1 = uvec2(0, 0);
    let p2 = uvec2(99, 79);

    let dim = 100;
    for (index, value) in b_draw_line(p1, p2, dim) {
        buffer[index] = value;
    }
    let cell_size = 5.0;
    for (i, &value) in buffer.iter().enumerate() {
        let x = (i % dim) as f32 * cell_size;
        let y = (i / dim) as f32 * cell_size;

        let intensity = (value * 255.) as u8;
        let color = Color::from_rgba(intensity, intensity, intensity, 255);

        draw_rectangle(x, y, cell_size, cell_size, color);
    }

    // Draw the real line at the same scaled coordinates so the rasterization
    // can be visually verified against it. Coordinates are scaled by cell_size
    // just like the rasterized cells above.
    draw_line(
        p1.x as f32 * cell_size,
        p1.y as f32 * cell_size,
        p2.x as f32 * cell_size,
        p2.y as f32 * cell_size,
        2.0,
        RED,
    );

    buffer
}
