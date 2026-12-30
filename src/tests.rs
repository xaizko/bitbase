use base_converter::{
    self, Base, ConversionError, DetectError, ParseError,
};
use bits::{self, BitOpError};

// Base detection tests

#[test]
fn detect_base_handles_prefixes_and_case() {
    assert_eq!(base_converter::detect_base("255"), Ok(Base::Decimal));
    assert_eq!(base_converter::detect_base(" 0xFF\n"), Ok(Base::Hexadecimal));
    assert_eq!(base_converter::detect_base("0Xff"), Ok(Base::Hexadecimal));
    assert_eq!(base_converter::detect_base("0b1010"), Ok(Base::Binary));
    assert_eq!(base_converter::detect_base("0B1010"), Ok(Base::Binary));
}

#[test]
fn detect_base_rejects_empty_and_invalid_inputs() {
    assert_eq!(base_converter::detect_base(""), Err(DetectError::Empty));
    assert_eq!(base_converter::detect_base("   \t  "), Err(DetectError::Empty));
    assert_eq!(base_converter::detect_base("0x"), Err(DetectError::UnsupportedPrefix));
    assert_eq!(base_converter::detect_base("0b"), Err(DetectError::UnsupportedPrefix));
    assert_eq!(base_converter::detect_base("0b102"), Err(DetectError::UnsupportedPrefix));
    assert_eq!(base_converter::detect_base("0xZZ"), Err(DetectError::UnsupportedPrefix));
    assert_eq!(base_converter::detect_base("-5"), Err(DetectError::UnsupportedPrefix));
}

// Base conversion tests
#[test]
fn get_diff_bases_round_trips_equivalent_values(){
    let from_dec = base_converter::get_diff_bases("255").unwrap();
    let from_hex = base_converter::get_diff_bases("0xFF").unwrap();
    let from_bin = base_converter::get_diff_bases("0b11111111").unwrap();

    assert_eq!(from_dec, from_hex);
    assert_eq!(from_hex, from_bin);
    assert_eq!(from_dec.0, "255");
}

#[test]
fn get_diff_bases_rejects_overflow_and_empty() {
    assert!(matches!(
        base_converter::get_diff_bases(""),
        Err(ConversionError::Detect(DetectError::Empty))
    ));

    let overflow = "18446744073709551616";
    assert!(matches!(
        base_converter::get_diff_bases(overflow),
        Err(ConversionError::Parse(ParseError::InvalidNumber))
    ));
}

// Bitwise operations

#[test]
fn perform_operations_matches_truth_table() {
    let (and_s, or_s, xor_s) = bits::perform_operations("0b1010", "0b1100").unwrap();
    assert_eq!(and_s, "0b1000");
    assert_eq!(or_s, "0b1110");
    assert_eq!(xor_s, "0b110"); 
}

#[test]
fn perform_operations_indentities_and_mixed_bases() {
    let (and_s, or_s, xor_s) = bits::perform_operations("0b1010", "0").unwrap();
    assert_eq!(and_zero, "0b0");
    assert_eq!(or_zero, "0b1010");
    assert_eq!(xor_zero, "0b1010");

    let (_, _, xor_self) = bits::perform_operations("0xFF", "255").unwrap();
    assert_eq!(xor_self, "0b0");
}

#[test]
fn perform_operations_propagates_errors() {
    let err = bits::perform_operations("", "0b1100").unwrap_err();
    assert!(matches!(err, BitOpError::Detect(DetectError::Empty)));
}