use thiserror::Error;

/// An error which can be returned when parsing a hex color.
///
/// # Potential causes
///
/// Among other causes, `ParseHexColorError` can be thrown because of leading
/// or trailing whitespace in the string e.g., when it is obtained from user
/// input. Using the [`str::trim()`] method ensures that no whitespace remains
/// before parsing.
#[derive(Copy, Clone, Debug, Error, Ord, PartialOrd, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum ParseHexColorError {
    /// The input was empty.
    #[error("cannot parse hex color from empty string")]
    Empty,
    /// The string is of a malformed length or does not start with `#`.
    #[error("invalid hexadecimal color format")]
    InvalidFormat,
    /// The format was presumably correct, but one of the digits wasn't
    /// hexadecimal.
    #[error("invalid hexadecimal digit")]
    InvalidDigit,
}
