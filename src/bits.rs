use crate::base_converter::{self, DetectError, ParseError};

#[derive(Debug)]
pub enum BitOpError { 
    Detect(DetectError),
    Parse(ParseError),
}

impl From<DetectError> for BitOpError {
    fn from(err: DetectError) -> Self {
        Self::Detect(err)
    }
}

impl From<ParseError> for BitOpError {
    fn from(err: ParseError) -> Self {
        Self::Parse(err)
    }
}

// TODO: At some point instead of returning only as bits, return as the base given
pub fn perform_operations(b1: &str, b2: &str) -> Result<(String, String, String), BitOpError> {
    let base1 = base_converter::detect_base(b1)?;
    let val1 = base_converter::parse_value(b1, base1)?;

    let base2 = base_converter::detect_base(b2)?;
    let val2 = base_converter::parse_value(b2, base2)?;

    let and_masked = val1 & val2; 
    let or_masked = val1 | val2; 
    let xor_masked = val1 ^ val2; 

    let and_str = format!("0b{and_masked:b}");
    let or_str = format!("0b{or_masked:b}");
    let xor_str = format!("0b{xor_masked:b}");

    Ok((and_str, or_str, xor_str))
}