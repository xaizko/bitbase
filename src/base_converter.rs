#[derive(Debug, PartialEq, Eq)]
pub enum Base { 
    Binary,
    Decimal, 
    Hexadecimal,
}

impl Base {
    pub fn label(&self) -> &'static str {
        match self {
            Base::Binary => "binary",
            Base::Decimal => "decimal",
            Base::Hexadecimal => "hexadecimal",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DetectError {
    Empty,
    UnsupportedPrefix,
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
        if val.is_empty() || !val.chars().all(|c| c == '0' || c == '1') {
            return Err(DetectError::UnsupportedPrefix);
        }
        Ok(Base::Binary)
    } else if trimmed.chars().all(|c| c.is_ascii_digit()) {
        Ok(Base::Decimal)
    } else {
        Err(DetectError::UnsupportedPrefix)
    }
}

pub fn convert_bases(value: &str) {
    // Takes in a str
}