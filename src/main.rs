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

fn window_conf() -> Conf {
    Conf {
        window_title: "Chaikin Algorithm".to_owned(),
        // On X11, fullscreen itself removes the manual resize controls.
        fullscreen: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut points: Vec<Vec2> = Vec::new();
    let mut curve: Vec<Vec2> = Vec::new();

    let mut running = false;
    let mut step = 0;
    let mut timer = 0.0;
    let mut window_size = (screen_width(), screen_height());
    let mut pending_point = None;

    loop {
        clear_background(BLACK);

        // Quit the window
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // Add a point only when a canvas click finishes without a resize.
        let size = (screen_width(), screen_height());
        if size != window_size {
            window_size = size;
            pending_point = None;
        } else if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();
            // Leave the window's resize edges out of the drawing area.
            let margin = 8.0;
            let inside = x >= margin
                && x < size.0 - margin
                && y >= margin
                && y < size.1 - margin;
            pending_point = inside.then_some(vec2(x, y));
        }

        if is_mouse_button_released(MouseButton::Left)
            && let Some(point) = pending_point.take()
        {
            points.push(point);
            running = false;
            step = 0;
            curve = points.clone();
        }

        // Start animation
        if is_key_pressed(KeyCode::Enter) && !points.is_empty() {
            curve = points.clone();
            step = 0;
            timer = 0.0;
            running = points.len() > 2;
        }

        // Animate Chaikin's algorithm
        if running {
            timer += get_frame_time();

            if timer >= 0.5 {
                timer = 0.0;

                if step == 7 {
                    curve = points.clone();
                    step = 0;
                } else {
                    curve = chaikin(&curve);
                    step += 1;
                }
            }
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
            "Left click: Add point | Enter: Start | Esc: Quit",
            10.0, 25.0, 20.0, WHITE,
        );

        draw_text(
            &format!("Step: {}/7", step),
            10.0, 50.0, 20.0, WHITE,
        );

        next_frame().await;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coordinates() {
        let points = vec![
            vec2(0.0, 0.0),
            vec2(100.0, 0.0),
            vec2(100.0, 100.0),
        ];

        let result = chaikin(&points);

        assert_eq!(
            result,
            vec![
                points[0],
                vec2(25.0, 0.0),
                vec2(75.0, 0.0),
                vec2(100.0, 25.0),
                vec2(100.0, 75.0),
                points[2],
            ],
        );
    }

    #[test]
    fn test_number_of_points() {
        let mut points = vec![
            vec2(0.0, 0.0),
            vec2(100.0, 100.0),
            vec2(200.0, 0.0),
            vec2(300.0, 100.0),
        ];

        for _ in 0..7 {
            let n = points.len();

            points = chaikin(&points);

            assert_eq!(points.len(), 2 * n);
        }
    }

    #[test]
    fn test_empty_points() {
        let points = vec![];

        assert!(chaikin(&points).is_empty());
    }

    #[test]
    fn test_one_point() {
        let points = vec![vec2(10.0, 20.0)];

        assert_eq!(chaikin(&points), points);
    }

    #[test]
    fn test_two_points() {
        let points = vec![
            vec2(0.0, 0.0),
            vec2(100.0, 100.0),
        ];

        assert_eq!(chaikin(&points), points);
    }

    #[test]
    fn test_endpoints_stay_fixed_after_seven_passes() {
        let start = vec2(0.0, 0.0);
        let end = vec2(100.0, 100.0);
        let mut curve = vec![start, vec2(100.0, 0.0), end];

        for step in 1..=7 {
            curve = chaikin(&curve);
            assert_eq!(curve.first().copied(), Some(start), "step {step}: start");
            assert_eq!(curve.last().copied(), Some(end), "step {step}: end");
        }
    }

    #[test]
    fn test_straight_line_stays_in_place() {
        let start = vec2(0.0, 20.0);
        let end = vec2(100.0, 20.0);
        let mut curve = vec![start, vec2(50.0, 20.0), end];

        for _ in 0..7 {
            curve = chaikin(&curve);
        }

        assert_eq!(curve.first().copied(), Some(start));
        assert_eq!(curve.last().copied(), Some(end));
        assert!(curve.iter().all(|p| (p.y - 20.0).abs() < 0.0001));
        let length: f32 = curve.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
        assert!((length - 100.0).abs() < 0.0001);
    }
}