use super::{
    state::{clamp_value, compute_step, parse_number},
    *,
};

#[test]
fn compute_step_respects_bounds_precision_and_zero_sign() {
    assert_eq!(
        compute_step("0.1", NumberStepAction::Increment, 0.2, None, None, None).as_deref(),
        Some("0.3")
    );
    assert_eq!(
        compute_step(
            "10",
            NumberStepAction::Increment,
            1.0,
            Some(0.0),
            Some(10.0),
            None
        ),
        None
    );
    assert_eq!(
        compute_step(
            "0",
            NumberStepAction::Decrement,
            1.0,
            Some(0.0),
            Some(10.0),
            None
        ),
        None
    );
    assert_eq!(
        compute_step(
            "9.5",
            NumberStepAction::Increment,
            1.0,
            Some(0.0),
            Some(10.0),
            Some(2)
        )
        .as_deref(),
        Some("10.00")
    );
    assert_eq!(
        compute_step("-1", NumberStepAction::Increment, 1.0, None, None, None).as_deref(),
        Some("0")
    );
}

#[test]
fn clamp_and_parse_filter_invalid_values() {
    assert_eq!(parse_number(""), None);
    assert_eq!(parse_number("  "), None);
    assert_eq!(parse_number("NaN"), None);
    assert_eq!(parse_number("42.5"), Some(42.5));
    assert_eq!(clamp_value(-5.0, Some(0.0), Some(10.0)), 0.0);
    assert_eq!(clamp_value(25.0, Some(0.0), Some(10.0)), 10.0);
    assert_eq!(clamp_value(-0.0, None, None).to_bits(), 0.0_f64.to_bits());
}
