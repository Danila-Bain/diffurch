use diffurch::{InitFn, Solver};

fn main() -> std::io::Result<()> {
    let k = 1_f64;
    let tau = 1_f64;
    let a = k / (k * tau).tan();
    let b = -k / (k * tau).sin();
    let solution = |t: f64| (k * t).sin();
    let mut points = Vec::new();

    Solver::new::<f64, f64>()
        .initial(InitFn(solution, ()))
        .equation(|s| a * s.p + b * s.p(s.t - tau))
        .interval(0. ..10.)
        .max_delay(tau)
        .stepsize(0.33)
        .on_step(|s| {
            // The old .subdivide(5) helper is tracked in TODO.md.
            if s.t > s.t_prev {
                for i in 1..5 {
                    let t = s.t_prev + (s.t - s.t_prev) * f64::from(i) / 5.;
                    points.push((t, s.p(t)));
                }
            }
            points.push((s.t, *s.p));
            println!(
                "t={:.6} x={:.6} error={:.3e}",
                s.t,
                s.p,
                s.p - solution(s.t)
            );
        })
        .run();

    let mut plot = pgfplots::axis::plot::Plot2D::new();
    plot.coordinates = points.into_iter().map(Into::into).collect();
    std::fs::write(
        "dde-linear-1-sin.tex",
        pgfplots::Picture::from(plot).standalone_string(),
    )
}
