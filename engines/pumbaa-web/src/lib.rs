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


use std::io::Cursor;
use rbx_dom_weak::{types::{Ref, Variant}, ustr, WeakDom};
use serde_json::{json, Map, Value};

fn parse_project(bytes: &[u8], input_format: &str) -> Result<WeakDom, JsError> {
    match input_format {
        "binary" => rbx_binary::from_reader(Cursor::new(bytes))
            .map_err(|error| JsError::new(&format!("RBXL/RBXM reader: {error}"))),
        "xml" => rbx_xml::from_reader_default(Cursor::new(bytes))
            .map_err(|error| JsError::new(&format!("RBXLX/RBXMX reader: {error}"))),
        _ => Err(JsError::new("Unknown Roblox project format; expected binary or xml.")),
    }
}

fn instance_to_json(dom: &WeakDom, referent: Ref, depth: usize) -> Result<Value, JsError> {
    if depth > 4096 {
        return Err(JsError::new("The instance hierarchy is deeper than the safe export limit."));
    }
    let instance = dom.get_by_ref(referent)
        .ok_or_else(|| JsError::new("An instance reference in the project tree is missing."))?;

    let mut properties = Map::new();
    for (key, value) in &instance.properties {
        let encoded = serde_json::to_value(value)
            .map_err(|error| JsError::new(&format!("Could not serialize property {}: {error}", key)))?;
        properties.insert(key.to_string(), encoded);
    }

    // Roblox stores script Source as a string Variant in the serialized DOM.
    let source = match instance.properties.get(&ustr("Source")) {
        Some(Variant::String(value)) => Value::String(value.clone()),
        _ => Value::Null,
    };

    let mut children = Vec::with_capacity(instance.children().len());
    for child in instance.children() {
        children.push(instance_to_json(dom, *child, depth + 1)?);
    }

    Ok(json!({
        "ClassName": instance.class.to_string(),
        "Name": instance.name,
        "Referent": format!("{:?}", instance.referent()),
        "Source": source,
        "Properties": properties,
        "Children": children
    }))
}

/// Inspect a complete Roblox place or model and return its typed instance tree.
#[wasm_bindgen]
pub fn inspect_project(data: &[u8], input_format: &str) -> Result<String, JsError> {
    let dom = parse_project(data, input_format)?;
    let root = instance_to_json(&dom, dom.root_ref(), 0)?;
    let report = json!({
        "format": input_format,
        "root": root
    });
    serde_json::to_string_pretty(&report)
        .map_err(|error| JsError::new(&format!("Could not encode project report: {error}")))
}

/// Read a Roblox place/model and write a fresh binary file from the parsed DOM.
/// The caller chooses the extension according to place (.rbxl) or model (.rbxm).
#[wasm_bindgen]
pub fn export_project_binary(data: &[u8], input_format: &str) -> Result<Vec<u8>, JsError> {
    let dom = parse_project(data, input_format)?;
    let top_level_refs = dom.root().children().to_vec();
    let mut output = Vec::new();
    rbx_binary::to_writer(&mut output, &dom, &top_level_refs)
        .map_err(|error| JsError::new(&format!("Could not rebuild binary Roblox file: {error}")))?;
    Ok(output)
}
