use ron::value::{Number, Value};

/// Compact `f32` output must be the shortest decimal that the unsuffixed
/// parser (read as `f64`, then narrowed when exact) turns back into the
/// same `F32` value. No type suffix: `number_suffixes` stays opt-in.
fn assert_compact_f32_roundtrip(v: f32) {
    let value = Value::Number(Number::new(v));
    let ser = ron::to_string(&value).unwrap();

    assert_eq!(
        ser,
        format!("{:?}", f64::from(v)),
        "compact f32 {v:?} was written as {ser:?}"
    );
    assert!(
        !ser.contains("f32"),
        "compact output must not add a type suffix, got {ser}"
    );

    let back: Value = ron::from_str(&ser).unwrap();
    assert_eq!(value, back, "round-trip of {ser}");
}

#[test]
fn f32_value_survives_compact_roundtrip() {
    // Type was lost: F32(0.1) was written as "0.1" and read back as F64(0.1).
    let v = Value::Number(Number::F32(0.1_f32.into()));
    let s = ron::to_string(&v).unwrap();
    let back: Value = ron::from_str(&s).unwrap();
    assert_eq!(v, back);

    // The numeric value drifted, not just the variant: 924444480 is an
    // exact f32 whose shortest f32 decimal is "924444500.0".
    let v = ron::from_str::<Value>("924444480.0").unwrap();
    let s = ron::to_string(&v).unwrap();
    let back: Value = ron::from_str(&s).unwrap();
    assert_eq!(v, back);
    assert_eq!(s, "924444480.0");

    for v in [
        0.1,
        -0.1,
        0.3,
        0.5,
        1.0,
        3.0,
        -0.0,
        1e30,
        1e-40,
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE,
    ] {
        assert_compact_f32_roundtrip(v);
    }
}

#[test]
fn unsuffixed_inexact_decimals_stay_f64() {
    // The parser must keep narrowing only when the f64 value is an exact
    // f32. Human-written "0.1" / "0.3" are f64, and so is `0.1f64`.
    assert_eq!(ron::to_string(&0.1_f64).unwrap(), "0.1");
    assert_eq!(
        ron::from_str::<Value>("0.1").unwrap(),
        Value::Number(Number::new(0.1_f64))
    );
    assert_eq!(
        ron::from_str::<Value>("0.3").unwrap(),
        Value::Number(Number::new(0.3_f64))
    );
}
