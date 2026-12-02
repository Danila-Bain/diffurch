use std::f64::consts::PI;

use diffurch::{InitFn, Solver};

const A: f64 = -1.;
const T: f64 = 1.;

fn main() -> std::io::Result<()> {
    solution(0.2, 0.01, 2. * PI)
}

fn solution(epsilon: f64, alpha: f64, beta: f64) -> std::io::Result<()> {
    let mut points = Vec::new();
    let mut last_print = f64::NEG_INFINITY;

    Solver::new::<f64, f64>()
        .initial(InitFn(
            |t: f64| alpha * (beta * t).sin(),
            |t: f64| alpha * beta * (beta * t).cos(),
        ))
        .equation(|s| {
            let delayed_derivative = s.d(s.t - T);
            -s.p + (1. + epsilon) * delayed_derivative + A * delayed_derivative.powi(3)
        })
        .interval(0. ..30.)
        .max_delay(T)
        .on_step(|s| {
            // The old .separated_by(0.99) filter is tracked in TODO.md.
            if s.t - last_print >= 0.99 {
                println!("t={:.6} x={:.6}", s.t, s.p);
                last_print = s.t;
            }
            // The old .subdivide(5) helper is tracked in TODO.md.
            if s.t > s.t_prev {
                for i in 1..5 {
                    let t = s.t_prev + (s.t - s.t_prev) * f64::from(i) / 5.;
                    points.push((t, s.p(t)));
                }
            }
            points.push((s.t, *s.p));
        })
        .run();

    let mut plot = pgfplots::axis::plot::Plot2D::new();
    plot.coordinates = points.into_iter().map(Into::into).collect();
    std::fs::write(
        "ndde-nonlinear.tex",
        pgfplots::Picture::from(plot).standalone_string(),
    )
}
