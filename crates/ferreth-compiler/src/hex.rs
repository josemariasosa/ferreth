//! Parsing and formatting hexadecimal byte sequences.

use std::fmt::Write;

/// Parses zero or more pairs of ASCII hexadecimal digits, in either case.
///
/// Prefixes, signs, and whitespace are rejected. Invalid character positions
/// are UTF-8 byte offsets.
pub fn parse_hex(input: &str) -> Result<Vec<u8>, String> {
    if let Some((index, character)) = input
        .char_indices()
        .find(|(_, character)| !character.is_ascii_hexdigit())
    {
        return Err(format!(
            "invalid hexadecimal character {character:?} at position {index}"
        ));
    }
    if !input.len().is_multiple_of(2) {
        return Err(format!(
            "hexadecimal input has odd length {}; expected whole bytes",
            input.len()
        ));
    }
    Ok((0..input.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&input[index..index + 2], 16).expect("validated hex"))
        .collect())
}

pub(super) fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

#[cfg(test)]
mod tests;
