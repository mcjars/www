use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn format(file: &str, content: &str) -> Result<String, JsError> {
    config_format::format(file, content)
        .map(|(value, _)| value)
        .map_err(|err| JsError::new(&err.to_string()))
}

// Returns the parsed config as a JSON string, or `undefined` when the format is not supported.
#[wasm_bindgen]
pub fn parse(file: &str, content: &str) -> Result<Option<String>, JsError> {
    config_format::parse(file, content)
        .map(|parsed| parsed.map(|parsed| parsed.to_string()))
        .map_err(|err| JsError::new(&err.to_string()))
}
