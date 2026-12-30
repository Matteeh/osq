//! The write token, the origin read check and the write proof shared by the
//! writing paths.

use std::io;

use axum::http::{HeaderMap, header};

use super::guard::Guard;

/// How many random bytes one write token holds.
const TOKEN_BYTES: usize = 32;
/// How many hex digits one write token has.
const TOKEN_HEX_LEN: usize = 64;
/// The header that carries the write token.
const TOKEN_HEADER: &str = "x-osq-token";

/// A server's in-memory write token, as 64 lower-case hex digits.
#[derive(Clone)]
pub(crate) struct Token {
    /// The token text, kept only in memory.
    hex: String,
}

impl Token {
    /// Draws 32 bytes from the operating system's random source as a token.
    ///
    /// # Errors
    ///
    /// Returns the IO error when the system gives no random bytes.
    pub(crate) fn generate() -> io::Result<Self> {
        let mut bytes = [0_u8; TOKEN_BYTES];
        getrandom::fill(&mut bytes).map_err(io::Error::other)?;
        let mut hex = String::with_capacity(TOKEN_HEX_LEN);
        for byte in bytes {
            const DIGITS: &[u8; 16] = b"0123456789abcdef";
            hex.push(char::from(DIGITS[usize::from(byte >> 4)]));
            hex.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
        }
        Ok(Self { hex })
    }

    /// The token as 64 lower-case hex digits.
    pub(crate) fn hex(&self) -> &str {
        &self.hex
    }

    /// Compares a provided token with this one in a time that hides where
    /// the two differ.
    fn matches(&self, provided: &str) -> bool {
        constant_time_eq(provided.as_bytes(), self.hex.as_bytes())
    }
}

/// Compares two byte strings without stopping at the first difference.
fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut difference = u8::from(left.len() != right.len());
    let longest = left.len().max(right.len());
    for index in 0..longest {
        let first = left.get(index).copied().unwrap_or(0);
        let second = right.get(index).copied().unwrap_or(0);
        difference |= first ^ second;
    }
    difference == 0 && left.len() == right.len()
}

/// The guard, one write token, and the checks that use them for one path.
#[derive(Clone)]
pub(crate) struct Proof {
    /// The host and origin guard.
    guard: Guard,
    /// The write token this path proves.
    token: Token,
}

impl Proof {
    /// Builds proofs for one path from the guard and its write token.
    pub(crate) fn new(guard: Guard, token: Token) -> Self {
        Self { guard, token }
    }

    /// The token as 64 lower-case hex digits.
    pub(crate) fn token_hex(&self) -> &str {
        self.token.hex()
    }

    /// Whether a read's Origin header is absent or names one allowed origin.
    pub(crate) fn read_allowed(&self, headers: &HeaderMap) -> bool {
        self.guard.optional_origin_allowed(headers)
    }

    /// Whether the request proves it comes from osq's own page.
    pub(crate) fn proven(&self, headers: &HeaderMap) -> bool {
        self.guard.requires_allowed_origin(headers)
            && json_content_type(headers)
            && token_proof(headers, &self.token)
    }
}

/// Whether there is one JSON content type, ignoring case and parameters.
fn json_content_type(headers: &HeaderMap) -> bool {
    let mut values = headers.get_all(header::CONTENT_TYPE).iter();
    let Some(value) = values.next() else {
        return false;
    };
    if values.next().is_some() {
        return false;
    }
    value.to_str().is_ok_and(|text| {
        text.split(';')
            .next()
            .map_or("", str::trim)
            .eq_ignore_ascii_case("application/json")
    })
}

/// Whether there is one token header equal to the path's token.
fn token_proof(headers: &HeaderMap, token: &Token) -> bool {
    let mut values = headers.get_all(TOKEN_HEADER).iter();
    let Some(value) = values.next() else {
        return false;
    };
    if values.next().is_some() {
        return false;
    }
    value.to_str().is_ok_and(|provided| token.matches(provided))
}
