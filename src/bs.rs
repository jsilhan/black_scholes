use crate::{bs_single, simd};
use crate::num::Num;

/// A container for all the greeks
#[derive(Debug)]
pub struct Greeks<T> {
    pub pv: Vec<T>,
    pub delta: Vec<T>,
    pub theta: Vec<T>,
    pub gamma: Vec<T>,
    pub rho: Vec<T>,
    pub vega: Vec<T>,
}

/// Specify whether an option is put or call
#[derive(PartialEq, Debug, Copy, Clone, PartialOrd)]
pub enum OptionDir {
    CALL = 1,
    PUT = -1,
}

fn price_loop<T: Num, F>(
    spot: &[T::Underlying],
    strike: &[T::Underlying],
    volatility: &[T::Underlying],
    risk_free_rate: &[T::Underlying],
    dividend_yield: &[T::Underlying],
    years_to_expiry: &[T::Underlying],
    price_fn: F,
) -> Vec<T::Underlying>
where
    F: Fn(T, T, T, T, T, T) -> T,
{
    let max_idx = spot.len();
    let mut res = Vec::with_capacity(spot.len());
    let step = T::LANES;
    for i in (0..max_idx).step_by(step) {
        let spot_simd = T::from_slice(&spot[i..std::cmp::min(max_idx, i + step)]);
        let strike_simd = T::from_slice(&strike[i..std::cmp::min(max_idx, i + step)]);
        let years_to_expiry_simd =
            T::from_slice(&years_to_expiry[i..std::cmp::min(max_idx, i + step)]);
        let risk_free_rate_simd =
            T::from_slice(&risk_free_rate[i..std::cmp::min(max_idx, i + step)]);
        let volatility_simd = T::from_slice(&volatility[i..std::cmp::min(max_idx, i + step)]);
        let dividend_yield_simd =
            T::from_slice(&dividend_yield[i..std::cmp::min(max_idx, i + step)]);
        let price = price_fn(
            spot_simd,
            strike_simd,
            volatility_simd,
            risk_free_rate_simd,
            dividend_yield_simd,
            years_to_expiry_simd,
        );
        res.extend_from_slice(price.as_slice());
    }
    res
}

macro_rules! create_public_functions {
    ($f_name_f32:ident, $f_name_f64:ident, $simd_f32:path, $simd_f64:path, $scalar_f32:path, $scalar_f64:path) => {
        pub fn $f_name_f64(
            spot: &[f64],
            strike: &[f64],
            volatility: &[f64],
            risk_free_rate: &[f64],
            dividend_yield: &[f64],
            years_to_expiry: &[f64],
        ) -> Vec<f64> {
            if spot.len() < 8 {
                return spot
                    .iter()
                    .zip(strike)
                    .zip(volatility)
                    .zip(risk_free_rate)
                    .zip(dividend_yield)
                    .zip(years_to_expiry)
                    .map(|(((((s, k), v), r), d), y)| $scalar_f64(*s, *k, *v, *r, *d, *y))
                    .collect();
            }
            price_loop::<wide::f64x4, _>(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
                $simd_f64,
            )
        }

        pub fn $f_name_f32(
            spot: &[f32],
            strike: &[f32],
            volatility: &[f32],
            risk_free_rate: &[f32],
            dividend_yield: &[f32],
            years_to_expiry: &[f32],
        ) -> Vec<f32> {
            if spot.len() < 8 {
                return spot
                    .iter()
                    .zip(strike)
                    .zip(volatility)
                    .zip(risk_free_rate)
                    .zip(dividend_yield)
                    .zip(years_to_expiry)
                    .map(|(((((s, k), v), r), d), y)| $scalar_f32(*s, *k, *v, *r, *d, *y))
                    .collect();
            }
            price_loop::<wide::f32x8, _>(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
                $simd_f32,
            )
        }
    };
}

create_public_functions!(
    bs_call_f32,
    bs_call_f64,
    simd::f32x8_impl::call,
    simd::f64x4_impl::call,
    bs_single::f32_impl::call,
    bs_single::f64_impl::call
);

create_public_functions!(
    bs_put_f32,
    bs_put_f64,
    simd::f32x8_impl::put,
    simd::f64x4_impl::put,
    bs_single::f32_impl::put,
    bs_single::f64_impl::put
);

create_public_functions!(
    call_delta_f32,
    call_delta_f64,
    simd::f32x8_impl::call_delta,
    simd::f64x4_impl::call_delta,
    bs_single::f32_impl::call_delta,
    bs_single::f64_impl::call_delta
);

create_public_functions!(
    put_delta_f32,
    put_delta_f64,
    simd::f32x8_impl::put_delta,
    simd::f64x4_impl::put_delta,
    bs_single::f32_impl::put_delta,
    bs_single::f64_impl::put_delta
);

create_public_functions!(
    vega_f32,
    vega_f64,
    simd::f32x8_impl::vega,
    simd::f64x4_impl::vega,
    bs_single::f32_impl::vega,
    bs_single::f64_impl::vega
);

create_public_functions!(
    gamma_f32,
    gamma_f64,
    simd::f32x8_impl::gamma,
    simd::f64x4_impl::gamma,
    bs_single::f32_impl::gamma,
    bs_single::f64_impl::gamma
);

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_greek {
        ($test_name:ident, $simd_func:ident, $scalar_func:path, $T:ty, $tol:expr) => {
            #[test]
            fn $test_name() {
                let spot = [
                    110.0 as $T,
                    110.0 as $T,
                    110.0 as $T,
                    110.0 as $T,
                    110.0 as $T,
                    110.0 as $T,
                    110.0 as $T,
                    110.0 as $T,
                ];
                let strike = [
                    120.0 as $T,
                    120.0 as $T,
                    120.0 as $T,
                    120.0 as $T,
                    120.0 as $T,
                    120.0 as $T,
                    120.0 as $T,
                    120.0 as $T,
                ];
                let y2e = 25.0 as $T / 252.0 as $T;
                let years_to_expiry = [y2e, y2e, y2e, y2e, y2e, y2e, y2e, y2e];
                let risk_free_rate = [
                    0.02 as $T,
                    0.02 as $T,
                    0.02 as $T,
                    0.02 as $T,
                    0.02 as $T,
                    0.02 as $T,
                    0.02 as $T,
                    0.02 as $T,
                ];
                let volatility = [
                    0.15 as $T,
                    0.16 as $T,
                    0.17 as $T,
                    0.18 as $T,
                    0.19 as $T,
                    0.20 as $T,
                    0.21 as $T,
                    0.22 as $T,
                ];
                let dividend_yield = [
                    0.05 as $T,
                    0.05 as $T,
                    0.05 as $T,
                    0.05 as $T,
                    0.05 as $T,
                    0.05 as $T,
                    0.05 as $T,
                    0.05 as $T,
                ];

                let simd_result = $simd_func(
                    &spot,
                    &strike,
                    &volatility,
                    &risk_free_rate,
                    &dividend_yield,
                    &years_to_expiry,
                );

                let scalar_result: Vec<_> = spot
                    .iter()
                    .zip(&strike)
                    .zip(&volatility)
                    .map(|((s, k), v)| {
                        $scalar_func(
                            *s,
                            *k,
                            *v,
                            risk_free_rate[0],
                            dividend_yield[0],
                            years_to_expiry[0],
                        )
                    })
                    .collect();

                for (simd, scalar) in simd_result.iter().zip(scalar_result) {
                    assert!((simd - scalar).abs() < $tol as $T);
                }
            }
        };
    }

    test_greek!(test_call_f64, bs_call_f64, bs_single::f64_impl::call, f64, 0.00001);
    test_greek!(test_call_f32, bs_call_f32, bs_single::f32_impl::call, f32, 0.0001);
    test_greek!(test_put_f64, bs_put_f64, bs_single::f64_impl::put, f64, 0.00001);
    test_greek!(test_put_f32, bs_put_f32, bs_single::f32_impl::put, f32, 0.0001);
    test_greek!(test_call_delta_f64, call_delta_f64, bs_single::f64_impl::call_delta, f64, 0.00001);
    test_greek!(test_call_delta_f32, call_delta_f32, bs_single::f32_impl::call_delta, f32, 0.0001);
    test_greek!(test_put_delta_f64, put_delta_f64, bs_single::f64_impl::put_delta, f64, 0.00001);
    test_greek!(test_put_delta_f32, put_delta_f32, bs_single::f32_impl::put_delta, f32, 0.0001);
    test_greek!(test_vega_f64, vega_f64, bs_single::f64_impl::vega, f64, 0.00001);
    test_greek!(test_vega_f32, vega_f32, bs_single::f32_impl::vega, f32, 0.0001);
    test_greek!(test_gamma_f64, gamma_f64, bs_single::f64_impl::gamma, f64, 0.00001);
    test_greek!(test_gamma_f32, gamma_f32, bs_single::f32_impl::gamma, f32, 0.0001);
}
