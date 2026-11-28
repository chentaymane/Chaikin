# Chaikin Algorithm Visualizer

A Rust and Macroquad app that turns a polyline into a smoother curve using
Chaikin's corner-cutting algorithm.

## Screenshot

![Chaikin visualizer showing a green smoothed curve and white control points at step 7 of 7](docs/chaikin-visualizer.png)

## Run locally

Use a Rust toolchain with Edition 2024 support and a graphical desktop session.

```sh
cargo run --locked
```

## Controls

- **Left click:** Add a control point. Adding a point stops the animation and
  shows the updated control polygon.
- **Enter:** Start or restart smoothing. The animation needs at least three points.
- **Esc:** Close the window.

## How smoothing works

For each neighboring pair, the algorithm emits two points: one a quarter of the
way along the segment and one three quarters of the way along it. The result is
an open curve. Both original endpoints stay fixed on every pass, so
straight lines stay in place and corners round without the ends pulling inward.
Inputs with fewer than three points are returned unchanged.

The app runs one smoothing pass every half second. After seven passes, it
returns to the original points and repeats.

## Run the tests

```sh
cargo test --locked
```

The tests check the generated coordinates, the number of points after each
pass, fixed endpoints, straight lines, and inputs with zero, one, or two points.
