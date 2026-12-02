use diffurch::{InitFn, Solver};

fn main() -> std::io::Result<()> {
    let k = 1_f64;
    let tau = 0.5_f64;
    let a = -k * (k * tau).sin();
    let b = (k * tau).cos();
    let solution = |t: f64| (k * t).sin();
    let derivative = |t: f64| k * (k * t).cos();
    let mut points = Vec::new();

    Solver::new::<f64, f64>()
        .initial(InitFn(solution, derivative))
        .equation(|s| a * s.p(s.t - tau) + b * s.d(s.t - tau))
        .interval(0. ..110.)
        .max_delay(tau)
        // .rk(&rk::RK98) // RK98 is tracked in TODO.md.
        .stepsize(0.1)
        .on_step(|s| {
            // The old .separated_by(0.05) filter is tracked in TODO.md.
            if points.last().is_none_or(|&(last, _)| s.t - last >= 0.05) {
                points.push((s.t, *s.p));
            }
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
        "ndde-linear-1-sin-2.tex",
        pgfplots::Picture::from(plot).standalone_string(),
    )
}
