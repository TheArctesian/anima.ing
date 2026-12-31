//! The form of each answer.
use serde_json::{Value, json};

use crate::Result;

pub fn reply(result: Result<Value>) -> Value {
    match result {
        Ok(data) => json!({ "version": 1, "ok": true, "data": data }),
        Err(error) => json!({
            "version": 1,
            "ok": false,
            "error": { "code": error.code(), "message": error.to_string() },
        }),
    }
}
