# String Art

A greedy algorithm that turns an image into a "string art" made of straight lines drawn between pins arranged around a circle.

It works best with images with white (or transparent) backgrounds.

## How it works

1. **Load & prep the image** — The source image is downscaled and center-cropped to a square, converted to grayscale, and inverted to form a *residual* buffer. In this buffer, darker areas of the original image have **high** residual values (they still need lines drawn through them).

2. **Place the pins** — `NUM_PINS` pins are placed evenly around a circle centered on the image.

3. **Greedily pick lines** — Starting from a random pin, each step considers every other pin (skipping the previous pin and a "recent" buffer to avoid loops). For each candidate, the line between the two pins is rasterized with Bresenham's algorithm, and *scored* by summing the residual values it passes through. The best-scoring line is added to the result, the current pin moves to that line's other endpoint, and the residual is faded along the drawn line so the next line tends to fill in different areas.

4. **Repeat** — Step 3 runs `NUM_LINES` times.

5. **Render** — The collected lines are drawn procedurally over time, tracing out the string-art figure as an animation.

## Usage

- Set `IMAGE_PATH` in `src/constants.rs` to the image you want to convert.
- Tweak `NUM_PINS`, `NUM_LINES`, and the constants in `src/constants.rs` to control detail and style.
- Run with `cargo run`.

## Project layout

- `src/main.rs` — window setup and main loop
- `src/canvas.rs` — the greedy line-selection algorithm and drawing
- `src/bresenham.rs` — line rasterization + coverage weighting
- `src/image.rs` — image loading, residual buffer, circular mask
- `src/constants.rs` — all tunable settings
