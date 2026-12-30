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