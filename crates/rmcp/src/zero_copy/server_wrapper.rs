use crate::zero_copy::{
    FastPathResult, ProcessingResult, ProcessingStats, ZeroCopyJsonRpcProcessor,
};

/// wrapper to integrate zero-copy into existing servers

pub struct ZeroCopyServerHandler<T> {
    inner: T,
    processor: ZeroCopyJsonRpcProcessor,
    fast_path_enabled: bool,
}

impl<T> ZeroCopyServerHandler<T> {
    pub fn new(inner: T) -> Self {
        Self {
            inner,
            processor: ZeroCopyJsonRpcProcessor::new(),
            fast_path_enabled: true,
        }
    }

    pub fn with_fast_path(mut self, enabled: bool) -> Self {
        self.fast_path_enabled = enabled;
        self
    }

    pub fn process_request(
        &mut self,
        input: &[u8],
    ) -> Result<ProcessingResult<String>, Box<dyn std::error::Error>> {
        // convert to mutable for zero-copy processing
        let mut input_copy = input.to_vec();

        if self.fast_path_enabled {
            match self.processor.process_with_fast_path(&mut input_copy) {
                Ok(result) => {
                    let method = match &result.result {
                        FastPathResult::Optimized(req) => req.method().to_string(),
                        FastPathResult::Standard(req) => req.method().to_string(),
                    };

                    Ok(ProcessingResult {
                        result: method,
                        used_zero_copy: result.used_zero_copy,
                        processing_time_ns: result.processing_time_ns,
                    })
                }
                Err(e) => Err(Box::new(e)),
            }
        } else {
            match self.processor.process_bytes(&mut input_copy) {
                Ok(result) => {
                    let method = result.result.method().to_string();
                    Ok(ProcessingResult {
                        result: method,
                        used_zero_copy: result.used_zero_copy,
                        processing_time_ns: result.processing_time_ns,
                    })
                }
                Err(e) => Err(Box::new(e)),
            }
        }
    }

    pub fn stats(&self) -> &ProcessingStats {
        self.processor.stats()
    }

    pub fn inner(&self) -> &T {
        &self.inner
    }

    pub fn inner_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}
