//! Zero-copy JSON-RPC processing module
//!
//! This module provides optimized, zero-copy parsing and processing
//! of JSON-RPC messages using simd-json
#[cfg(feature = "zero-copy")]
mod processor;

#[cfg(feature = "zero-copy")]
mod parser;

#[cfg(feature = "zero-copy")]
mod types;

#[cfg(feature = "zero-copy")]
mod server_wrapper;

#[cfg(feature = "zero-copy")]
pub use parser::ZeroCopyParser;
#[cfg(feature = "zero-copy")]
pub use parser::{JsonRpcErrorBorrowed, JsonRpcRequestBorrowed, JsonRpcResponseBorrowed};
#[cfg(feature = "zero-copy")]
pub use processor::ZeroCopyJsonRpcProcessor;

#[cfg(not(feature = "zero-copy"))]
pub struct ZeroCopyJsonRpcProcessor;

#[cfg(feature = "zero-copy")]
pub use processor::{FastPathResult, ProcessingStats};
#[cfg(feature = "zero-copy")]
pub use types::ProcessingResult;

#[cfg(not(feature = "zero-copy"))]
impl ZeroCopyJsonRpcProcessor {
    pub fn new() -> Self {
        panic!("zero-copy feature not enabled")
    }
}

/// Core trait for message processors with zero-copy capability
pub trait MessageProcessor {
    type Input;
    type Output;
    type Error;

    fn process_zero_copy(&mut self, input: &[u8]) -> Result<Self::Output, Self::Error>;

    fn process_standard(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;
}
