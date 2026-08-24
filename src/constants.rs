pub const FADE_AMOUNT: f32 = 0.07;

// Generation settings
pub const NUM_PINS: usize = 400;
pub const CANVAS_RADIUS: u32 = 400;
pub const NUM_LINES: usize = 10000;

// Rendering style
// The lines are drawn onto a render target UPSCALE_FACTOR times larger than
// the final window, then downscaled for a crisper, anti-aliased result.
pub const LINE_THICKNESS: f32 = 1.;
pub const LINE_COLOR: (u8, u8, u8, u8) = (0, 0, 0, 15);
pub const PIN_DRAW_RADIUS: f32 = 2.;
pub const ANIMATION_DURATION: f32 = 10.0;

// Input
pub const IMAGE_PATH: &str = "images/obama2.jpeg";

// Window
pub const WORLD_WIDTH: f32 = 1000.0;
pub const WORLD_HEIGHT: f32 = 1000.0;
