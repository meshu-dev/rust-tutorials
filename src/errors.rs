//! Error handling: functions that can fail return `Result`, and `?` passes the error up.

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
pub enum AgeError {
    NotANumber(ParseIntError),
    OutOfRange(i64),
}

impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber(error) => write!(f, "not a number: {error}"),
            AgeError::OutOfRange(age) => write!(f, "{age} is not a realistic age"),
        }
    }
}

impl std::error::Error for AgeError {}

/// `From` lets `?` convert a `ParseIntError` into an `AgeError` automatically.
impl From<ParseIntError> for AgeError {
    fn from(error: ParseIntError) -> Self {
        AgeError::NotANumber(error)
    }
}

pub fn parse_age(text: &str) -> Result<u8, AgeError> {
    let age: i64 = text.trim().parse()?;
    u8::try_from(age)
        .ok()
        .filter(|age| *age <= 150)
        .ok_or(AgeError::OutOfRange(age))
}

/// A function that uses `?` on two different error types returns a boxed `dyn Error`.
pub fn total_age(first: &str, second: &str) -> Result<u32, Box<dyn std::error::Error>> {
    Ok(u32::from(parse_age(first)?) + u32::from(parse_age(second)?))
}

pub fn run() {
    for input in ["42", " 7 ", "abc", "200", "-5"] {
        match parse_age(input) {
            Ok(age) => println!("{input:?} -> age {age}"),
            Err(error) => println!("{input:?} -> error: {error}"),
        }
    }

    match total_age("30", "12") {
        Ok(total) => println!("total age: {total}"),
        Err(error) => println!("failed: {error}"),
    }
    if let Err(error) = total_age("30", "x") {
        println!("failed: {error}");
    }

    // Handling a `Result` without a `match`
    let age = parse_age("abc").unwrap_or(0);
    let doubled = parse_age("21").map(|age| age * 2);
    println!("default age {age}, doubled {doubled:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_ages_are_parsed() {
        assert_eq!(parse_age("42"), Ok(42));
        assert_eq!(parse_age(" 7 "), Ok(7));
    }

    #[test]
    fn invalid_ages_say_why() {
        assert!(matches!(parse_age("abc"), Err(AgeError::NotANumber(_))));
        assert_eq!(parse_age("200"), Err(AgeError::OutOfRange(200)));
        assert_eq!(parse_age("-5"), Err(AgeError::OutOfRange(-5)));
    }

    #[test]
    fn question_mark_passes_errors_up() {
        assert_eq!(total_age("1", "2").unwrap(), 3);
        assert!(total_age("1", "x").is_err());
    }
}
