# Changelog

## 0.0.4 — 2026-12-09

### Solver API

- Replaced `Equation` with methods on the `Solver` builder. Set the equation, initial condition, and interval on the builder, then call `run()` to obtain the final state.
- Reduced the solver type to `Solver<T, P, Config>`. Its `SolverConfig` groups the problem, integrator, and events in `IVPConfig`, `IntegratorConfig`, and `EventConfig`. Type-changing setters return generic associated types, and the solver module now separates definitions, setters, and integration.
- Made the solver generic over time and state types. The state can be a scalar, a compatible `nalgebra` vector, or a custom type satisfying `RealVectorSpace`.
- Added `#[derive(State)]` for named and tuple structs, including nested tuples and arrays. Mark fields with `#[state(discrete)]` to carry discrete state alongside integrated quantities.
- Replaced the previous equation and event convenience macros with closures passed directly to the builder. `StateRef` and `StateRefMut` expose current and previous state data, with history queries for values and derivatives.
- Made the current derivative, previous time and point, and history mutable through `StateRefMut`.
- Added `IntegrationInterval` for time bounds and simplified conversion of initial values. Use `InitFn` to supply a value history and, for neutral delay equations, a derivative history.

### Integration and history

- Reworked Runge–Kutta tables around generic coefficients and const-sized stage and interpolation arrays. The built-in methods range from Euler and configurable second- and third-order schemes through RK4, RK43, and the default RKTP64.
- Added `AutomaticStepsize` and a pluggable step-size controller. A scalar step size selects fixed stepping, and the integration loop retries steps rejected by the controller.
- Moved RK step computation to `ButcherTableu::make_step`. The current state and retained history cache fixed-size polynomial coefficients for dense output. Both expose `eval` and `eval_derivative` for values and derivatives. State types, callback views, and locator traits no longer take the RK stage count `S`.
- Corrected history initialization and pruning and fixed boundary cases in interpolation and bisection.
- Added `Solver::initial_disco` to seed discontinuities for delay propagation and moved delay configuration to `with_const_delay` and `with_delayed_argument`. Constant delays also extend the history window automatically. Delay propagators take a smoothing order and a maximum tracked discontinuity order.

### Events

- Reworked locators around separate detection and location methods, with constructors for numeric crossings, boolean transitions, and step events. Added filters that can run before detection, after detection, or at the located time.
- Added `loc::Periodic` for periodic events with an optional offset and mutable callbacks for state resets. The solver lands on the earliest event and guards against immediately firing the same locator twice, allowing distinct events at the same time.

### Examples, tests, and dependencies

- Ported examples including scalar exponential growth, Lorenz, the bouncing ball, the egg billiard, and the delayed clamp and relay models. Restored the linear DDE, linear and nonlinear neutral DDEs, harmonic oscillator, parameter switching, and terminal plotting examples.
- Added tests for type inference, derived states, and Lyapunov exponent calculations, including the Lorenz system. Reworked the equation and delay-propagation tests for the new API.
- Removed nightly feature gates from the library, tests, and examples, and removed the solver's dependency on the `replace` proc macro.
- Vendored `hlist2_trait_macro` and configured it and `derive_state` as workspace packages with versioned local dependencies. Added license files and proc-macro package metadata.
- Removed the old collections module and benchmark targets during the rewrite.

## 0.0.3 — 2025-07-16

### Delay equations and events

- Added experimental propagation of discontinuities for constant and state-dependent delays, with neutral-delay helpers and configurable smoothing order. Tests cover repeated propagation, smoothing, and a proportional delay.
- Added `Equation::loc` for locating an event with no callback, primarily for handling discontinuities, and `Equation::on_loc` for attaching a callback. The solver considers equation-level locators alongside those registered on the solver.
- Renamed `Equation::with_delay` to `max_delay` and added methods such as `Equation::delay` to declare individual delays. Constant delay declarations could also set the required history length.
- Reworked `Loc` as a tuple struct containing a state function, a detection method, and a location method. Split detection, location, and propagation into separate modules and adjusted zero-crossing detection at equality.

### State and callback API

- Renamed the concrete integrator state to `RKState` and the state trait to `State`. `StateCoordFn` now works through the `State` trait, and `State::coord_fns` no longer returns boxed functions.
- Added `state_fn!` and `mut_state_fn!`, with support for ignored arguments written as `_` in the convenience macros. Removed equation-specific event constructors and filter methods.
- Added `DDEMutStateFnMut` for callbacks that mutate the current state and read history. Added `prev` and `prev_d` to coordinate functions and `State::d_prev` to retrieve the derivative at the start of the last step from the stored Runge–Kutta stage.
- Exposed retained time and value sequences and integration and interpolation orders. Fixed derivative evaluation following a zero-length step.
- Documented state, locator, and collection APIs and added relay ODE and linear neutral DDE examples.

## 0.0.2 — 2025-06-13

- Replaced boxed dynamic callback lists with statically typed `hlist2` lists and moved state functions toward a trait-based interface. Ported event filtering and located events to the new dispatch model.
- Changed `RungeKuttaTable::a` from `[&[f64]; S]` to a flat array `[f64; S * (S - 1) / 2]`. This introduced a requirement to enable nightly Rust's `generic_const_exprs` feature in consuming crates.
- Allowed `State::new` to accept values convertible to `InitialCondition`. Updated the equation and filtering tests and fixed regressions in both step callbacks and located events during the port.
- Renamed and refreshed examples, added scalar exponential, sinusoidal, Fibonacci-system, and terminal plotting examples, and added benchmarks for closure and coefficient-array representations.

## 0.0.1 — 2025-05-17

- Added `equation!`, `event!`, and `event_mut!` to adapt common closure signatures. `StateFn` changed from `Fn` to `FnMut`, and `StateFnMut` was renamed to `MutStateFn`.
- Moved filtering from `Event` into the shared `Filter` trait, extended it to locators, and added offset-based periodic filtering. `Loc::locate` now performs detection and returns an `Option<f64>`. The solver selects the earliest located event by time and skips the other candidates for that step.
- Fixed `Solver::new()` type inference and a rounding error that could make `Event::subdivide` evaluate beyond the computed step. Moved `util::polynomial_macro` and `util::with_derivative` into the `polynomial` module and removed the unused `WithDerivative` trait.
- Added examples for the Lorenz system, a chaotic billiard, and a clamped DDE. Added crate metadata and documented the solver, equations, events, initial conditions, Runge–Kutta methods, and interpolation helpers.

## Development before 0.0.1 — 2025-03-31 to 2025-05-17

The original scaffold used version 0.1.0, first under the package name `diffurch-rc`. The manifest switched to 0.0.0 during pre-release cleanup.

- Built the Runge–Kutta integration core, including configurable second- and third-order methods, RKTP64 and RK98, polynomial interpolation, and tests for order conditions and interpolants.
- Built the original `Equation` and `Solver` interfaces around closures, first for ODEs and then for DDEs and neutral DDEs. Added initial value and history forms, delayed state and derivative evaluation, bounded history retention, and generic integration ranges.
- Added start, step, stop, and located events, including callbacks that reset state or terminate integration. Added filtering, within-step observation, and output handlers for vectors, ranges, and files.
- Established equation-type and event-filtering tests and benchmarks for oscillator integration and polynomial evaluation. Early examples covered exponential growth, harmonic oscillation, delayed and neutral equations, and bouncing motion.
