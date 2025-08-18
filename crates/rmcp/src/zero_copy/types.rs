use std::borrow::Cow;

use simd_json::BorrowedValue;

/// Zero-copy JSON-RPC request using borrowed values
#[derive(Debug, Clone)]
pub struct JsonRpcRequest<'a> {
    pub jsonrpc: Cow<'a, str>,
    pub method: Cow<'a, str>,
    pub params: Option<BorrowedValue<'a>>,
    pub id: Option<BorrowedValue<'a>>,
}

impl JsonRpcRequest<'_> {
    /// Check if this is a notification (no id field)
    pub fn is_notification(&self) -> bool {
        self.id.is_none()
    }

    /// Get method as str
    pub fn method(&self) -> &str {
        &self.method
    }

    /// Check if this is a specific method (optimized for comparison)
    pub fn is_method(&self, method: &str) -> bool {
        self.method.as_ref() == method
    }

    /// Fast path detection for common MCP methods
    pub fn is_fast_path_method(&self) -> bool {
        matches!(
            self.method.as_ref(),
            "tools/call" | "tools/list" | "ping" | "initialize" | "notifications/initialized"
        )
    }
}

/// Zero-copy JSON-RPC response
#[derive(Debug, Clone)]
pub struct JsonRpcResponse<'a> {
    pub jsonrpc: Cow<'a, str>,
    pub result: Option<BorrowedValue<'a>>,
    pub error: Option<JsonRpcError<'a>>,
    pub id: Option<BorrowedValue<'a>>,
}

/// Zero-copy JSON-RPC error
#[derive(Debug, Clone)]
pub struct JsonRpcError<'a> {
    pub code: i64,
    pub message: Cow<'a, str>,
    pub data: Option<BorrowedValue<'a>>,
}

/// Zero-copy JSON-RPC notification
#[derive(Debug, Clone)]
pub struct JsonRpcNotification<'a> {
    pub jsonrpc: Cow<'a, str>,
    pub method: Cow<'a, str>,
    pub params: Option<BorrowedValue<'a>>,
}

/// Processing result with performance metrics
#[derive(Debug)]
pub struct ProcessingResult<T> {
    pub result: T,
    pub used_zero_copy: bool,
    pub processing_time_ns: u64,
}

impl<T> ProcessingResult<T> {
    pub fn zero_copy(result: T, time_ns: u64) -> Self {
        Self {
            result,
            used_zero_copy: true,
            processing_time_ns: time_ns,
        }
    }

    pub fn fallback(result: T, time_ns: u64) -> Self {
        Self {
            result,
            used_zero_copy: false,
            processing_time_ns: time_ns,
        }
    }
}
