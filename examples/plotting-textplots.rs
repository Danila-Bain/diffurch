use std::f64::consts::PI;

use diffurch::Solver;
use nalgebra::{Vector2, vector};
use textplots::{Chart, ColorPlot, Plot, Shape};

fn main() {
    let interval = 0. ..PI * 3.5;
    let mut position = Vec::new();
    let mut velocity = Vec::new();

    Solver::new::<f64, Vector2<f64>>()
        .initial([0., 1.])
        .equation(|s| vector![s.p.y, -4. * s.p.x])
        .interval(interval.clone())
        // .rk(&rk::RK98) // RK98 is tracked in TODO.md.
        .stepsize(0.1)
        .on_step(|s| {
            // The old .subdivide(10) helper is tracked in TODO.md.
            if s.t > s.t_prev {
                for i in 1..10 {
                    let t = s.t_prev + (s.t - s.t_prev) * f64::from(i) / 10.;
                    let p = s.p(t);
                    position.push((t as f32, p.x as f32));
                    velocity.push((t as f32, p.y as f32));
                }
            }
            position.push((s.t as f32, s.p.x as f32));
            velocity.push((s.t as f32, s.p.y as f32));
        })
        .run();

    Chart::new(160, 80, interval.start as f32, interval.end as f32)
        .lineplot(&Shape::Lines(&position))
        .linecolorplot(&Shape::Lines(&velocity), rgb::Rgb { r: 0, g: 0, b: 255 })
        .display();
}
