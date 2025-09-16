fn erf(x: f64) -> f64 {
    let t = x.signum();
    let e = x.abs();
    const N: f64 = 0.3275911;
    const A: f64 = 0.254829592;
    const R: f64 = -0.284496736;
    const I: f64 = 1.421413741;
    const L: f64 = -1.453152027;
    const D: f64 = 1.061405429;
    let u = 1.0 / (1.0 + N * e);
    let m = 1.0 - ((((D * u + L) * u + I) * u + R) * u + A) * u * (-e * e).exp();
    t * m
}

fn phi(e: f64) -> f64 {
    0.5 * (1.0 + erf(e / std::f64::consts::SQRT_2))
}

fn pdf(x: f64, mu: f64, sigma: f64) -> f64 {
    (-0.5 * ((x - mu) / sigma).powi(2)).exp() / (sigma * (2.0 * std::f64::consts::PI).sqrt())
}

macro_rules! bs_single_impl {
    ($T:ty) => {
        fn get_d1(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            expiry: $T,
        ) -> $T {
            ((spot / strike).ln()
                + (risk_free_rate - dividend_yield + volatility * volatility / 2.0) * expiry)
                / (volatility * expiry.sqrt())
        }

        fn get_d2(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            expiry: $T,
        ) -> $T {
            ((spot / strike).ln()
                + (risk_free_rate - dividend_yield - volatility * volatility / 2.0) * expiry)
                / (volatility * expiry.sqrt())
        }

        pub(crate) fn call(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d1 = get_d1(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd1 = phi(d1 as f64) as $T;
            let d2 = get_d2(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd2 = phi(d2 as f64) as $T;
            spot * (-dividend_yield * years_to_expiry).exp() * nd1
                - strike * (-risk_free_rate * years_to_expiry).exp() * nd2
        }

        pub(crate) fn put(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d1 = get_d1(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd1 = phi(d1 as f64) as $T;
            let d2 = get_d2(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd2 = phi(d2 as f64) as $T;
            strike * (-risk_free_rate * years_to_expiry).exp() * (1.0 - nd2)
                - spot * (-dividend_yield * years_to_expiry).exp() * (1.0 - nd1)
        }

        pub(crate) fn call_delta(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d1 = get_d1(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd1 = phi(d1 as f64) as $T;
            (-dividend_yield * years_to_expiry).exp() * nd1
        }

        pub(crate) fn put_delta(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d1 = get_d1(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd1 = phi(d1 as f64) as $T;
            (-dividend_yield * years_to_expiry).exp() * (nd1 - 1.0)
        }

        pub(crate) fn vega(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d1 = get_d1(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd1 = pdf(d1 as f64, 0.0, 1.0) as $T;
            spot * (-dividend_yield * years_to_expiry).exp() * nd1 * years_to_expiry.sqrt()
        }

        pub(crate) fn gamma(
            spot: $T,
            strike: $T,
            volatility: $T,
            risk_free_rate: $T,
            dividend_yield: $T,
            years_to_expiry: $T,
        ) -> $T {
            let d1 = get_d1(
                spot,
                strike,
                volatility,
                risk_free_rate,
                dividend_yield,
                years_to_expiry,
            );
            let nd1 = pdf(d1 as f64, 0.0, 1.0) as $T;
            (-dividend_yield * years_to_expiry).exp() * nd1
                / (spot * volatility * years_to_expiry.sqrt())
        }
    };
}

pub mod f64_impl {
    use super::*;
    bs_single_impl!(f64);
}

pub mod f32_impl {
    use super::*;
    bs_single_impl!(f32);
}

#[cfg(test)]
mod tests {
    use super::f64_impl as bs_f64;
    use super::f32_impl as bs_f32;

    #[test]
    fn basic_tests_f64() {
        let spot = 100.0;
        let strike = 100.0;
        let years_to_expiry = 24.0 / 252.0;
        let risk_free_rate = 0.02;
        let volatility = 0.2;
        let dividend_yield = 0.00;

        let call_s = bs_f64::call(
            spot,
            strike,
            volatility,
            risk_free_rate,
            dividend_yield,
            years_to_expiry,
        );
        let put_s = bs_f64::put(
            spot,
            strike,
            volatility,
            risk_free_rate,
            dividend_yield,
            years_to_expiry,
        );
        assert!((call_s - 2.5559196).abs() < 0.00001);
        assert!((put_s - 2.3656273).abs() < 0.00001);
    }

    #[test]
    fn basic_tests_f32() {
        let spot = 100.0f32;
        let strike = 100.0f32;
        let years_to_expiry = 24.0f32 / 252.0f32;
        let risk_free_rate = 0.02f32;
        let volatility = 0.2f32;
        let dividend_yield = 0.00f32;

        let call_s = bs_f32::call(
            spot,
            strike,
            volatility,
            risk_free_rate,
            dividend_yield,
            years_to_expiry,
        );
        let put_s = bs_f32::put(
            spot,
            strike,
            volatility,
            risk_free_rate,
            dividend_yield,
            years_to_expiry,
        );
        assert!((call_s - 2.5559196).abs() < 0.00001);
        assert!((put_s - 2.3656273).abs() < 0.00001);
    }
}
