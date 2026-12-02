use std::{
    marker::PhantomData,
    ops::{Add, AddAssign, Div, Mul, Neg, Sub},
};

use nalgebra::RealField;
use num_traits::{FromPrimitive, Zero};

// use nalgebra::{Complex, RealField, SMatrix};

pub trait RealVectorSpace<T: RealField>:
    Clone
    + Copy
    + std::fmt::Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + AddAssign
    + Mul<T, Output = Self>
    + Div<T, Output = Self>
    + Neg<Output = Self>
    + num_traits::Zero
{
}

impl<T: RealField + Copy, Y> RealVectorSpace<T> for Y where
    Y: Clone
        + Copy
        + std::fmt::Debug
        + Add<Output = Self>
        + Sub<Output = Self>
        + AddAssign
        + Mul<T, Output = Self>
        + Div<T, Output = Self>
        + Neg<Output = Self>
        + num_traits::Zero
{
}

/// Polynimal coefficient representation with lower indexes corresponding to lower powers.
#[derive(Clone, Copy, Debug)]
pub struct Polynomial<const TERMS: usize, T = f64, P = f64> {
    pub coefficients: [P; TERMS],
    _variable_type: PhantomData<T>,
}

impl<const TERMS: usize, T: RealField + Copy, P: RealVectorSpace<T>> Polynomial<TERMS, T, P> {
    pub fn new(coefficients: [P; TERMS]) -> Self {
        Self {
            coefficients,
            _variable_type: PhantomData,
        }
    }

    pub fn eval(&self, x: T) -> P {
        self.coefficients
            .iter()
            .rev()
            .fold(P::zero(), |acc, &coef| coef + acc * x)
    }

    pub fn eval_derivative(&self, x: T) -> P
    where
        T: FromPrimitive,
    {
        self.coefficients
            .iter()
            .enumerate()
            .skip(1)
            .rev()
            .fold(P::zero(), |acc, (power, &coef)| {
                coef * T::from_usize(power).unwrap() + acc * x
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_polynomial() {
        let p = Polynomial::<3>::new([1., 0., 1.]);
        assert_eq!(p.eval(0.), 1.);
        assert_eq!(p.eval(1.), 2.);
        assert_eq!(p.eval(-1.), 2.);
        assert_eq!(p.eval(2.), 5.);
    }

    #[test]
    fn eval_derivative_polynomial() {
        let p = Polynomial::<3>::new([1., 0., 1.]);
        assert_eq!(p.eval_derivative(0.), 0.);
        assert_eq!(p.eval_derivative(1.), 2.);
        assert_eq!(p.eval_derivative(-1.), -2.);

        let p = Polynomial::<5>::new([0., 0., 0., 0., 1.]);
        assert_eq!(p.eval_derivative(0.), 0.);
        assert_eq!(p.eval_derivative(1.), 4.);

        let p = Polynomial::<5>::new([1., 1., 1., 1., 1.]);
        assert_eq!(p.eval_derivative(0.), 1.);
        assert_eq!(p.eval_derivative(1.), 10.);
    }
}
