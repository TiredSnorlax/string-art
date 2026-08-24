mod bresenham;
mod canvas;
mod constants;
mod image;

use macroquad::prelude::*;

use crate::{bresenham::test_function, canvas::Canvas};

use constants::{CANVAS_RADIUS, IMAGE_PATH, NUM_LINES, NUM_PINS, WORLD_HEIGHT, WORLD_WIDTH};

fn window_conf() -> Conf {
    Conf {
        window_title: "String Art".to_string(),
        window_width: WORLD_WIDTH as i32,
        window_height: WORLD_HEIGHT as i32,
        window_resizable: false,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let tl = UVec2::new(
        WORLD_WIDTH as u32 / 2 - CANVAS_RADIUS,
        WORLD_HEIGHT as u32 / 2 - CANVAS_RADIUS,
    );

    let mut canvas = Canvas::new(NUM_PINS, CANVAS_RADIUS, tl);
    canvas.get_lines_from_img(IMAGE_PATH, NUM_LINES);

    // loop {
    //     clear_background(WHITE);
    //     canvas.draw();
    //     // test_function();

    //     next_frame().await
    // }

    canvas.draw_pins();
    loop {
        clear_background(WHITE);
        canvas.draw_lines_procedually();
        next_frame().await
    }
}
