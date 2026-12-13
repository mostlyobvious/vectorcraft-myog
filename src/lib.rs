// The host functions exist only inside VectorCraft, so a native build of this crate is empty.
#![cfg(target_family = "wasm")]

mod allowance;
mod gusset;
mod host;
mod piece;
mod seam;

use serde_json::{Value, json};

const SEAM_LINE: &str = "Seam line";
const CUTTING_LINE: &str = "Cutting line";
const MARKS: &str = "Alignment marks";

#[unsafe(no_mangle)]
pub extern "C" fn vc_alloc(size: u32) -> *mut u8 {
    Vec::leak(vec![0; size as usize]).as_mut_ptr()
}

/// # Safety
/// The host passes two blocks from `vc_alloc`, filled to the given lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vc_run(
    input: *const u8,
    input_len: u32,
    params: *const u8,
    params_len: u32,
) -> i64 {
    let (input, params) = unsafe {
        (
            std::slice::from_raw_parts(input, input_len as usize),
            std::slice::from_raw_parts(params, params_len as usize),
        )
    };
    let (Ok(input), Ok(params)) = (
        serde_json::from_slice(input),
        serde_json::from_slice(params),
    ) else {
        return -1;
    };
    let output = match run(&input, &params) {
        Ok(objects) => json!({"objects": objects}),
        Err(message) => json!({"error": message}),
    };
    let bytes = output.to_string().into_bytes().leak();
    ((bytes.len() as i64) << 32) | bytes.as_ptr() as i64
}

/// Returns the selected objects to keep and the ones to add; VectorCraft deletes the others.
fn run(input: &Value, params: &Value) -> Result<Vec<Value>, &'static str> {
    let selected = input["objects"].as_array().map_or(&[][..], Vec::as_slice);
    let millimetres = |name: &str| params[name].as_f64().unwrap_or_default() * seam::MM;
    match params["_context"]["command"].as_str() {
        Some("gusset") => gusset::run(selected, millimetres("width"), millimetres("allowance")),
        _ => allowance::run(selected, millimetres("allowance")),
    }
}

/// Splits the selected shapes into pattern pieces and marks drawn inside them, such as drill holes.
/// A piece that already has an allowance stays one, also when it lies on top of another.
fn pieces_and_marks(selected: &[Value]) -> (Vec<&Value>, Vec<&Value>) {
    let drawn = |object: &&Value| object["name"] != CUTTING_LINE && object["name"] != MARKS;
    let shapes: Vec<_> = selected.iter().filter(drawn).collect();
    let outlines: Vec<_> = shapes.iter().map(|shape| seam::outline(shape)).collect();
    let inside_another = |i: usize| {
        let mut others = (0..shapes.len()).filter(|other| *other != i);
        others.any(|other| seam::lies_inside(&outlines[i], &outlines[other]))
    };
    let (mut pieces, mut marks) = (Vec::new(), Vec::new());
    for (i, shape) in shapes.iter().enumerate() {
        if shape["name"] == SEAM_LINE || !inside_another(i) {
            pieces.push(*shape);
        } else {
            marks.push(*shape);
        }
    }
    (pieces, marks)
}
