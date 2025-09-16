///! # BSPricer
///! Scalar and Vectorised version of:
///!
///! * Black scholes
///! * Greeks
///! * Binomial
///! * Implied vol
///! * Implied Interest rates
///! * Strike from delta
///!
///! This library depends on the [wide](https://crates.io/crates/wide) library which provides the crucial math functions exp/log/pow/cdf in vectorised versions. This makes the difference of over 50%
///! compared to the serial versions of this function.
///!
///! Somewhat surprisingly on the (admittedly) small sample of PCs I've run it on with FMA/AVX instructions, the code generated is a touch faster than the equivalent with Intel's ISPC. That's probably due to instruction scheduling and cache differences.
///!
///! Compared to any other open source version of black scholes pricing I've found online, I believe this is the fastest CPU version. GPU versions can be faster depending on the circumstances
///!
///! On an i5 7300HQ I'm seeing 100,000,000 prices calculated per second.  YMMV
///!
///! Compared to a serialised version of around 1800ms
pub mod bs;
mod num;
mod simd;
mod bs_single;
pub use bs::{
    bs_call_f32, bs_call_f64, bs_put_f32, bs_put_f64, call_delta_f32, call_delta_f64,
    put_delta_f32, put_delta_f64, vega_f32, vega_f64, gamma_f32, gamma_f64, Greeks, OptionDir,
};
pub use bs_single::{f32_impl as bs_single_f32, f64_impl as bs_single_f64};
