use std::cell::Cell;

use diffurch::{Locator, Solver};
use nalgebra::{Vector2, vector};
use pgfplots::axis::{
    Axis,
    plot::{Plot2D, PlotKey},
};

fn main() -> std::io::Result<()> {
    let k = 0.9;
    let gravity = Cell::new(9.8);
    let mut points = Vec::new();
    let mut points_continuous = Vec::new();

    type Loc = Locator<f64, Vector2<f64>>;

    Solver::new::<f64, Vector2<f64>>()
        .initial([1., -0.01])
        .equation(|s| vector![s.p.y, -gravity.get()])
        .interval(0. ..8.58)
        .on(Loc::zero(|s| s.p.y), |_| {})
        .on_mut(Loc::zero(|s| s.p.x), |s| {
            s.p.y *= k;
            gravity.set(-gravity.get());
            println!("Gravity switched at t={:.6}", s.t);
        })
        .on_step(|s| {
            // The old .subdivide(21).separated_by(0.01) helpers are tracked in TODO.md.
            if let Some(&(previous, _)) = points.last()
                && s.t > previous
            {
                for i in 1..21 {
                    let t = previous + (s.t - previous) * f64::from(i) / 21.;
                    if points_continuous
                        .last()
                        .is_none_or(|&(last, _)| t - last >= 0.01)
                    {
                        points_continuous.push((t, s.p(t).x));
                    }
                }
            } else {
                points_continuous.push((s.t, s.p.x));
            }
            points.push((s.t, s.p.x));
            println!("t={:.6} x={:.6}", s.t, s.p.x);
        })
        .run();

    let mut axis = Axis::new();
    for (color, coords) in [("red", points), ("blue", points_continuous)] {
        let mut plot = Plot2D::new();
        plot.coordinates = coords.into_iter().map(Into::into).collect();
        plot.add_key(PlotKey::Custom(color.to_string()));
        axis.plots.push(plot);
    }

    std::fs::write(
        "loc-switch-parameter.tex",
        pgfplots::Picture::from(axis).standalone_string(),
    )
}
