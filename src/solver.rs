use hlist2::{Nil, ops::Append};

use nalgebra::RealField;
use std::marker::PhantomData;

use crate::{
    Locator,
    initial_condition::InitialCondition,
    loc::DedupLocF,
    loc::{
        Locate, LocatorStateFn,
        loc_callback::LocCallback,
        location_method::Bisection,
        propagation::{Propagation, Propagator},
    },
    rk::ButcherTableu,
    state::{StateFn, StateRef, StateRefMut},
    stepsize::{StepStatus, StepsizeController},
    traits::RealVectorSpace,
};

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

type LocatedEvent<T, P, L, C, const MUT: bool = false> =
    DedupLocF<T, LocCallback<L, StateFn<T, P, (), C, MUT>>>;
type DelayLocator<T, P, F> =
    LocatorStateFn<T, P, T, Propagator<T, StateFn<T, P, T, F>>, Propagation, Bisection>;

pub struct Solver<T = f64, P = f64, Config = SolverConfig<IVPConfig<T>, IntegratorConfig<T>>> {
    pub config: Config,
    _state_types: PhantomData<(T, P)>,
}

/// Result types for the solver's IVP setters.
pub trait IVPTransitions {
    type WithEquation<F>;
    type WithInitial<NewInitial>;
    type WithInterval<NewInterval>;
}

impl<T, P, Equation, Initial, Interval, Integrator, Events> IVPTransitions
    for Solver<T, P, SolverConfig<IVPConfig<T, Equation, Initial, Interval>, Integrator, Events>>
{
    type WithEquation<F> = Solver<
        T,
        P,
        SolverConfig<IVPConfig<T, StateFn<T, P, P, F>, Initial, Interval>, Integrator, Events>,
    >;
    type WithInitial<NewInitial> = Solver<
        T,
        P,
        SolverConfig<IVPConfig<T, Equation, NewInitial, Interval>, Integrator, Events>,
    >;
    type WithInterval<NewInterval> = Solver<
        T,
        P,
        SolverConfig<IVPConfig<T, Equation, Initial, NewInterval>, Integrator, Events>,
    >;
}

/// Result types for the solver's integrator setters.
pub trait IntegratorTransitions {
    type WithStepsize<NewStepsize>;
    type WithRK<const NEW_S: usize, const NEW_I: usize>;
}

impl<T, P, IVP, const S: usize, const I: usize, Stepsize, Events> IntegratorTransitions
    for Solver<T, P, SolverConfig<IVP, IntegratorConfig<T, S, I, Stepsize>, Events>>
{
    type WithStepsize<NewStepsize> =
        Solver<T, P, SolverConfig<IVP, IntegratorConfig<T, S, I, NewStepsize>, Events>>;
    type WithRK<const NEW_S: usize, const NEW_I: usize> =
        Solver<T, P, SolverConfig<IVP, IntegratorConfig<T, NEW_S, NEW_I, Stepsize>, Events>>;
}

/// Result types for the solver's callback and delay registration methods.
pub trait EventTransitions {
    type WithOnStep<C>;
    type WithOnStart<C, const MUT: bool>;
    type WithOnStop<C>;
    type WithOn<L, C, const MUT: bool>;
    type WithDelayedArgument<F>;
}

impl<T, P, IVP, Integrator, OnStep: Append, OnStart: Append, OnStop: Append, OnLoc: Append>
    EventTransitions
    for Solver<T, P, SolverConfig<IVP, Integrator, EventConfig<OnStep, OnStart, OnStop, OnLoc>>>
{
    type WithOnStep<C> = Solver<
        T,
        P,
        SolverConfig<
            IVP,
            Integrator,
            EventConfig<OnStep::Output<StateFn<T, P, (), C>>, OnStart, OnStop, OnLoc>,
        >,
    >;
    type WithOnStart<C, const MUT: bool> = Solver<
        T,
        P,
        SolverConfig<
            IVP,
            Integrator,
            EventConfig<OnStep, OnStart::Output<StateFn<T, P, (), C, MUT>>, OnStop, OnLoc>,
        >,
    >;
    type WithOnStop<C> = Solver<
        T,
        P,
        SolverConfig<
            IVP,
            Integrator,
            EventConfig<OnStep, OnStart, OnStop::Output<StateFn<T, P, (), C>>, OnLoc>,
        >,
    >;
    type WithOn<L, C, const MUT: bool> = Solver<
        T,
        P,
        SolverConfig<
            IVP,
            Integrator,
            EventConfig<OnStep, OnStart, OnStop, OnLoc::Output<LocatedEvent<T, P, L, C, MUT>>>,
        >,
    >;
    type WithDelayedArgument<F> = Solver<
        T,
        P,
        SolverConfig<
            IVP,
            Integrator,
            EventConfig<OnStep, OnStart, OnStop, OnLoc::Output<DelayLocator<T, P, F>>>,
        >,
    >;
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

impl<T, P, IVP, Integrator, Events> Solver<T, P, SolverConfig<IVP, Integrator, Events>> {
    fn map_ivp<NewIVP>(
        self,
        update: impl FnOnce(IVP) -> NewIVP,
    ) -> Solver<T, P, SolverConfig<NewIVP, Integrator, Events>> {
        Solver {
            config: SolverConfig {
                ivp: update(self.config.ivp),
                integrator: self.config.integrator,
                events: self.config.events,
            },
            _state_types: self._state_types,
        }
    }

    fn map_integrator<NewIntegrator>(
        self,
        update: impl FnOnce(Integrator) -> NewIntegrator,
    ) -> Solver<T, P, SolverConfig<IVP, NewIntegrator, Events>> {
        Solver {
            config: SolverConfig {
                ivp: self.config.ivp,
                integrator: update(self.config.integrator),
                events: self.config.events,
            },
            _state_types: self._state_types,
        }
    }

    fn map_events<NewEvents>(
        self,
        update: impl FnOnce(Events) -> NewEvents,
    ) -> Solver<T, P, SolverConfig<IVP, Integrator, NewEvents>> {
        Solver {
            config: SolverConfig {
                ivp: self.config.ivp,
                integrator: self.config.integrator,
                events: update(self.config.events),
            },
            _state_types: self._state_types,
        }
    }
}

impl<T, P, Equation, Initial, Interval, Integrator, Events>
    Solver<T, P, SolverConfig<IVPConfig<T, Equation, Initial, Interval>, Integrator, Events>>
{
    /// Seeds discontinuities for delay propagation.
    pub fn initial_disco(mut self, initial_disco: impl Into<Vec<(T, usize)>>) -> Self {
        self.config.ivp.initial_disco = initial_disco.into();
        self
    }

    /// Sets the length of the retained history.
    pub fn max_delay(mut self, max_delay: T) -> Self {
        self.config.ivp.max_delay = max_delay;
        self
    }

    pub fn initial<NewInitial>(
        self,
        initial: NewInitial,
    ) -> <Self as IVPTransitions>::WithInitial<NewInitial> {
        self.map_ivp(|ivp| IVPConfig {
            equation: ivp.equation,
            initial,
            initial_disco: ivp.initial_disco,
            interval: ivp.interval,
            max_delay: ivp.max_delay,
        })
    }

    pub fn interval<NewInterval>(
        self,
        interval: NewInterval,
    ) -> <Self as IVPTransitions>::WithInterval<NewInterval> {
        self.map_ivp(|ivp| IVPConfig {
            equation: ivp.equation,
            initial: ivp.initial,
            initial_disco: ivp.initial_disco,
            interval,
            max_delay: ivp.max_delay,
        })
    }
}

impl<T, P, IVP, const S: usize, const I: usize, Stepsize, Events>
    Solver<T, P, SolverConfig<IVP, IntegratorConfig<T, S, I, Stepsize>, Events>>
{
    pub fn stepsize<NewStepsize>(
        self,
        stepsize: NewStepsize,
    ) -> <Self as IntegratorTransitions>::WithStepsize<NewStepsize> {
        self.map_integrator(|integrator| IntegratorConfig {
            rk: integrator.rk,
            stepsize,
        })
    }

    pub fn rk<const NEW_S: usize, const NEW_I: usize>(
        self,
        rk: ButcherTableu<T, NEW_S, NEW_I>,
    ) -> <Self as IntegratorTransitions>::WithRK<NEW_S, NEW_I> {
        self.map_integrator(|integrator| IntegratorConfig {
            rk,
            stepsize: integrator.stepsize,
        })
    }
}

impl<
    T: RealField + Copy,
    P: RealVectorSpace<T>,
    const S: usize,
    const I: usize,
    Equation,
    Initial,
    Interval,
    Stepsize,
    Events,
>
    Solver<
        T,
        P,
        SolverConfig<
            IVPConfig<T, Equation, Initial, Interval>,
            IntegratorConfig<T, S, I, Stepsize>,
            Events,
        >,
    >
{
    pub fn equation<F: FnMut(&StateRef<T, P, S, I, Initial>) -> P>(
        self,
        equation: F,
    ) -> <Self as IVPTransitions>::WithEquation<F> {
        self.map_ivp(|ivp| IVPConfig {
            equation: StateFn::new(equation),
            initial: ivp.initial,
            initial_disco: ivp.initial_disco,
            interval: ivp.interval,
            max_delay: ivp.max_delay,
        })
    }
}

impl<
    T: RealField + Copy,
    P: RealVectorSpace<T>,
    const S: usize,
    const I: usize,
    Equation,
    Initial,
    Interval,
    Stepsize,
    OnStep: Append,
    OnStart: Append,
    OnStop: Append,
    OnLoc: Append,
>
    Solver<
        T,
        P,
        SolverConfig<
            IVPConfig<T, Equation, Initial, Interval>,
            IntegratorConfig<T, S, I, Stepsize>,
            EventConfig<OnStep, OnStart, OnStop, OnLoc>,
        >,
    >
{
    pub fn on_step<C: FnMut(&StateRef<T, P, S, I, Initial>)>(
        self,
        callback: C,
    ) -> <Self as EventTransitions>::WithOnStep<C> {
        self.map_events(|events| EventConfig {
            on_step: events.on_step.append(StateFn::new(callback)),
            on_start: events.on_start,
            on_stop: events.on_stop,
            on_loc: events.on_loc,
        })
    }

    pub fn on_start<C: FnMut(&StateRef<T, P, S, I, Initial>)>(
        self,
        callback: C,
    ) -> <Self as EventTransitions>::WithOnStart<C, false> {
        self.map_events(|events| EventConfig {
            on_step: events.on_step,
            on_start: events.on_start.append(StateFn::new(callback)),
            on_stop: events.on_stop,
            on_loc: events.on_loc,
        })
    }

    pub fn on_stop<C: FnMut(&StateRef<T, P, S, I, Initial>)>(
        self,
        callback: C,
    ) -> <Self as EventTransitions>::WithOnStop<C> {
        self.map_events(|events| EventConfig {
            on_step: events.on_step,
            on_start: events.on_start,
            on_stop: events.on_stop.append(StateFn::new(callback)),
            on_loc: events.on_loc,
        })
    }

    pub fn on_start_mut<C: FnMut(&mut StateRefMut<T, P, S, I, Initial>)>(
        self,
        callback: C,
    ) -> <Self as EventTransitions>::WithOnStart<C, true> {
        self.map_events(|events| EventConfig {
            on_step: events.on_step,
            on_start: events.on_start.append(StateFn::new_mut(callback)),
            on_stop: events.on_stop,
            on_loc: events.on_loc,
        })
    }

    pub fn on<L: Locate<T, P, S, I, Initial>, C: FnMut(&StateRef<T, P, S, I, Initial>)>(
        self,
        loc: L,
        callback: C,
    ) -> <Self as EventTransitions>::WithOn<L, C, false>
    where
        Initial: InitialCondition<T, P>,
    {
        self.map_events(|events| EventConfig {
            on_step: events.on_step,
            on_start: events.on_start,
            on_stop: events.on_stop,
            on_loc: events.on_loc.append(DedupLocF {
                last_call: None,
                loc_f: LocCallback(loc, StateFn::new(callback)),
            }),
        })
    }

    pub fn on_mut<L: Locate<T, P, S, I, Initial>, C: FnMut(&mut StateRefMut<T, P, S, I, Initial>)>(
        self,
        loc: L,
        callback: C,
    ) -> <Self as EventTransitions>::WithOn<L, C, true>
    where
        Initial: InitialCondition<T, P>,
    {
        self.map_events(|events| EventConfig {
            on_step: events.on_step,
            on_start: events.on_start,
            on_stop: events.on_stop,
            on_loc: events.on_loc.append(DedupLocF {
                last_call: None,
                loc_f: LocCallback(loc, StateFn::new_mut(callback)),
            }),
        })
    }

    pub fn with_delayed_argument<Delayed: FnMut(&StateRef<T, P, S, I, Initial>) -> T>(
        self,
        delayed: Delayed,
        smoothing_order: usize,
    ) -> <Self as EventTransitions>::WithDelayedArgument<Delayed>
    where
        Initial: InitialCondition<T, P>,
    {
        self.map_events(|events| EventConfig {
            on_step: events.on_step,
            on_start: events.on_start,
            on_stop: events.on_stop,
            on_loc: events
                .on_loc
                .append(Locator::<T, P>::propagated_discontinuity(
                    delayed,
                    smoothing_order,
                )),
        })
    }

    pub fn with_const_delay(
        self,
        delay: T,
        smoothing_order: usize,
    ) -> <Self as EventTransitions>::WithDelayedArgument<
        impl FnMut(&StateRef<T, P, S, I, Initial>) -> T,
    >
    where
        Initial: InitialCondition<T, P>,
    {
        let max_delay = self.config.ivp.max_delay.max(delay);
        self.max_delay(max_delay)
            .with_delayed_argument(move |s| s.t - delay, smoothing_order)
    }

    pub fn run(self) -> crate::state::State<T, P, S, I, Initial>
    where
        Equation: crate::state::EvalState<T, P, S, I, Initial, P>,
        Interval: crate::interval::IntegrationInterval<T>,
        Initial: crate::initial_condition::InitialCondition<T, P>,
        Stepsize: StepsizeController<T, P>,
        OnStart: crate::state::EvalMutStateFnHList<T, P, S, I, Initial, ()>,
        OnStep: crate::state::EvalMutStateFnHList<T, P, S, I, Initial, ()>,
        OnStop: crate::state::EvalMutStateFnHList<T, P, S, I, Initial, ()>,
        OnLoc: crate::loc::loc_hlist::HListLocateEarliest<T, P, S, I, Initial>
            + crate::state::EvalMutStateFnHList<T, P, S, I, Initial, ()>,
    {
        let SolverConfig {
            ivp,
            integrator,
            mut events,
        } = self.config;
        let t_init = ivp.interval.start_bound();
        let t_end = ivp.interval.end_bound();

        let mut rhs = ivp.equation;
        let mut state = crate::state::State::new(
            t_init,
            ivp.max_delay,
            ivp.initial,
            ivp.initial_disco.into(),
            integrator.rk,
        );

        let mut stepsize = integrator.stepsize;

        events.on_start.eval_mut(&mut state);
        events.on_step.eval_mut(&mut state);

        while state.t_curr < t_end {
            state.make_step(&mut rhs, stepsize.get().min(t_end - state.t_curr));
            while stepsize.update(&state.e_curr) == StepStatus::Rejected {
                state.undo_step();
                state.make_step(&mut rhs, stepsize.get().min(t_end - state.t_curr));
            }

            if let Some((index, time)) = events.on_loc.locate_earliest(&state)
                && time >= state.t_prev
            {
                state.undo_step();
                state.make_step(&mut rhs, time - state.t_curr);
                state.commit_step();
                state.make_zero_step();
                events.on_loc.eval_mut_at_index(&mut state, index);
            }
            state.commit_step();
            events.on_step.eval_mut(&mut state);
        }
        events.on_stop.eval_mut(&mut state);

        state
    }
}
