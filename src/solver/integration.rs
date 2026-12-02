use hlist2::ops::Append;
use nalgebra::RealField;

use crate::{
    initial_condition::InitialCondition,
    interval::IntegrationInterval,
    loc::loc_hlist::HListLocateEarliest,
    state::{EvalMutStateFnHList, EvalState, State},
    stepsize::{StepStatus, StepsizeController},
    traits::RealVectorSpace,
};

use super::{EventConfig, IVPConfig, IntegratorConfig, Solver, SolverConfig};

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
    pub fn run(self) -> State<T, P, S, I, Initial>
    where
        Equation: EvalState<T, P, S, I, Initial, P>,
        Interval: IntegrationInterval<T>,
        Initial: InitialCondition<T, P>,
        Stepsize: StepsizeController<T, P>,
        OnStart: EvalMutStateFnHList<T, P, S, I, Initial, ()>,
        OnStep: EvalMutStateFnHList<T, P, S, I, Initial, ()>,
        OnStop: EvalMutStateFnHList<T, P, S, I, Initial, ()>,
        OnLoc:
            HListLocateEarliest<T, P, S, I, Initial> + EvalMutStateFnHList<T, P, S, I, Initial, ()>,
    {
        let SolverConfig {
            ivp,
            integrator,
            mut events,
        } = self.config;
        let t_init = ivp.interval.start_bound();
        let t_end = ivp.interval.end_bound();

        let mut rhs = ivp.equation;
        let mut state = State::new(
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
            state.make_step(
                &mut rhs,
                &integrator.rk,
                stepsize.get().min(t_end - state.t_curr),
            );
            while stepsize.update(&state.e_curr) == StepStatus::Rejected {
                state.undo_step();
                state.make_step(
                    &mut rhs,
                    &integrator.rk,
                    stepsize.get().min(t_end - state.t_curr),
                );
            }

            if let Some((index, time)) = events.on_loc.locate_earliest(&state)
                && time >= state.t_prev
            {
                state.undo_step();
                state.make_step(&mut rhs, &integrator.rk, time - state.t_curr);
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
