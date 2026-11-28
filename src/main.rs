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

fn main() {}
