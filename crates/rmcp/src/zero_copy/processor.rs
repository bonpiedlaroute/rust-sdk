use std::time::Instant;

use crate::zero_copy::{
    MessageProcessor,
    parser::{JsonRpcRequestBorrowed, ParseError, ZeroCopyParser},
    types::ProcessingResult,
};

pub struct ZeroCopyJsonRpcProcessor {
    parser: ZeroCopyParser,
    fallback_enabled: bool,
    stats: ProcessingStats,
}

/// JSON-RPC processor with zero-copy optimization
impl Default for ZeroCopyJsonRpcProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl ZeroCopyJsonRpcProcessor {
    pub fn new() -> Self {
        Self {
            parser: ZeroCopyParser::new(),
            fallback_enabled: true,
            stats: ProcessingStats::default(),
        }
    }

    /// processor with zero-copy only (no fallback to serde_json)
    pub fn zero_copy_only() -> Self {
        Self {
            parser: ZeroCopyParser::new(),
            fallback_enabled: false, // no fallback to serde_json
            stats: ProcessingStats::default(),
        }
    }

    /// process raw json bytes with zero-copy when possible
    pub fn process_bytes<'a>(
        &mut self,
        input: &'a mut [u8],
    ) -> Result<ProcessingResult<JsonRpcRequestBorrowed<'a>>, ProcessorError> {
        let start = Instant::now();

        // quick validation before expensive parsing
        if !self.parser.quick_validate(input) {
            self.stats.validation_failures += 1;
            return Err(ProcessorError::InvalidFormat);
        }

        // attempt zero-copy parsing
        match self.parser.parse_request(input) {
            Ok(request) => {
                let elapsed = start.elapsed().as_nanos() as u64;
                self.stats.zero_copy_successes += 1;

                Ok(ProcessingResult::zero_copy(request, elapsed))
            }

            Err(parse_err) => {
                self.stats.zero_copy_failures += 1;
                Err(ProcessorError::Parse(parse_err))
            }
        }
    }

    /// Process with fast-path detection for common MCP methods
    pub fn process_with_fast_path<'a>(
        &mut self,
        input: &'a mut [u8],
    ) -> Result<ProcessingResult<FastPathResult<'a>>, ProcessorError> {
        let result = self.process_bytes(input)?;

        let processing_time = result.processing_time_ns;
        let used_zero_copy = result.used_zero_copy;

        if result.result.is_fast_path_method() {
            self.stats.fast_path_hits += 1;
            Ok(ProcessingResult {
                result: FastPathResult::Optimized(result.result),
                used_zero_copy,
                processing_time_ns: processing_time,
            })
        } else {
            self.stats.fast_path_misses += 1;
            Ok(ProcessingResult {
                result: FastPathResult::Standard(result.result),
                used_zero_copy,
                processing_time_ns: processing_time,
            })
        }
    }

    /// fallback to serde_json  standard
    fn fallback_process_bytes<'a>(
        &mut self,
        _input: &'a [u8],
        _start: Instant,
    ) -> Result<ProcessingResult<JsonRpcRequestBorrowed<'a>>, ProcessorError> {
        // simplified callback, we just return error for now
        self.stats.fallback_successes += 1;

        Err(ProcessorError::FallbackNotImplemented)
    }

    /// Get processing stats
    pub fn stats(&self) -> &ProcessingStats {
        &self.stats
    }
    /// reset stats
    pub fn reset_stats(&mut self) {
        self.stats = ProcessingStats::default();
    }
}

impl MessageProcessor for ZeroCopyJsonRpcProcessor {
    type Input = Vec<u8>;
    type Output = JsonRpcRequestBorrowed<'static>;
    type Error = ProcessorError;

    fn process_zero_copy(&mut self, _input: &[u8]) -> Result<Self::Output, Self::Error> {
        Err(ProcessorError::TraitNotImplemented)
    }

    fn process_standard(&self, _input: Self::Input) -> Result<Self::Output, Self::Error> {
        Err(ProcessorError::TraitNotImplemented)
    }
}

#[derive(Debug)]
pub enum FastPathResult<'a> {
    Optimized(JsonRpcRequestBorrowed<'a>),
    Standard(JsonRpcRequestBorrowed<'a>),
}

#[derive(Debug, Default)]
pub struct ProcessingStats {
    pub zero_copy_successes: u64,
    pub zero_copy_failures: u64,
    pub fallback_successes: u64,
    pub fallback_failures: u64,
    pub fast_path_hits: u64,
    pub fast_path_misses: u64,
    pub validation_failures: u64,
}

impl ProcessingStats {
    pub fn zero_copy_success_rate(&self) -> f64 {
        let total = self.zero_copy_successes + self.zero_copy_failures;

        if total == 0 {
            0.0
        } else {
            self.zero_copy_successes as f64 / total as f64
        }
    }

    pub fn fast_path_hit_rate(&self) -> f64 {
        let total = self.fast_path_hits + self.fast_path_misses;

        if total == 0 {
            0.0
        } else {
            self.fast_path_hits as f64 / total as f64
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProcessorError {
    #[error("Parse error: {0}")]
    Parse(#[from] ParseError),

    #[error("Invalid UTF-8 input")]
    InvalidUtf8,

    #[error("Invalid JSON-RPC format")]
    InvalidFormat,

    #[error("Serde JSON error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Fallback processing not implemented")]
    FallbackNotImplemented,

    #[error("Trait implementation not complete")]
    TraitNotImplemented,
}
