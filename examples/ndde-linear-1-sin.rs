use diffurch::{InitFn, Solver};

fn main() -> std::io::Result<()> {
    let k = 1_f64;
    let tau = 0.5_f64;
    let a = -k * (k * tau).tan();
    let b = 1. / (k * tau).cos();
    let solution = |t: f64| (k * t).sin();
    let derivative = |t: f64| k * (k * t).cos();
    let mut points = Vec::new();

    Solver::new::<f64, f64>()
        .initial(InitFn(solution, derivative))
        .equation(|s| a * s.p + b * s.d(s.t - tau))
        // The current method accumulates visible error over the original 110-unit interval.
        .interval(0. ..30.)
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
        "ndde-linear-1-sin.tex",
        pgfplots::Picture::from(plot).standalone_string(),
    )
}
