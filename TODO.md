# Diffurch 0.1.0 TODO

## P0 — Release blockers

- [ ] **Make the crate publishable.** Resolve the Git dependency on `hlist2_trait_macro`, arrange publication or integration of the local proc-macro crates, and add package metadata and license files. Verify with `cargo package`, `cargo publish --dry-run`, and a separate consumer crate that uses the packaged API and `#[derive(State)]`.
- [ ] **Fix adaptive step-size control.** Initialize the controller, scale the error estimate against absolute and relative tolerances based on the solution, and define behavior for invalid settings and steps that cannot advance time. Test rejection and retry, minimum-step failure, and accuracy under tighter tolerances.
- [ ] **Define event ordering and reset behavior.** Fix interpolation across zero-length steps and preserve the actual time on early stop. Test and document which state callbacks and history queries see at a reset, with the incoming state available to the event action and the outgoing state proposed as the default for subsequent observers and exact-time lookups.
- [ ] **Specify the history query contract.** Document when `InitFn` supplies history, how much computed history is retained, and how queries outside that range are handled, including queries inside an unfinished Runge–Kutta step. Test delayed value and derivative lookups at the integration start and around state resets.
- [ ] **Provide a fallible solve API.** Offer a method such as `try_run()` returning `Result<State, SolveError>` so callers can handle invalid configuration and failures such as step underflow.

## P1 — API usability and release readiness

- [ ] **Detect the maximum delay automatically.** If a delay exceeds `max_delay`, double the history window and retry the integration from the initial conditions. Start with a positive estimate so repeated doubling can grow the window.
- [ ] **Add built-in sampled output.** Let callers request a time grid and receive sampled values independently of the integration step size. Support the old `subdivide` and `separated_by` use cases with dense samples within a step and minimum-spacing filters for output callbacks.
- [ ] **Restore the RK98 method.** Port the previous RK98 tableau and verify its embedded estimate and dense output before using it in the oscillator, terminal plotting, and linear neutral-delay examples.
- [ ] **Preserve the closure-based builder and narrow the public surface.** Keep the same workflow for scalar ODEs, named states, events, and delayed history, and preserve the module boundaries between integration, Runge–Kutta methods, history, and event location. Make solver storage private where builders or accessors suffice, and keep typed callback machinery out of the usual API documentation where possible.
- [ ] **Support locating an event with no action.** Add a named builder method for landing on a locator so users can express the intent currently encoded by `.on(locator, |_| {})`.
- [ ] **Make event storage generic.** Define the container operations the solver needs for registration and dispatch so it can work with an `HList`, a `Vec<Box<dyn …>>`, or a homogeneous collection of parameterized functors.
- [ ] **Establish the supported Rust toolchain and CI baseline.** Remove obsolete feature gates for stable Rust or pin and document the required nightly. Compile all targets and run tests and doctests in CI, with analytic regressions for convergence and dense output across the supported methods.
- [ ] **Refresh the README and runnable examples.** Cover a scalar ODE sampled on a time grid, a bouncing ball with a derived named state and reset callback, and a DDE with a history-aware event. Show delayed derivative access in a neutral DDE example and document step-size defaults and migration from `Equation` to the `Solver` builder.
- [ ] **Reconcile the release version and changelog.** Bring the manifest's `0.0.3` and the changelog's `0.0.4` entry into alignment when preparing `0.1.0`, and summarize the public API changes.
