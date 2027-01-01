//! Compact 14-character URL-safe IDs, random or roughly time-ordered.
//!
//! - [`short_id()`] gives 80 random bits. Use it for request IDs, correlation IDs, test data and
//!   public resource IDs.
//! - [`short_id_ordered()`] gives a microsecond timestamp followed by 24 random bits. Use it for
//!   log entries, events and jobs that should sort by time. It reveals when it was created and is
//!   much easier to guess than a random ID.
//!
//! There is no configuration and no custom alphabet.
//!
//! # Quick Start
//!
//! ```
//! use short_id::short_id;
//!
//! // Generate a random ID
//! let id = short_id();
//! println!("Request ID: {}", id);
//! // Example output: "X7K9mP2nQwE-Tk"
//! ```
//!
//! For time-ordered IDs:
//!
//! ```
//! # #[cfg(feature = "std")] {
//! use short_id::short_id_ordered;
//!
//! let id1 = short_id_ordered();
//! let id2 = short_id_ordered();
//!
//! assert!(id1 < id2);
//! # }
//! ```
//!
//! # How many IDs are safe?
//!
//! Duplicates are unlikely, not impossible. If one would cause harm, enforce uniqueness where you
//! store the ID and generate a new one on conflict.
//!
//! How many **random IDs** you can generate before the chance of any duplicate among them
//! reaches 1% or 50%:
//!
//! | Bytes | Length | Random bits | 1% | 50% |
//! |---:|---:|---:|---:|---:|
//! | 4 | 6 | 32 | 9,300 | 77,000 |
//! | 6 | 8 | 48 | 2.4 million | 20 million |
//! | 8 | 11 | 64 | 610 million | 5 billion |
//! | 10 (default) | 14 | 80 | 156 billion | 1.3 trillion |
//! | 16 | 22 | 128 | 2.6 × 10^18 | 2.2 × 10^19 |
//!
//! **Ordered IDs** created by one running process are all different. IDs from different processes
//! can collide, but only within the same microsecond, so the rate matters, not the total. Default
//! ordered IDs generated independently, for example on several machines, produce on average one
//! duplicate a year at 1,000 IDs per second in total, and one every 4 days at 10,000 per second.
//! For high rates use [`short_id_ordered_with_bytes()`] with 16 bytes.
//!
//! # What "ordered" means
//!
//! Ordered IDs sort by the timestamp inside them.
//!
//! **Within one running process**, every ordered ID sorts after all those created before it, on
//! any thread. If two threads create IDs at the same time, either ID can be the smaller one.
//!
//! The timestamp is the system clock, or one microsecond after the previous ordered ID if the clock
//! has not passed that yet. So after a burst of more than one ID per microsecond, or after the clock
//! was set back, timestamps run ahead of the clock until it catches up or the process restarts.
//!
//! **Between processes or machines, and after a restart**, the order follows the clocks, and IDs
//! from the same microsecond have no defined order. The same is true between two copies of the crate
//! in one program, for example two versions or a plugin with its own.
//!
//! Sorting must compare bytes, as Rust strings do. Many databases compare text by language rules
//! by default, which breaks the order: use `COLLATE "C"` in PostgreSQL or a binary collation in
//! MySQL.
//!
//! # When not to use this
//!
//! - **Session tokens, API keys, password-reset links and other secrets.** Being hard to guess is
//!   only one part of a safe token. If you do build one with this crate, use at least 16 bytes
//!   with [`short_id_with_bytes()`] and never an ordered ID.
//! - **An order that several processes or machines agree on.**
//! - **Primary keys at high volume**, or exchange with systems that expect a known format. Use
//!   UUIDv7.
//!
//! # Custom lengths
//!
//! You choose the number of bytes. In ordered IDs the first 7 bytes hold the timestamp and the
//! rest are random:
//!
//! ```
//! use short_id::short_id_with_bytes;
//!
//! // 6 bytes make 8 characters
//! let short = short_id_with_bytes(6).unwrap();
//! assert_eq!(short.len(), 8);
//!
//! // 16 bytes make 22 characters
//! let long = short_id_with_bytes(16).unwrap();
//! assert_eq!(long.len(), 22);
//!
//! # #[cfg(feature = "std")] {
//! use short_id::short_id_ordered_with_bytes;
//!
//! let ordered = short_id_ordered_with_bytes(16).unwrap();
//! assert_eq!(ordered.len(), 22);
//! # }
//! ```
//!
//! # Upgrading from 0.5
//!
//! The encoding changed in 0.6.0. [`ShortId`] rejects IDs created by earlier versions, and new
//! ordered IDs sort before old ones. See the
//! [migration guide](https://github.com/lioriz/short-id/blob/main/docs/MIGRATION-0.5-TO-0.6.md).
//!
//! # Features
//!
//! - **`std`** (enabled by default): Enables ordered IDs ([`short_id_ordered()`],
//!   [`short_id_ordered_with_bytes()`], [`ordered_id!`], [`ShortId::ordered()`]) and
//!   [`ShortId::timestamp_micros()`], which need the system clock
//! - **`serde`**: `Serialize`/`Deserialize` for [`ShortId`] as a validated string
//!
//! For `no_std` environments with `alloc`:
//!
//! ```toml
//! [dependencies]
//! short-id = { version = "0.6", default-features = false }
//! ```
//!
//! On targets with no operating system, `getrandom` will not compile until you
//! [provide a custom backend](https://docs.rs/getrandom/latest/getrandom/#custom-backend).

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::string::String;

#[cfg(not(feature = "std"))]
use alloc::vec;

#[cfg(feature = "std")]
use std::{
    sync::{Mutex, PoisonError},
    vec,
};

use thiserror::Error;

// Compile and run the examples in the Markdown docs together with the doctests.
#[cfg(all(doctest, feature = "std"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(all(doctest, feature = "std"))]
#[doc = include_str!("../docs/MIGRATION-0.5-TO-0.6.md")]
struct MigrationGuideDoctests;

/// Maximum number of random bytes allowed for custom-length ID generation.
///
/// This limit prevents excessive memory allocation and ensures reasonable ID sizes.
const MAX_BYTES: usize = 32;

/// Order-preserving alphabet: the 64 URL-safe characters in ASCII order.
///
/// Because the alphabet itself is sorted, lexicographic string comparison of
/// encoded IDs matches numeric comparison of the underlying bytes. This is
/// what makes ordered IDs sort by their timestamp as strings, which
/// standard base64url does **not** guarantee (its alphabet order differs
/// from ASCII order).
const ALPHABET: &[u8; 64] = b"-0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";

/// Encodes bytes as URL-safe characters using [`ALPHABET`], 6 bits per char,
/// most-significant bits first, zero-padded at the end. For a fixed input
/// length, the output sorts in the same order as the input bytes.
fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut acc: u32 = 0;
    let mut nbits: u32 = 0;
    for &b in bytes {
        acc = (acc << 8) | u32::from(b);
        nbits += 8;
        while nbits >= 6 {
            nbits -= 6;
            out.push(ALPHABET[((acc >> nbits) & 0x3f) as usize] as char);
        }
    }
    if nbits > 0 {
        out.push(ALPHABET[((acc << (6 - nbits)) & 0x3f) as usize] as char);
    }
    out
}

/// Returns the 6-bit value of an alphabet character, or `None` if the
/// character is outside the URL-safe alphabet.
fn char_value(c: u8) -> Option<u8> {
    match c {
        b'-' => Some(0),
        b'0'..=b'9' => Some(c - b'0' + 1),
        b'A'..=b'Z' => Some(c - b'A' + 11),
        b'_' => Some(37),
        b'a'..=b'z' => Some(c - b'a' + 38),
        _ => None,
    }
}

/// Decodes the first `n` bytes from an encoded ID. Callers must have
/// validated the string first.
#[cfg(feature = "std")]
fn decode_prefix(s: &str, n: usize) -> [u8; 8] {
    let mut out = [0u8; 8];
    let mut acc: u32 = 0;
    let mut nbits: u32 = 0;
    let mut idx = 0;
    for &c in s.as_bytes() {
        if idx >= n {
            break;
        }
        acc = (acc << 6) | u32::from(char_value(c).unwrap_or(0));
        nbits += 6;
        while nbits >= 8 && idx < n {
            nbits -= 8;
            out[idx] = (acc >> nbits) as u8;
            idx += 1;
        }
    }
    out
}

fn fill_random(bytes: &mut [u8]) {
    getrandom::fill(bytes).expect("operating system random source unavailable");
}

/// Errors returned by the custom-length ID generation functions.
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ShortIdError {
    /// `num_bytes` was 0.
    #[error("num_bytes must be greater than 0")]
    ZeroBytes,
    /// `num_bytes` exceeded 32.
    #[error("num_bytes must not exceed {max} (got {requested})")]
    TooManyBytes { requested: usize, max: usize },
    /// `num_bytes` was less than 8, which is required for the timestamp prefix in ordered IDs.
    #[error("num_bytes must be at least 8 for ordered IDs (got {requested})")]
    TooFewBytesForOrdered { requested: usize },
    /// The string is not a valid `ShortId` (wrong length or characters outside the
    /// URL-safe alphabet).
    #[error("string is not a valid ShortId (wrong length or invalid characters)")]
    InvalidString,
}

/// Convenience macro for generating a random short ID.
///
/// This macro simply calls [`short_id()`] and is provided for ergonomics.
///
/// # Examples
///
/// ```
/// use short_id::id;
///
/// let request_id = id!();
/// assert_eq!(request_id.len(), 14);
/// ```
#[macro_export]
macro_rules! id {
    () => {
        $crate::short_id()
    };
}

/// Convenience macro for generating a time-ordered short ID.
///
/// This macro simply calls [`short_id_ordered()`] and is provided for ergonomics.
/// Requires the `std` feature (enabled by default).
///
/// # Examples
///
/// ```
/// use short_id::ordered_id;
///
/// let log_id = ordered_id!();
/// assert_eq!(log_id.len(), 14);
/// ```
#[cfg(feature = "std")]
#[macro_export]
macro_rules! ordered_id {
    () => {
        $crate::short_id_ordered()
    };
}

/// Internal helper: generates a random ID with the specified number of bytes.
///
/// Callers must validate `num_bytes` before calling this function.
fn generate_random_id(num_bytes: usize) -> String {
    let mut bytes = vec![0u8; num_bytes];
    fill_random(&mut bytes);
    encode(&bytes)
}

/// Generates a random, URL-safe short ID.
///
/// Creates a 14-character ID from 10 random bytes (80 bits) supplied by the operating system.
/// See the [crate docs](crate#how-many-ids-are-safe) for how many IDs that is enough for.
///
/// # Panics
///
/// Panics if the operating system's random source is unavailable.
///
/// # Examples
///
/// Basic usage:
///
/// ```
/// use short_id::short_id;
///
/// let id = short_id();
/// assert_eq!(id.len(), 14);
/// ```
///
/// Use for request IDs:
///
/// ```
/// use short_id::short_id;
///
/// fn handle_request() -> String {
///     let request_id = short_id();
///     println!("Processing request {}", request_id);
///     request_id
/// }
///
/// let id = handle_request();
/// assert_eq!(id.len(), 14);
/// ```
///
/// Generate several IDs:
///
/// ```
/// use short_id::short_id;
///
/// let ids: Vec<String> = (0..10).map(|_| short_id()).collect();
///
/// // A duplicate among so few IDs is practically impossible
/// for i in 0..ids.len() {
///     for j in i+1..ids.len() {
///         assert_ne!(ids[i], ids[j]);
///     }
/// }
/// ```
///
/// IDs are URL-safe:
///
/// ```
/// use short_id::short_id;
///
/// let id = short_id();
/// let url = format!("https://example.com/resource/{}", id);
/// // No encoding needed - safe to use directly
/// ```
pub fn short_id() -> String {
    generate_random_id(10)
}

/// Internal helper: generates a time-ordered ID with the specified number of bytes.
///
/// Uses 7 bytes for the timestamp and fills the remaining bytes with random data.
/// Callers must validate `num_bytes` before calling this function.
#[cfg(feature = "std")]
fn generate_ordered_id(num_bytes: usize) -> String {
    let timestamp_us = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time before Unix epoch")
        .as_micros() as u64;
    let timestamp_us = {
        let mut last = LAST_TIMESTAMP_US
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        next_timestamp(&mut last, timestamp_us)
    };
    encode_ordered(timestamp_us, num_bytes)
}

/// Timestamp of the newest ordered ID created in this process.
#[cfg(feature = "std")]
static LAST_TIMESTAMP_US: Mutex<u64> = Mutex::new(0);

/// Returns `now`, or the microsecond after `last` if `now` is not later than `last`, and stores
/// the result in `last`. No two IDs of one process therefore share a timestamp, so their random
/// bytes never decide the order.
#[cfg(feature = "std")]
fn next_timestamp(last: &mut u64, now: u64) -> u64 {
    *last = now.max(*last + 1);
    *last
}

/// Builds an ordered ID for an explicit microsecond timestamp: 7 bytes of
/// big-endian timestamp (56 bits of microseconds, valid until roughly the
/// year 4250) followed by random bytes. With the default 10 bytes that
/// leaves 3 random bytes (24 bits) per microsecond.
#[cfg(feature = "std")]
fn encode_ordered(timestamp_us: u64, num_bytes: usize) -> String {
    let mut bytes = vec![0u8; num_bytes];
    bytes[..7].copy_from_slice(&timestamp_us.to_be_bytes()[1..]);
    fill_random(&mut bytes[7..]);
    encode(&bytes)
}

/// Generates a time-ordered, URL-safe short ID.
///
/// Creates a 14-character ID from:
/// - 7 bytes: Unix timestamp in microseconds, big-endian
/// - 3 bytes: random bytes supplied by the operating system
///
/// Within one running process, every ordered ID sorts after all those created before it, and no two
/// are equal. To keep that order, the timestamp can be later than the system clock after a fast
/// burst or after the clock was set back: see [What "ordered" means](crate#what-ordered-means).
///
/// IDs from different processes or machines sort by their clocks. Within the same microsecond they
/// have no defined order and differ only in their 24 random bits, so a duplicate is unlikely but
/// possible: see [How many IDs are safe?](crate#how-many-ids-are-safe). Use
/// [`short_id_ordered_with_bytes()`] with more bytes for high rates.
///
/// Ordered IDs reveal their creation time and are much easier to guess than random ones. Do not
/// use them where an ID must be hard to guess.
///
/// **This function requires the `std` feature** (enabled by default).
///
/// # Panics
///
/// Panics if the system clock is set before 1970, or if the operating system's random source is
/// unavailable.
///
/// # Examples
///
/// Basic usage:
///
/// ```
/// use short_id::short_id_ordered;
///
/// let id = short_id_ordered();
/// assert_eq!(id.len(), 14);
/// ```
///
/// IDs from different times differ:
///
/// ```
/// use short_id::short_id_ordered;
///
/// let id1 = short_id_ordered();
/// std::thread::sleep(std::time::Duration::from_millis(100));
/// let id2 = short_id_ordered();
///
/// // IDs generated at different times are different
/// assert_ne!(id1, id2);
/// ```
///
/// IDs created in quick succession differ too:
///
/// ```
/// use short_id::short_id_ordered;
///
/// let ids: Vec<String> = (0..10).map(|_| short_id_ordered()).collect();
///
/// // Different timestamps or different random bits
/// for i in 0..ids.len() {
///     for j in i+1..ids.len() {
///         assert_ne!(ids[i], ids[j]);
///     }
/// }
/// ```
///
/// Use for log entries:
///
/// ```
/// use short_id::short_id_ordered;
///
/// struct LogEntry {
///     id: String,
///     message: String,
/// }
///
/// impl LogEntry {
///     fn new(message: String) -> Self {
///         LogEntry {
///             id: short_id_ordered(),
///             message,
///         }
///     }
/// }
///
/// let log = LogEntry::new("Started processing".to_string());
/// assert_eq!(log.id.len(), 14);
/// ```
#[cfg(feature = "std")]
pub fn short_id_ordered() -> String {
    generate_ordered_id(10)
}

/// **Advanced:** Generates a random, URL-safe short ID with a custom number of bytes.
///
/// This is an advanced API that allows you to control the ID length by specifying
/// the number of random bytes to use. The string has `num_bytes * 4 / 3` characters, rounded up.
///
/// **For most users, [`short_id()`] is the recommended API.**
///
/// # Parameters
///
/// - `num_bytes`: Number of random bytes to generate (1 to 32 inclusive)
///
/// # Errors
///
/// Returns [`ShortIdError::ZeroBytes`] if `num_bytes` is 0, or
/// [`ShortIdError::TooManyBytes`] if `num_bytes` exceeds 32.
///
/// # Panics
///
/// Panics if the operating system's random source is unavailable.
///
/// # Choosing a size
///
/// Fewer bytes mean duplicates sooner. The chance of any duplicate reaches 1% at about:
/// - 4 bytes: 9,300 IDs
/// - 6 bytes: 2.4 million IDs
/// - 10 bytes (default): 156 billion IDs
///
/// See the [crate docs](crate#how-many-ids-are-safe) for the full table.
///
/// # Examples
///
/// Generate a standard 14-character ID (equivalent to `short_id()`):
///
/// ```
/// use short_id::short_id_with_bytes;
///
/// let id = short_id_with_bytes(10).unwrap();
/// assert_eq!(id.len(), 14);
/// ```
///
/// Generate a shorter 8-character ID with less entropy:
///
/// ```
/// use short_id::short_id_with_bytes;
///
/// let short_id = short_id_with_bytes(6).unwrap();
/// assert_eq!(short_id.len(), 8);
/// // Suitable for small-scale applications with fewer expected IDs
/// ```
///
/// Generate a longer ID with more entropy:
///
/// ```
/// use short_id::short_id_with_bytes;
///
/// let long_id = short_id_with_bytes(16).unwrap();
/// assert_eq!(long_id.len(), 22);
/// // Extra safety margin for high-volume applications
/// ```
///
/// All IDs are URL-safe regardless of size:
///
/// ```
/// use short_id::short_id_with_bytes;
///
/// let id = short_id_with_bytes(6).unwrap();
/// let url = format!("https://example.com/resource/{}", id);
/// // No encoding needed - safe to use directly
/// ```
pub fn short_id_with_bytes(num_bytes: usize) -> Result<String, ShortIdError> {
    if num_bytes == 0 {
        return Err(ShortIdError::ZeroBytes);
    }
    if num_bytes > MAX_BYTES {
        return Err(ShortIdError::TooManyBytes {
            requested: num_bytes,
            max: MAX_BYTES,
        });
    }
    Ok(generate_random_id(num_bytes))
}

/// **Advanced:** Generates a time-ordered, URL-safe short ID with a custom number of bytes.
///
/// This is an advanced API that allows you to control the ID length by specifying
/// the number of bytes to use. The first 7 bytes always contain a microsecond-precision
/// timestamp, and the remaining bytes are random. Order within one process works as in
/// [`short_id_ordered()`], also between IDs of different lengths.
///
/// **For most users, [`short_id_ordered()`] is the recommended API.**
///
/// **This function requires the `std` feature** (enabled by default).
///
/// # Parameters
///
/// - `num_bytes`: Total number of bytes for the ID (8 to 32 inclusive: 7 timestamp bytes plus at least 1 random byte)
///
/// # Errors
///
/// Returns [`ShortIdError::TooFewBytesForOrdered`] if `num_bytes` is less than 8, or
/// [`ShortIdError::TooManyBytes`] if `num_bytes` exceeds 32.
///
/// # Panics
///
/// Panics if the system clock is set before 1970, or if the operating system's random source is
/// unavailable.
///
/// # Choosing a size
///
/// Random bytes protect against duplicates between processes, for IDs from the same microsecond.
/// Fewer random bytes make those more likely.
/// - 10 bytes (default): 7 bytes timestamp + 3 bytes random (24 bits randomness per microsecond)
/// - 8 bytes: 7 bytes timestamp + 1 random byte (only 256 values per microsecond)
/// - 16 bytes: 7 bytes timestamp + 9 bytes random (72 bits randomness per microsecond)
///
/// # Examples
///
/// Generate a standard time-ordered ID (equivalent to `short_id_ordered()`):
///
/// ```
/// use short_id::short_id_ordered_with_bytes;
///
/// let id = short_id_ordered_with_bytes(10).unwrap();
/// assert_eq!(id.len(), 14);
/// ```
///
/// IDs from different times contain different timestamps:
///
/// ```
/// use short_id::short_id_ordered_with_bytes;
///
/// let id1 = short_id_ordered_with_bytes(10).unwrap();
/// std::thread::sleep(std::time::Duration::from_millis(10));
/// let id2 = short_id_ordered_with_bytes(10).unwrap();
///
/// // IDs from different times are different
/// assert_ne!(id1, id2);
/// ```
///
/// Shorter time-ordered IDs with minimal randomness:
///
/// ```
/// use short_id::short_id_ordered_with_bytes;
///
/// let id = short_id_ordered_with_bytes(8).unwrap();
/// assert_eq!(id.len(), 11);
/// // Warning: only 1 random byte (256 values)! Only suitable if different processes
/// // rarely generate IDs within the same microsecond.
/// ```
///
/// Longer time-ordered IDs with extra randomness:
///
/// ```
/// use short_id::short_id_ordered_with_bytes;
///
/// let id = short_id_ordered_with_bytes(16).unwrap();
/// assert_eq!(id.len(), 22);
/// // 9 random bytes (72 bits) make collisions very unlikely
/// // even when generating millions of IDs per second
/// ```
#[cfg(feature = "std")]
pub fn short_id_ordered_with_bytes(num_bytes: usize) -> Result<String, ShortIdError> {
    if num_bytes < 8 {
        return Err(ShortIdError::TooFewBytesForOrdered {
            requested: num_bytes,
        });
    }
    if num_bytes > MAX_BYTES {
        return Err(ShortIdError::TooManyBytes {
            requested: num_bytes,
            max: MAX_BYTES,
        });
    }
    Ok(generate_ordered_id(num_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_id_length() {
        let id = short_id();
        assert_eq!(id.len(), 14);
    }

    #[test]
    fn test_short_id_unique() {
        let id1 = short_id();
        let id2 = short_id();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_short_id_url_safe() {
        for _ in 0..100 {
            let id = short_id();
            assert!(!id.contains('+'));
            assert!(!id.contains('/'));
            assert!(!id.contains('='));
        }
    }

    #[test]
    fn test_many_unique_ids() {
        // Generate many IDs and ensure all are unique
        #[cfg(feature = "std")]
        {
            let ids: Vec<String> = (0..1000).map(|_| short_id()).collect();
            let unique_count = ids.iter().collect::<std::collections::HashSet<_>>().len();
            assert_eq!(unique_count, 1000);
        }

        #[cfg(not(feature = "std"))]
        {
            // In no_std, just verify a few IDs are unique
            let id1 = short_id();
            let id2 = short_id();
            let id3 = short_id();
            assert_ne!(id1, id2);
            assert_ne!(id2, id3);
            assert_ne!(id1, id3);
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_length() {
        let id = short_id_ordered();
        assert_eq!(id.len(), 14);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_unique() {
        let id1 = short_id_ordered();
        let id2 = short_id_ordered();
        assert_ne!(id1, id2);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_url_safe() {
        for _ in 0..100 {
            let id = short_id_ordered();
            assert!(!id.contains('+'));
            assert!(!id.contains('/'));
            assert!(!id.contains('='));
        }
    }

    // Tests for short_id_with_bytes

    #[test]
    fn test_short_id_with_bytes_standard() {
        let id = short_id_with_bytes(10).unwrap();
        assert_eq!(id.len(), 14);
    }

    #[test]
    fn test_short_id_with_bytes_shorter() {
        let id = short_id_with_bytes(6).unwrap();
        assert_eq!(id.len(), 8);
    }

    #[test]
    fn test_short_id_with_bytes_longer() {
        let id = short_id_with_bytes(16).unwrap();
        assert_eq!(id.len(), 22);
    }

    #[test]
    fn test_short_id_with_bytes_url_safe() {
        for num_bytes in [6, 10, 16, 32] {
            let id = short_id_with_bytes(num_bytes).unwrap();
            assert!(!id.contains('+'));
            assert!(!id.contains('/'));
            assert!(!id.contains('='));
        }
    }

    #[test]
    fn test_short_id_with_bytes_unique() {
        for num_bytes in [6, 10, 16] {
            let id1 = short_id_with_bytes(num_bytes).unwrap();
            let id2 = short_id_with_bytes(num_bytes).unwrap();
            assert_ne!(id1, id2);
        }
    }

    #[test]
    fn test_short_id_with_bytes_zero_errors() {
        assert_eq!(short_id_with_bytes(0), Err(ShortIdError::ZeroBytes));
    }

    #[test]
    fn test_short_id_with_bytes_too_large_errors() {
        assert_eq!(
            short_id_with_bytes(33),
            Err(ShortIdError::TooManyBytes {
                requested: 33,
                max: MAX_BYTES
            })
        );
    }

    // Tests for short_id_ordered_with_bytes

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_standard() {
        let id = short_id_ordered_with_bytes(10).unwrap();
        assert_eq!(id.len(), 14);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_minimal() {
        let id = short_id_ordered_with_bytes(8).unwrap();
        assert_eq!(id.len(), 11);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_longer() {
        let id = short_id_ordered_with_bytes(16).unwrap();
        assert_eq!(id.len(), 22);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_url_safe() {
        for num_bytes in [8, 10, 16, 32] {
            let id = short_id_ordered_with_bytes(num_bytes).unwrap();
            assert!(!id.contains('+'));
            assert!(!id.contains('/'));
            assert!(!id.contains('='));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_unique() {
        for num_bytes in [10, 16] {
            let id1 = short_id_ordered_with_bytes(num_bytes).unwrap();
            let id2 = short_id_ordered_with_bytes(num_bytes).unwrap();
            assert_ne!(id1, id2);
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_too_small_errors() {
        assert_eq!(
            short_id_ordered_with_bytes(7),
            Err(ShortIdError::TooFewBytesForOrdered { requested: 7 })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_short_id_ordered_with_bytes_too_large_errors() {
        assert_eq!(
            short_id_ordered_with_bytes(33),
            Err(ShortIdError::TooManyBytes {
                requested: 33,
                max: MAX_BYTES
            })
        );
    }
}

/// A newtype wrapper around a short ID string.
///
/// Provides a typed interface for working with short IDs, with methods for
/// generation and conversion. The inner string is always a valid 14-character
/// URL-safe identifier (characters `A-Z`, `a-z`, `0-9`, `-`, `_`).
///
/// # Ordering
///
/// `ShortId` implements [`Ord`] and [`PartialOrd`] via lexicographic string comparison.
/// This ordering is meaningful only for IDs created with [`ShortId::ordered()`], which sort
/// by their embedded timestamp: see [What "ordered" means](crate#what-ordered-means). Random IDs
/// from [`ShortId::random()`] sort arbitrarily.
///
/// # Examples
///
/// ```
/// use short_id::ShortId;
///
/// // Generate a random ID
/// let id = ShortId::random();
/// assert_eq!(id.as_str().len(), 14);
///
/// // Convert to string
/// let s: String = id.into();
/// ```
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub struct ShortId(String);

impl ShortId {
    /// Creates a new random short ID.
    ///
    /// This is equivalent to calling [`short_id()`] but returns a typed [`ShortId`].
    ///
    /// # Examples
    ///
    /// ```
    /// use short_id::ShortId;
    ///
    /// let id = ShortId::random();
    /// assert_eq!(id.as_str().len(), 14);
    /// ```
    pub fn random() -> Self {
        ShortId(short_id())
    }

    /// Creates a new time-ordered short ID.
    ///
    /// This is equivalent to calling [`short_id_ordered()`] but returns a typed [`ShortId`].
    /// Requires the `std` feature (enabled by default).
    ///
    /// Within one running process, every ID from this method is greater than all those created
    /// before it when compared with [`Ord`]. Between processes, the order follows the clocks.
    ///
    /// # Examples
    ///
    /// ```
    /// use short_id::ShortId;
    ///
    /// let id = ShortId::ordered();
    /// assert_eq!(id.as_str().len(), 14);
    /// ```
    #[cfg(feature = "std")]
    pub fn ordered() -> Self {
        ShortId(short_id_ordered())
    }

    /// Returns the ID as a string slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use short_id::ShortId;
    ///
    /// let id = ShortId::random();
    /// let s: &str = id.as_str();
    /// assert_eq!(s.len(), 14);
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Extracts the microsecond Unix timestamp embedded in an ordered ID
    /// created with [`ShortId::ordered()`] or [`short_id_ordered()`].
    ///
    /// For random IDs the returned value is meaningless (it decodes the
    /// first 7 bytes of random data); there is no marker distinguishing
    /// the two kinds.
    ///
    /// The timestamp can be later than the clock was at creation: see
    /// [What "ordered" means](crate#what-ordered-means).
    ///
    /// # Examples
    ///
    /// ```
    /// use short_id::ShortId;
    ///
    /// let before = std::time::SystemTime::now()
    ///     .duration_since(std::time::UNIX_EPOCH)
    ///     .unwrap()
    ///     .as_micros() as u64;
    /// let id = ShortId::ordered();
    /// assert!(id.timestamp_micros() >= before);
    /// ```
    #[cfg(feature = "std")]
    pub fn timestamp_micros(&self) -> u64 {
        let bytes = decode_prefix(&self.0, 7);
        let mut buf = [0u8; 8];
        buf[1..].copy_from_slice(&bytes[..7]);
        u64::from_be_bytes(buf)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ShortId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ShortId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        ShortId::try_from(s).map_err(serde::de::Error::custom)
    }
}

impl core::fmt::Display for ShortId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for ShortId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<ShortId> for String {
    fn from(id: ShortId) -> Self {
        id.0
    }
}

/// Attempts to wrap a `String` as a [`ShortId`].
///
/// Validates that the string is exactly 14 characters long, contains only
/// URL-safe characters (`A-Z`, `a-z`, `0-9`, `-`, `_`) and ends in `-`, `F`, `V` or `k`,
/// as every ID created by 0.6.0 or later does. IDs created by earlier versions are rejected.
///
/// # Errors
///
/// Returns [`ShortIdError::InvalidString`] if validation fails.
///
/// # Examples
///
/// ```
/// use short_id::{ShortId, ShortIdError};
///
/// let id = ShortId::random();
/// let s: String = id.clone().into();
///
/// // A valid 14-char URL-safe string round-trips correctly
/// let recovered: ShortId = s.try_into().unwrap();
/// assert_eq!(id, recovered);
///
/// // An invalid string is rejected
/// let result = ShortId::try_from(String::from("not-valid!!"));
/// assert_eq!(result, Err(ShortIdError::InvalidString));
/// ```
impl TryFrom<String> for ShortId {
    type Error = ShortIdError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        ShortId::try_from(s.as_str()).map(|_| ShortId(s))
    }
}

/// Attempts to wrap a `&str` as a [`ShortId`], allocating only on success.
///
/// Validates that the string is exactly 14 characters long, contains only
/// URL-safe characters (`A-Z`, `a-z`, `0-9`, `-`, `_`) and ends in `-`, `F`, `V` or `k`,
/// as every ID created by 0.6.0 or later does. IDs created by earlier versions are rejected.
///
/// # Errors
///
/// Returns [`ShortIdError::InvalidString`] if validation fails.
///
/// # Examples
///
/// ```
/// use short_id::{ShortId, ShortIdError};
///
/// let id = ShortId::random();
/// let recovered = ShortId::try_from(id.as_str()).unwrap();
/// assert_eq!(id, recovered);
///
/// assert_eq!(ShortId::try_from("bad"), Err(ShortIdError::InvalidString));
/// ```
impl TryFrom<&str> for ShortId {
    type Error = ShortIdError;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        // 10 bytes = 80 bits encoded in 14 chars (84 bits), so the final
        // char carries only 2 bits: its value must be a multiple of 16
        // ('-', 'F', 'V', or 'k' in this alphabet). Reject non-canonical
        // strings this crate could never generate.
        let bytes = s.as_bytes();
        let valid = bytes.len() == 14
            && bytes.iter().all(|&c| char_value(c).is_some())
            && char_value(bytes[13]).is_some_and(|v| v % 16 == 0);
        if !valid {
            return Err(ShortIdError::InvalidString);
        }
        Ok(ShortId(String::from(s)))
    }
}

/// Parses a `ShortId` from a string, validating length, alphabet, and
/// canonical form (see [`TryFrom<&str>`]).
///
/// # Examples
///
/// ```
/// use short_id::ShortId;
/// use std::str::FromStr;
///
/// let id = ShortId::random();
/// assert_eq!(ShortId::from_str(id.as_str()).unwrap(), id);
/// assert!(ShortId::from_str("bad").is_err());
/// ```
impl core::str::FromStr for ShortId {
    type Err = ShortIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ShortId::try_from(s)
    }
}

#[cfg(test)]
mod shortid_tests {
    use super::*;
    #[cfg(not(feature = "std"))]
    use alloc::format;

    #[test]
    fn test_shortid_random_length() {
        assert_eq!(ShortId::random().as_str().len(), 14);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_shortid_ordered_length() {
        assert_eq!(ShortId::ordered().as_str().len(), 14);
    }

    #[test]
    fn test_shortid_into_string() {
        let id = ShortId::random();
        let s: String = id.clone().into();
        assert_eq!(s.len(), 14);
        assert_eq!(s, id.as_str());
    }

    #[test]
    fn test_shortid_try_from_valid() {
        let id = ShortId::random();
        let s: String = id.clone().into();
        let recovered = ShortId::try_from(s).unwrap();
        assert_eq!(id, recovered);
    }

    #[test]
    fn test_shortid_try_from_str_valid() {
        let id = ShortId::random();
        let recovered = ShortId::try_from(id.as_str()).unwrap();
        assert_eq!(id, recovered);
    }

    #[test]
    fn test_shortid_try_from_str_invalid() {
        assert_eq!(ShortId::try_from("bad"), Err(ShortIdError::InvalidString));
        assert_eq!(
            ShortId::try_from("invalid chars!"),
            Err(ShortIdError::InvalidString)
        );
    }

    #[test]
    fn test_shortid_try_from_non_canonical_last_char() {
        // 14 URL-safe chars, but 'B' can never be the last char of a
        // generated ID (only -, F, V, k are possible in this alphabet).
        assert_eq!(
            ShortId::try_from("AAAAAAAAAAAAAB"),
            Err(ShortIdError::InvalidString)
        );
        for last in ['-', 'F', 'V', 'k'] {
            let s = format!("AAAAAAAAAAAAA{last}");
            assert!(ShortId::try_from(s.as_str()).is_ok());
        }
    }

    #[test]
    fn test_generated_ids_round_trip_through_try_from() {
        for _ in 0..100 {
            let id = ShortId::random();
            assert_eq!(ShortId::try_from(id.as_str()).unwrap(), id);
        }
    }

    #[test]
    fn test_shortid_try_from_wrong_length() {
        assert_eq!(
            ShortId::try_from(String::from("short")),
            Err(ShortIdError::InvalidString)
        );
        assert_eq!(
            ShortId::try_from(String::from("this_is_way_too_long_to_be_valid")),
            Err(ShortIdError::InvalidString)
        );
    }

    #[test]
    fn test_shortid_try_from_invalid_chars() {
        // Exactly 14 chars but contains characters outside the URL-safe alphabet
        assert_eq!(
            ShortId::try_from(String::from("invalid chars!")),
            Err(ShortIdError::InvalidString)
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_ordered_ids_sort_by_timestamp_across_alphabet_boundaries() {
        // Sweep timestamps across every alphabet boundary: encoded IDs
        // must be strictly increasing as strings whenever the timestamp
        // increases, regardless of the random suffix. Use encode_ordered
        // with a fixed timestamp step and compare prefix-dominated order
        // by checking consecutive timestamps far enough apart that the
        // timestamp bytes differ, plus exact boundary values.
        let base = 1_760_000_000_000_000u64; // ~2025 in microseconds
        let mut prev = encode_ordered(base, 10);
        for step in 1..20_000u64 {
            // 1ms steps: timestamp prefix always increases.
            let id = encode_ordered(base + step * 1_000, 10);
            assert!(prev < id, "order inversion at step {step}: {prev} !< {id}");
            prev = id;
        }
        // Boundary timestamps where encoded chars cross alphabet ranges
        // (the old base64url encoding inverted order at such points).
        for &ts in &[
            0u64,
            1,
            (1 << 48) - 1,
            1 << 48,
            (1 << 54) - 1,
            1 << 54,
            base,
            base + 1,
        ] {
            let a = encode_ordered(ts, 10);
            let b = encode_ordered(ts + 1_000_000, 10);
            assert!(a < b, "boundary inversion at {ts}: {a} !< {b}");
        }
    }

    #[test]
    fn test_alphabet_is_in_ascii_order() {
        // String order matches byte order only if larger values have larger character codes.
        assert!(ALPHABET.is_sorted());
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_encode_is_order_preserving_for_bytes() {
        // For equal-length inputs, string order == byte order.
        let cases: [&[u8]; 6] = [
            &[0, 0, 0],
            &[0, 0, 1],
            &[0, 255, 255],
            &[1, 0, 0],
            &[127, 255, 255],
            &[255, 255, 255],
        ];
        for w in cases.windows(2) {
            assert!(encode(w[0]) < encode(w[1]));
        }
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_next_timestamp_always_increases() {
        let mut last = 0;
        // The clock moves on, stands still, goes back, stays behind, and passes `last` again
        let clock = [100, 100, 100, 50, 103, 104, 105, 200];
        let used = clock.map(|now| next_timestamp(&mut last, now));
        assert_eq!(used, [100, 101, 102, 103, 104, 105, 106, 200]);
    }

    #[cfg(feature = "std")]
    #[test]
    fn test_timestamp_micros_round_trip() {
        let ts = 1_760_000_123_456_789u64;
        let id = ShortId::try_from(encode_ordered(ts, 10).as_str()).unwrap();
        assert_eq!(id.timestamp_micros(), ts);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn test_serde_round_trip_and_validation() {
        let id = ShortId::random();
        let json = serde_json::to_string(&id).unwrap();
        assert_eq!(json, format!("\"{}\"", id.as_str()));
        let back: ShortId = serde_json::from_str(&json).unwrap();
        assert_eq!(back, id);
        assert!(serde_json::from_str::<ShortId>("\"not-valid!!\"").is_err());
        assert!(serde_json::from_str::<ShortId>("\"AAAAAAAAAAAAAB\"").is_err());
    }
}
