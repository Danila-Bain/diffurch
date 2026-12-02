use impl_tools::autoimpl;
use nalgebra::RealField;

use crate::{
    initial_condition::InitialCondition,
    state::state_fn::EvalState,
    traits::{Polynomial, RealVectorSpace},
};
use std::collections::VecDeque;

#[derive(Clone)]
#[autoimpl(Debug ignore self.p_init where T: std::fmt::Debug, P: std::fmt::Debug)]
pub struct StateHistory<T: RealField, P: RealVectorSpace<T>, const S: usize, const I: usize, IC> {
    pub t_span: T,

    pub t_init: T,
    pub p_init: IC,

    pub t_deque: VecDeque<T>,
    pub p_deque: VecDeque<P>,
    pub i_deque: VecDeque<Polynomial<I, T, P>>,

    pub k_deque: VecDeque<[P; S]>,
    pub disco_deque: VecDeque<(T, usize)>,

    pub rk: crate::rk::ButcherTableu<T, S, I>,
}

#[autoimpl(Debug ignore self.history, self.rk, self.k_curr where T: std::fmt::Debug, P: std::fmt::Debug)]
pub struct State<T: RealField + Copy, P: RealVectorSpace<T>, const S: usize, const I: usize, IC> {
    pub history: StateHistory<T, P, S, I, IC>,

    pub t_curr: T,
    pub t_prev: T,

    pub p_curr: P,
    pub p_prev: P,

    pub d_curr: P,
    pub d_prev: P,

    pub e_curr: P,

    pub rk: crate::rk::ButcherTableu<T, S, I>,
    pub k_curr: [P; S],

    pub i_curr: Polynomial<I, T, P>,
}

impl<
    T: RealField + Copy,
    P: RealVectorSpace<T>,
    const S: usize,
    const I: usize,
    IC: InitialCondition<T, P>,
> State<T, P, S, I, IC>
{
    pub fn new(
        t_init: T,
        t_span: T,
        p_init: IC,
        disco_init: VecDeque<(T, usize)>,
        rk: crate::rk::ButcherTableu<T, S, I>,
    ) -> Self {
        let p = p_init.eval::<0>(t_init);
        Self {
            t_curr: t_init,
            t_prev: t_init,
            p_curr: p,
            p_prev: p,
            d_curr: P::zero(),
            d_prev: P::zero(),
            e_curr: P::zero(),
            i_curr: Polynomial::new([P::zero(); I]),
            rk,
            k_curr: [P::zero(); S],
            history: StateHistory {
                rk,
                t_init,
                t_span,
                p_init,
                t_deque: VecDeque::from([t_init]),
                p_deque: VecDeque::from([p]),
                k_deque: VecDeque::new(),
                i_deque: VecDeque::new(),
                disco_deque: disco_init,
            },
        }
    }

    pub fn eval(&self, t: T) -> P {
        if t >= self.t_prev && t <= self.t_curr {
            let t_step = self.t_curr - self.t_prev;
            let theta = (t - self.t_prev) / t_step;
            self.rk
                .dense_output::<0, P>(&self.p_prev, t_step, theta, &self.k_curr)
        } else {
            self.history.eval(t)
        }
    }
    pub fn eval_derivative(&self, t: T) -> P {
        if t >= self.t_prev && t <= self.t_curr {
            let t_step = self.t_curr - self.t_prev;
            let theta = (t - self.t_prev) / t_step;
            self.rk
                .dense_output::<1, P>(&self.p_prev, t_step, theta, &self.k_curr)
        } else {
            self.history.eval_derivative(t)
        }
    }

    pub fn make_step(&mut self, rhs: &mut impl EvalState<T, P, S, I, IC, P>, t_step: T) {
        if self.t_prev != self.t_curr {
            self.k_curr[0] = self.d_curr;
        } else {
            self.k_curr[0] = rhs.eval_curr(self);
        }

        self.t_prev = self.t_curr;
        self.p_prev = self.p_curr;
        self.d_prev = self.d_curr;

        for i in 1..S {
            self.t_curr = self.t_prev + self.rk.c[i] * t_step;
            self.p_curr = self.p_prev
                + (0..i).fold(P::zero(), |acc, j| acc + self.k_curr[j] * self.rk.a[i][j]) * t_step;
            self.k_curr[i] = rhs.eval_curr(self);
        }

        self.p_curr = self.p_prev
            + (0..S).fold(P::zero(), |acc, j| acc + self.k_curr[j] * self.rk.b[j]) * t_step;
        self.t_curr = self.t_prev + t_step;
        self.d_curr = rhs.eval_curr(self);

        self.e_curr = (0..S).fold(P::zero(), |acc, j| {
            acc + self.k_curr[j] * (self.rk.b2[j] - self.rk.b[j])
        }) * t_step;

        self.i_curr = self.rk.dense_output_coefficients(
            &self.p_prev,
            self.t_curr - self.t_prev,
            &self.k_curr,
        );
    }

    pub fn commit_step(&mut self) {
        self.history.t_deque.push_back(self.t_curr);
        self.history.p_deque.push_back(self.p_curr);
        self.history.k_deque.push_back(self.k_curr);
        self.history.i_deque.push_back(self.i_curr);
        let t_tail = self.t_prev - self.history.t_span;
        while let Some(second_t) = self.history.t_deque.get(1)
            && *second_t < t_tail
        {
            self.history.t_deque.pop_front();
            self.history.p_deque.pop_front();
            self.history.k_deque.pop_front();
            self.history.i_deque.pop_front();
        }
        while let Some((t, _order)) = self.history.disco_deque.front()
            && t < &t_tail
        {
            self.history.disco_deque.pop_front();
        }
    }

    pub fn make_zero_step(&mut self) {
        self.t_prev = self.t_curr;
        self.p_prev = self.p_curr;
    }

    pub fn undo_step(&mut self) {
        self.t_curr = self.t_prev;
        self.p_curr = self.p_prev;
        self.d_curr = self.d_prev;
    }
}

impl<
    T: RealField + Copy,
    P: RealVectorSpace<T>,
    const S: usize,
    const I: usize,
    IC: InitialCondition<T, P>,
> StateHistory<T, P, S, I, IC>
{
    pub fn get_interpolation_and_point(&self, t: T) -> (&Polynomial<I, T, P>, T, T) {
        let i = self.t_deque.partition_point(|t_i| t_i <= &t); // first i : t_seq[i] > t
        if i == 0 {
            panic!(
                "Evaluation of state at {:?} in deleted time range (before {:?})",
                maybe_debug::maybe_debug(&t),
                self.t_deque.front().map(maybe_debug::maybe_debug),
            );
        } else if i == self.t_deque.len() {
            panic!(
                "Evaluation of state in a not yet computed time range at {:?} while most recent time in history is {:?}.",
                maybe_debug::maybe_debug(&t),
                self.t_deque.back().map(maybe_debug::maybe_debug)
            );
        }
        let t_prev = self.t_deque[i - 1]; // it is <= t
        let t_next = self.t_deque[i]; // it is > t
        let t_step = t_next - t_prev; // it is non-zero
        let theta = (t - t_prev) / t_step;
        let interpolant = &self.i_deque[i - 1];

        (interpolant, theta, t_step)
    }
    pub fn eval(&self, t: T) -> P {
        if t <= self.t_init {
            self.p_init.eval::<0>(t)
        } else {
            let (interpolant, theta, _) = self.get_interpolation_and_point(t);
            interpolant.eval(theta)
        }
    }
    pub fn eval_derivative(&self, t: T) -> P {
        if t <= self.t_init {
            self.p_init.eval::<1>(t)
        } else {
            let (interpolant, theta, t_step) = self.get_interpolation_and_point(t);
            interpolant.eval_derivative(theta) / t_step
        }
    }
}
