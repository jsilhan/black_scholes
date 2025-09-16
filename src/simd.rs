use crate::num::Num;
use wide::{f32x8, f64x4, CmpLt, CmpGt};
use num_traits::FloatConst;

macro_rules! bs_simd_impl {
    ($T:ty, $S:ty) => {
        fn erf(x: $T) -> $T {
            let t = x.cmp_lt(<$T>::zero()).blend(<$T>::from_f64(-1.0), <$T>::one());
            let e = x.abs();
            const N: $S = 0.3275911;
            const A: $S = 0.254829592;
            const R: $S = -0.284496736;
            const I: $S = 1.421413741;
            const L: $S = -1.453152027;
            const D: $S = 1.061405429;
            let u = <$T>::one() / (<$T>::one() + <$T>::splat(N) * e);
            let m = <$T>::one()
                - (((((<$T>::splat(D) * u + <$T>::splat(L)) * u + <$T>::splat(I)) * u
                    + <$T>::splat(R))
                    * u
                    + <$T>::splat(A))
                    * u)
                    * (-e * e).exp();
            t * m
        }

        fn phi(e: $T) -> $T {
            let v = <$T>::from_f64(0.5) * (<$T>::one() + erf(e / <$T>::splat(<$S as FloatConst>::SQRT_2())));
            let min = <$T>::from_f64(-1.0e5);
            let max = <$T>::from_f64(1.0e5);

            let zero_mask = e.cmp_lt(min);
            let one_mask = e.cmp_gt(max);
            let v = zero_mask.blend(<$T>::zero(), v);
            let v = one_mask.blend(<$T>::one(), v);
            v
        }

        fn pdf(x: $T, mu: $T, sigma: $T) -> $T {
            (-<$T>::one() * (x - mu) * (x - mu) / (<$T>::two() * sigma * sigma)).exp()
                / (sigma * (<$T>::two() * <$T>::splat(<$S as FloatConst>::PI())).sqrt())
        }

        pub(crate) fn call(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d = years_to_expiry.sqrt();
            let rd = volatility * d;
            let vs2 = (volatility * volatility) / <$T>::two();
            let ssln = (spot / strike).ln();
            let il = risk_free_rate - dividend_yield;
            let d1 = (<$T>::one() / rd) * (ssln + (il + vs2) * years_to_expiry);
            let d2 = d1 - rd;
            let la = (-dividend_yield * years_to_expiry).exp();
            let ia = (-risk_free_rate * years_to_expiry).exp();
            let g = strike * ia;
            let o = phi(d1);
            let c = phi(d2);
            o * spot * la - c * g
        }

        pub(crate) fn put(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d = years_to_expiry.sqrt();
            let rd = volatility * d;
            let vs2 = (volatility * volatility) / <$T>::two();
            let ssln = (spot / strike).ln();
            let il = risk_free_rate - dividend_yield;
            let d1 = (<$T>::one() / rd) * (ssln + (il + vs2) * years_to_expiry);
            let d2 = d1 - rd;
            let la = (-dividend_yield * years_to_expiry).exp();
            let ia = (-risk_free_rate * years_to_expiry).exp();
            let g = strike * ia;
            let o = phi(d1);
            let c = phi(d2);
            (<$T>::one() - c) * g - (<$T>::one() - o) * spot * la
        }

        pub(crate) fn call_delta(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d = years_to_expiry.sqrt();
            let rd = volatility * d;
            let vs2 = (volatility * volatility) / <$T>::two();
            let ssln = (spot / strike).ln();
            let il = risk_free_rate - dividend_yield;
            let d1 = (<$T>::one() / rd) * (ssln + (il + vs2) * years_to_expiry);
            let la = (-dividend_yield * years_to_expiry).exp();
            let o = phi(d1);
            la * o
        }

        pub(crate) fn put_delta(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d = years_to_expiry.sqrt();
            let rd = volatility * d;
            let vs2 = (volatility * volatility) / <$T>::two();
            let ssln = (spot / strike).ln();
            let il = risk_free_rate - dividend_yield;
            let d1 = (<$T>::one() / rd) * (ssln + (il + vs2) * years_to_expiry);
            let la = (-dividend_yield * years_to_expiry).exp();
            let o = phi(d1);
            la * (o - <$T>::one())
        }

        pub(crate) fn vega(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d = years_to_expiry.sqrt();
            let rd = volatility * d;
            let vs2 = (volatility * volatility) / <$T>::two();
            let ssln = (spot / strike).ln();
            let il = risk_free_rate - dividend_yield;
            let d1 = (<$T>::one() / rd) * (ssln + (il + vs2) * years_to_expiry);
            let v = pdf(d1, <$T>::zero(), <$T>::one());
            let la = (-dividend_yield * years_to_expiry).exp();
            spot * la * v * d
        }

        pub(crate) fn gamma(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d = years_to_expiry.sqrt();
            let rd = volatility * d;
            let vs2 = (volatility * volatility) / <$T>::two();
            let ssln = (spot / strike).ln();
            let il = risk_free_rate - dividend_yield;
            let d1 = (<$T>::one() / rd) * (ssln + (il + vs2) * years_to_expiry);
            let v = pdf(d1, <$T>::zero(), <$T>::one());
            let la = (-dividend_yield * years_to_expiry).exp();
            la * v / (spot * volatility * d)
        }
    };
}

pub mod f64x4_impl {
    use super::*;
    bs_simd_impl!(f64x4, f64);
}

pub mod f32x8_impl {
    use super::*;
    bs_simd_impl!(f32x8, f32);
}

#[cfg(test)]
mod tests {
    use super::{f32x8_impl, f64x4_impl};
    use crate::bs_single::{f32_impl, f64_impl};
    use bytemuck::cast;
    use wide::{f32x8, f64x4};

    #[test]
    fn call_check_f32() {
        for i in (50..200).step_by(1) {
            let spot = 60.0f32;
            let strike = i as f32;
            let years_to_expiry = (i as f32 / 4.0) / 252.0;
            let risk_free_rate = 0.02f32;
            let volatility = 0.2f32;
            let dividend_yield = 0.01f32 + (i as f32 / 100.0);

            let expected = f32_impl::call(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );

            let actual: [f32; 8] = cast(f32x8_impl::call(
                f32x8::splat(spot),
                f32x8::splat(strike),
                f32x8::splat(volatility),
                f32x8::splat(risk_free_rate),
                f32x8::splat(dividend_yield),
                f32x8::splat(years_to_expiry),
            ));
            assert!((actual[0] - expected).abs() < 0.0001);
        }
    }

    #[test]
    fn call_check_f64() {
        for i in (50..200).step_by(1) {
            let spot = 60.0;
            let strike = i as f64;
            let years_to_expiry = (i as f64 / 4.0) / 252.0;
            let risk_free_rate = 0.02;
            let volatility = 0.2;
            let dividend_yield = 0.01 + (i as f64 / 100.0);

            let expected = f64_impl::call(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );

            let actual: [f64; 4] = cast(f64x4_impl::call(
                f64x4::splat(spot),
                f64x4::splat(strike),
                f64x4::splat(volatility),
                f64x4::splat(risk_free_rate),
                f64x4::splat(dividend_yield),
                f64x4::splat(years_to_expiry),
            ));
            assert!((actual[0] - expected).abs() < 0.00001);
        }
    }
}
