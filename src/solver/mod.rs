mod integration;
mod setters;

use std::marker::PhantomData;

use hlist2::Nil;
use nalgebra::RealField;

use crate::{rk::ButcherTableu, traits::RealVectorSpace};

pub use setters::{EventTransitions, IVPTransitions, IntegratorTransitions};

/// Equation, initial data, and integration bounds.
pub struct IVPConfig<T, Equation = (), Initial = (), Interval = ()> {
    pub equation: Equation,
    pub initial: Initial,
    pub initial_disco: Vec<(T, usize)>,
    pub interval: Interval,
    pub max_delay: T,
}

/// Runge–Kutta method and step-size controller.
pub struct IntegratorConfig<T, const S: usize = 7, const I: usize = 5, Stepsize = T> {
    pub rk: ButcherTableu<T, S, I>,
    pub stepsize: Stepsize,
}

/// Callbacks for the integration lifecycle and located events.
pub struct EventConfig<OnStep = Nil, OnStart = Nil, OnStop = Nil, OnLoc = Nil> {
    pub on_step: OnStep,
    pub on_start: OnStart,
    pub on_stop: OnStop,
    pub on_loc: OnLoc,
}

/// Configuration groups used by the solver.
pub struct SolverConfig<IVP, Integrator, Events = EventConfig> {
    pub ivp: IVP,
    pub integrator: Integrator,
    pub events: Events,
}

pub struct Solver<T = f64, P = f64, Config = SolverConfig<IVPConfig<T>, IntegratorConfig<T>>> {
    pub config: Config,
    _state_types: PhantomData<(T, P)>,
}

impl Solver {
    pub fn new<T: RealField + Copy, P: RealVectorSpace<T>>() -> Solver<T, P> {
        Solver {
            config: SolverConfig {
                ivp: IVPConfig {
                    equation: (),
                    initial: (),
                    initial_disco: vec![],
                    interval: (),
                    max_delay: T::zero(),
                },
                integrator: IntegratorConfig {
                    rk: ButcherTableu::rktp64(),
                    stepsize: T::from_f64(0.05).unwrap(),
                },
                events: EventConfig {
                    on_step: Nil,
                    on_start: Nil,
                    on_stop: Nil,
                    on_loc: Nil,
                },
            },
            _state_types: PhantomData,
        }
    }
}
