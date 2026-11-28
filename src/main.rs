use macroquad::prelude::*;

pub fn chaikin(points: &[Vec2]) -> Vec<Vec2> {
    if points.len() <= 2 {
        return points.to_vec();
    }

    let mut result = Vec::with_capacity(points.len() * 2);
    // Keep the ends of the open polyline fixed on each pass.
    result.push(points[0]);

    for i in 0..points.len() - 1 {
        let a = points[i];
        let b = points[i + 1];

        let q = a * 0.75 + b * 0.25;
        let r = a * 0.25 + b * 0.75;

        result.push(q);
        result.push(r);
    }

    result.push(points[points.len() - 1]);
    result
}

#[macroquad::main("Chaikin Algorithm")]
async fn main() {
    let mut points: Vec<Vec2> = Vec::new();
    let mut curve: Vec<Vec2> = Vec::new();

    loop {
        clear_background(BLACK);

        // Quit the window
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // Add control points
        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();

            points.push(vec2(x, y));

            curve = points.clone();
        }

        // Draw control points
        for point in &points {
            draw_circle_lines(point.x, point.y, 5.0, 2.0, WHITE);
        }

        // Draw lines between consecutive points
        if curve.len() >= 2 {
            for i in 0..curve.len() - 1 {
                let a = curve[i];
                let b = curve[i + 1];

                draw_line(a.x, a.y, b.x, b.y, 2.0, GREEN);
            }
        }

        // Display instructions
        draw_text(
            "Left click: Add point | Esc: Quit",
            10.0, 25.0, 20.0, WHITE,
        );

        next_frame().await;
    }
}
