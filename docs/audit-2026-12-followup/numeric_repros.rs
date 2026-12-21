use algo_lib::io::output::Output;
use algo_lib::numbers::floor_sum::floor_sum;
use algo_lib::numbers::integer_sqrt::IntegerSqrt;
use algo_lib::numbers::matrix::Matrix;
use algo_lib::numbers::matrix_series::MatrixPowers;
use algo_lib::numbers::num_utils::UpperDiv;
use algo_lib::numbers::real::Real;
use algo_lib::numbers::series::sum_geometric_series;
use algo_lib::numbers::wide_real::WideReal;

#[test]
fn integer_sqrt_keeps_high_bits_of_u128() {
    assert_eq!((1u128 << 64).sqrt(), Some(1u128 << 32));
}

#[test]
fn integer_sqrt_keeps_high_bits_of_positive_i128() {
    assert_eq!((1i128 << 64).sqrt(), Some(1i128 << 32));
}

fn format_wide_real(value: WideReal) -> String {
    let mut bytes = Vec::new();
    {
        let mut output = Output::buf(&mut bytes);
        output.print(value);
        output.flush();
    }
    String::from_utf8(bytes).unwrap()
}

#[test]
fn wide_real_default_output_keeps_exact_integer() {
    let expected = 9_007_199_254_740_993i128;
    let value = WideReal::from(expected);
    assert_eq!(value.to_i128(), expected);
    assert_eq!(format_wide_real(value), expected.to_string());
}

#[test]
fn wide_real_default_output_rounds_tiny_values_to_zero() {
    let positive = format_wide_real(WideReal::from(1e-40));
    let negative = format_wide_real(WideReal::from(-1e-40));
    assert_eq!(positive, "0");
    assert_eq!(negative, "0");
}

#[test]
fn geometric_series_distinguishes_ratio_close_to_one() {
    let len = 1usize << 30;
    let delta = 2f64.powi(-31);
    let expected = ((len as f64) * delta.ln_1p()).exp_m1() / delta;
    let actual = sum_geometric_series(Real(1.0), Real(1.0 + delta), len).0;
    assert!(
        (actual - expected).abs() <= expected * 1e-7,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn geometric_series_ratio_one_avoids_unused_doubling() {
    let only_term = 5_000_000_000_000_000_000i64;
    assert_eq!(sum_geometric_series(only_term, 1, 1), only_term);
}

#[test]
fn matrix_powers_with_one_level_only_needs_the_base() {
    let base = Matrix::new(&[&[100_000i32]]);
    let powers = MatrixPowers::new(base, 1);
    let actual = powers.calculate(Matrix::ident(1), 1);
    assert_eq!(actual[(0, 0)], 100_000);
}

#[test]
fn floor_sum_triangular_number_fits_after_halving() {
    let n = 4_000_000_000;
    let expected = (i128::from(n) * i128::from(n - 1) / 2) as i64;
    assert_eq!(floor_sum(n, 1, 1, 0), expected);
}

#[test]
fn floor_sum_maximum_numerator_can_exceed_i64() {
    // The three floor quotients are 0, 0, and 1.
    assert_eq!(
        floor_sum(3, 6_000_000_000_000_000_000, 5_000_000_000_000_000_000, 0),
        1
    );
}

#[test]
fn upper_div_quotient_fits_even_when_offset_dividend_overflows() {
    assert_eq!(4_000_000_000u32.upper_div(1_000_000_000), 4);
}
