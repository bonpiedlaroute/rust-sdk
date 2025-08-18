use simd_json::{
    BorrowedValue,
    prelude::{ValueAsObject, ValueAsScalar},
};

/// Zero-copy JSON-RPC parser using simd-json
pub struct ZeroCopyParser;

impl ZeroCopyParser {
    pub fn new() -> Self {
        Self {}
    }

    /// Parse JSON-RPC request with zero-copy when possible
    pub fn parse_request<'a>(
        &mut self,
        input: &'a mut [u8],
    ) -> Result<JsonRpcRequestBorrowed<'a>, ParseError> {
        match simd_json::to_borrowed_value(input) {
            Ok(parsed) => {
                if let Some(obj) = parsed.as_object() {
                    let jsonrpc = obj
                        .get("jsonrpc")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| ParseError::MissingField("jsonrpc".to_string()))?;

                    let method = obj
                        .get("method")
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| ParseError::MissingField("method".to_string()))?;

                    let params = obj.get("params");

                    let id = obj.get("id");

                    // Unsafe but necessarry for zero-copy
                    unsafe {
                        let jsonrpc: &'a str = std::mem::transmute(jsonrpc);
                        let method: &'a str = std::mem::transmute(method);
                        let params = std::mem::transmute(params);
                        let id = std::mem::transmute(id);

                        Ok(JsonRpcRequestBorrowed {
                            jsonrpc,
                            method,
                            params,
                            id,
                        })
                    }
                } else {
                    Err(ParseError::NotAnObject)
                }
            }
            Err(e) => Err(ParseError::SimdJson(e)),
        }
    }

    /// Fast validation that this looks like JSON-RPC without full parsing
    pub fn quick_validate(&self, input: &[u8]) -> bool {
        // quick heuristics before expensive parsing
        if input.len() < 20 {
            return false;
        }

        let has_jsonrpc = memchr::memmem::find(input, b"\"jsonrpc\"").is_some();

        let has_method_or_result = memchr::memmem::find(input, b"\"method\"").is_some()
            || memchr::memmem::find(input, b"\"result\"").is_some()
            || memchr::memmem::find(input, b"\"error\"").is_some();

        has_jsonrpc && has_method_or_result
    }
}

impl Default for ZeroCopyParser {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("simd-json error: {0}")]
    SimdJson(#[from] simd_json::Error),

    #[error("JSON is not an object")]
    NotAnObject,

    #[error("Missing required field: {0}")]
    MissingField(String),

    #[error("Invalid error field format")]
    InvalidErrorField,
}

#[derive(Debug)]
pub struct JsonRpcRequestBorrowed<'a> {
    pub jsonrpc: &'a str,
    pub method: &'a str,
    pub params: Option<&'a BorrowedValue<'a>>,
    pub id: Option<&'a BorrowedValue<'a>>,
}

impl JsonRpcRequestBorrowed<'_> {
    pub fn is_notification(&self) -> bool {
        self.id.is_none()
    }

    pub fn method(&self) -> &str {
        self.method
    }

    pub fn is_method(&self, method: &str) -> bool {
        self.method == method
    }

    pub fn is_fast_path_method(&self) -> bool {
        matches!(
            self.method,
            "tools/call" | "tools/list" | "ping" | "initialize" | "notifications/initialized"
        )
    }
}

#[derive(Debug)]
pub struct JsonRpcResponseBorrowed<'a> {
    pub jsonrpc: &'a str,
    pub result: Option<&'a BorrowedValue<'a>>,
    pub error: Option<JsonRpcErrorBorrowed<'a>>,
    pub id: Option<&'a BorrowedValue<'a>>,
}

#[derive(Debug)]
pub struct JsonRpcErrorBorrowed<'a> {
    pub code: i64,
    pub message: &'a str,
    pub data: Option<&'a BorrowedValue<'a>>,
}
