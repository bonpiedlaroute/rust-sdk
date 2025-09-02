//! JSON parsing with optional SIMD acceleration
//!
//! This module provides a unified interface for JSON parsing that automatically
//! uses SIMD acceleration when the "simd-json" feature is enabled.



#[cfg(feature = "simd-json")]
use simd_json::serde as json_parser;

#[cfg(not(feature = "simd-json"))]
use serde_json as json_parser;

use serde::{Deserialize, Serialize};

/// Parse JSON from a mutable byte slice
pub fn from_slice<T>(data: &mut [u8]) -> Result<T, serde_json::Error>
where 
    T: for<'de> Deserialize<'de>,
{
    #[cfg(feature = "simd-json")]
    {
        json_parser::from_slice(data)
            .map_err( |e| {
                // Convert simd_json error to serde_json error for compatibility
                    serde_json::Error::io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    e.to_string()
                    ))
                })
    }

    #[cfg(not(feature = "simd-json"))]
    {
        json_parser::from_slice(data)
    }
}


/// Serialize to JSON string
pub fn to_string<T>(value: &T) -> Result<String, serde_json::Error>
where
    T: Serialize,
{
    // always use serde_json for serialization as simd-json doesn't provide serialization
    serde_json::to_string(value)
}

/// Serialize to JSON bytes
pub fn to_vec<T>(value: &T) -> Result<Vec<u8>, serde_json::Error>
where
    T: Serialize,
{
    // Always  use serde_json for serialization
    serde_json::to_vec(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn test_from_slice() {

        let mut json = br#"{"key":"value", "number": 42}"#.to_vec();

        let result: Value = from_slice(&mut json).unwrap();

        assert_eq!(result["key"], "value");
        assert_eq!(result["number"], 42);
    }

    #[test]
    fn test_roundtrip() {
        let original = serde_json::json!({
            "string": "test",
            "number": 123,
            "array":[1, 2, 3],
            "object": {"nested" : true}
        });

        let serialized = to_string(&original).unwrap();

        let deserialized: Value = serde_json::from_str(&serialized).unwrap();

        assert_eq!(original, deserialized);
    }

    #[test]
    fn verify_simd_json_usage() {
        let json = r#"{"test": 123}"#;
        let mut bytes = json.as_bytes().to_vec();
        
        #[cfg(feature = "simd-json")]
        {
            // Test direct avec simd_json pour éliminer toute couche d'abstraction
            let result1: simd_json::OwnedValue = simd_json::to_owned_value(&mut bytes).unwrap();
            println!("Direct simd_json works: {:?}", result1);
            
            // Test via votre interface
            let result2: serde_json::Value = from_slice(&mut bytes).unwrap();
            println!("Via rmcp::json works: {:?}", result2);
        }
    }
}