#[derive(Debug, PartialEq, Eq)]
pub enum Base { 
    Binary,
    Decimal, 
    Hexadecimal,
}

impl Base {
    // Helper function to display in string
    pub fn label(&self) -> &'static str {
        match self {
            Base::Binary => "binary",
            Base::Decimal => "decimal",
            Base::Hexadecimal => "hexadecimal",
        }
    }

    pub fn radix(&self) -> u32 {
        match self {
            Base::Binary => 2,
            Base::Decimal => 10,
            Base::Hexadecimal => 16,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DetectError {
    Empty,
    UnsupportedPrefix,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    MissingPrefix,
    InvalidNumber
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConversionError {
    Detect(DetectError),
    Parse(ParseError),
}

impl From<DetectError> for ConversionError {
    fn from(err: DetectError) -> Self { 
        Self::Detect(err)
    }
}

impl From<ParseError> for ConversionError {
    fn from(err: ParseError) -> Self {
        Self::Parse(err)
    }
}

pub fn detect_base(value: &str) -> Result<Base, DetectError> {
    // Check isn't empty
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(DetectError::Empty);
    }

    // Convert to lower for no sensitivity
    let lower = trimmed.to_ascii_lowercase();
    if let Some(val) = lower.strip_prefix("0x") {
        if val.is_empty() || !val.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(DetectError::UnsupportedPrefix);
        }
        Ok(Base::Hexadecimal)
    } else if let Some(val) = lower.strip_prefix("0b") {
        // Check that all characters are 1's and 0's
        if val.is_empty() || !val.chars().all(|c| c == '0' || c == '1') {
            return Err(DetectError::UnsupportedPrefix);
        }
        Ok(Base::Binary)
    } else if trimmed.chars().all(|c| c.is_ascii_digit()) { // Check that all digits are ascii digits
        Ok(Base::Decimal)
    } else {
        Err(DetectError::UnsupportedPrefix)
    }
}

// This function parses the string into an integer
fn parse_value(value: &str, base: Base) -> Result<u64, ParseError> {
    // Input cleaning
    let trimmed = value.trim();
    let lower = trimmed.to_ascii_lowercase();

    let digits = match base {
        Base::Binary => lower
            .strip_prefix("0b")
            .ok_or(ParseError::MissingPrefix)?,
        Base::Hexadecimal => lower 
            .strip_prefix("0x")
            .ok_or(ParseError::MissingPrefix)?,
        Base::Decimal => lower.as_str(),
    };

    // Converts to integer
    u64::from_str_radix(digits, base.radix()).map_err(|_| ParseError::InvalidNumber)
}

pub fn get_diff_bases(value: &str) -> Result<(String, String, String), ConversionError> {
    let base = detect_base(value)?;
    let decimal = parse_value(value, base)?;


    let dec_str = decimal.to_string();
    let hex_str = format!("0x{decimal:X}");
    let bin_str = format!("0b{decimal:b}");

    Ok((dec_str, hex_str, bin_str))
}