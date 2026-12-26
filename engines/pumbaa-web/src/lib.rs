use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn decompile(data: &[u8]) -> Result<String, JsError> {
    luau_core::decompile(data).map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen]
pub fn disassemble(data: &[u8], show_debug: bool) -> Result<String, JsError> {
    luau_core::disassemble(data, show_debug)
        .map_err(|error| JsError::new(&error.to_string()))
}

#[wasm_bindgen]
pub fn info(data: &[u8]) -> Result<String, JsError> {
    let metadata = luau_core::info(data)
        .map_err(|error| JsError::new(&error.to_string()))?;
    serde_json::to_string_pretty(&metadata)
        .map_err(|error| JsError::new(&error.to_string()))
}
