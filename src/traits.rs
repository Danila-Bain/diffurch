use std::{
    marker::PhantomData,
    ops::{Add, AddAssign, Div, Mul, Neg, Sub},
};

use nalgebra::RealField;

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
pub struct Polynomial<const TERMS: usize, T, P> {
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

    pub fn eval(&self, x: T) {
        self.coefficients
            .iter()
            .rev()
            .fold(P::zero(), |acc, &coef| coef + acc * x);
    }
}
