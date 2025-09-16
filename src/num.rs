use bytemuck::Pod;
use std::ops::{Add, Div, Mul, Neg, Sub};

pub trait Num:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + Sized
    + Copy
    + Clone
    + PartialEq
    + Pod
{
    type Underlying: Pod + Copy + Clone + PartialOrd + PartialEq + Default + Into<f64>;
    const LANES: usize;

    fn zero() -> Self;
    fn one() -> Self;
    fn two() -> Self;
    fn from_f64(n: f64) -> Self;

    fn splat(value: Self::Underlying) -> Self;
    fn exp(self) -> Self;
    fn ln(self) -> Self;
    fn sqrt(self) -> Self;
    fn mul_add(self, a: Self, b: Self) -> Self;
    fn abs(self) -> Self;
    fn max(self, other: Self) -> Self;

    fn from_slice(slice: &[Self::Underlying]) -> Self;
    fn as_slice(&self) -> &[Self::Underlying];
}

impl Num for f64 {
    type Underlying = f64;
    const LANES: usize = 1;

    fn zero() -> Self {
        0.0
    }
    fn one() -> Self {
        1.0
    }
    fn two() -> Self {
        2.0
    }
    fn from_f64(n: f64) -> Self {
        n
    }

    fn splat(value: Self::Underlying) -> Self {
        value
    }
    fn exp(self) -> Self {
        self.exp()
    }
    fn ln(self) -> Self {
        self.ln()
    }
    fn sqrt(self) -> Self {
        self.sqrt()
    }
    fn mul_add(self, a: Self, b: Self) -> Self {
        self.mul_add(a, b)
    }
    fn abs(self) -> Self {
        self.abs()
    }
    fn max(self, other: Self) -> Self {
        self.max(other)
    }
    fn from_slice(slice: &[Self::Underlying]) -> Self {
        slice[0]
    }
    fn as_slice(&self) -> &[Self::Underlying] {
        std::slice::from_ref(self)
    }
}

impl Num for f32 {
    type Underlying = f32;
    const LANES: usize = 1;

    fn zero() -> Self {
        0.0
    }
    fn one() -> Self {
        1.0
    }
    fn two() -> Self {
        2.0
    }
    fn from_f64(n: f64) -> Self {
        n as f32
    }

    fn splat(value: Self::Underlying) -> Self {
        value
    }
    fn exp(self) -> Self {
        self.exp()
    }
    fn ln(self) -> Self {
        self.ln()
    }
    fn sqrt(self) -> Self {
        self.sqrt()
    }
    fn mul_add(self, a: Self, b: Self) -> Self {
        self.mul_add(a, b)
    }
    fn abs(self) -> Self {
        self.abs()
    }
    fn max(self, other: Self) -> Self {
        self.max(other)
    }
    fn from_slice(slice: &[Self::Underlying]) -> Self {
        slice[0]
    }
    fn as_slice(&self) -> &[Self::Underlying] {
        std::slice::from_ref(self)
    }
}

use wide::{f32x8, f64x4};

impl Num for f64x4 {
    type Underlying = f64;
    const LANES: usize = 4;

    fn zero() -> Self {
        f64x4::splat(0.0)
    }
    fn one() -> Self {
        f64x4::splat(1.0)
    }
    fn two() -> Self {
        f64x4::splat(2.0)
    }
    fn from_f64(n: f64) -> Self {
        f64x4::splat(n)
    }

    fn splat(value: Self::Underlying) -> Self {
        f64x4::splat(value)
    }
    fn exp(self) -> Self {
        self.exp()
    }
    fn ln(self) -> Self {
        self.ln()
    }
    fn sqrt(self) -> Self {
        self.sqrt()
    }
    fn mul_add(self, a: Self, b: Self) -> Self {
        self.mul_add(a, b)
    }
    fn abs(self) -> Self {
        self.abs()
    }
    fn max(self, other: Self) -> Self {
        self.max(other)
    }
    fn from_slice(slice: &[Self::Underlying]) -> Self {
        Self::from(slice)
    }
    fn as_slice(&self) -> &[Self::Underlying] {
        self.as_array_ref()
    }
}

impl Num for f32x8 {
    type Underlying = f32;
    const LANES: usize = 8;

    fn zero() -> Self {
        f32x8::splat(0.0)
    }
    fn one() -> Self {
        f32x8::splat(1.0)
    }
    fn two() -> Self {
        f32x8::splat(2.0)
    }
    fn from_f64(n: f64) -> Self {
        f32x8::splat(n as f32)
    }

    fn splat(value: Self::Underlying) -> Self {
        f32x8::splat(value)
    }
    fn exp(self) -> Self {
        self.exp()
    }
    fn ln(self) -> Self {
        self.ln()
    }
    fn sqrt(self) -> Self {
        self.sqrt()
    }
    fn mul_add(self, a: Self, b: Self) -> Self {
        self.mul_add(a, b)
    }
    fn abs(self) -> Self {
        self.abs()
    }
    fn max(self, other: Self) -> Self {
        self.max(other)
    }
    fn from_slice(slice: &[Self::Underlying]) -> Self {
        Self::from(slice)
    }
    fn as_slice(&self) -> &[Self::Underlying] {
        self.as_array_ref()
    }
}
