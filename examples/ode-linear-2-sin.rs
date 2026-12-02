use diffurch::Solver;
use nalgebra::{Vector2, vector};
use textplots::{Chart, Plot, Shape};

fn main() -> std::io::Result<()> {
    let k = 0.5;
    let solution = |t: f64| (t * k).sin();
    let mut points = Vec::new();

    Solver::new::<f64, Vector2<f64>>()
        .initial([0., k])
        .equation(|s| vector![s.p.y, -k * k * s.p.x])
        .interval(0. ..50.)
        // .rk(&rk::RK98) // RK98 is tracked in TODO.md.
        .stepsize(0.25)
        .on_step(|s| {
            // The old .subdivide(10) helper is tracked in TODO.md.
            if s.t > s.t_prev {
                for i in 1..10 {
                    let t = s.t_prev + (s.t - s.t_prev) * f64::from(i) / 10.;
                    points.push((t, s.p(t).x));
                }
            }
            points.push((s.t, s.p.x));
            println!(
                "t={:.6} x={:.6} dx={:.6} error={:.3e}",
                s.t,
                s.p.x,
                s.p.y,
                (s.p.x - solution(s.t)).abs()
            );
        })
        .run();

    let terminal_points = points
        .iter()
        .map(|&(t, x)| (t as f32, x as f32))
        .collect::<Vec<_>>();
    Chart::new(160, 80, 0., 50.)
        .lineplot(&Shape::Lines(&terminal_points))
        .display();

    let mut plot = pgfplots::axis::plot::Plot2D::new();
    plot.coordinates = points.into_iter().map(Into::into).collect();
    std::fs::write(
        "ode-linear-2-sin.tex",
        pgfplots::Picture::from(plot).standalone_string(),
    )
}
