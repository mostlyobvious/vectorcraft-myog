// The host functions exist only inside VectorCraft, so a native build of this crate is empty.
#![cfg(target_family = "wasm")]

mod allowance;
mod compare;
mod gusset;
mod host;
mod marks;
mod piece;
mod plugin;
mod seam;

use serde_json::{Value, json};

const SEAM_LINE: &str = "Seam line";
const CUTTING_LINE: &str = "Cutting line";
const MARKS: &str = "Alignment marks";

const MANIFEST: &str = include_str!("manifest.json");

/// Returns the selected objects to keep and the ones to add; VectorCraft deletes the others.
fn run(input: &Value, params: &Value) -> Result<Value, &'static str> {
    let selected = input["objects"].as_array().map_or(&[][..], Vec::as_slice);
    let millimetres = |name: &str| match params[name].as_f64() {
        Some(value) => Ok(value * seam::MM),
        None => Err("The plug-in did not get a measurement it needs."),
    };
    let objects = match params["_context"]["command"].as_str() {
        Some("match_marks") => {
            marks::run(selected, millimetres("spacing")?, params["reverse"] == true)
        }
        Some("compare_seams") => {
            let notice = compare::report(selected, params)?;
            return Ok(json!({"objects": keep(selected), "notice": notice}));
        }
        Some("gusset") => gusset::run(
            selected,
            millimetres("width")?,
            millimetres("taper")?,
            params["split"].as_u64().unwrap_or_default() as usize,
            millimetres("allowance")?,
        ),
        Some("seam_allowance") | None => allowance::run(selected, millimetres("allowance")?),
        Some(_) => Err("The plug-in does not know this command."),
    }?;
    Ok(json!({"objects": objects}))
}

fn seam_pair(selected: &[Value]) -> Result<[seam::Seam; 2], &'static str> {
    const SELECT: &str = "Select two seam lines, each a single path with length.";
    let mut paths = paths(selected);
    let mut next = || {
        paths
            .next()
            .and_then(seam::Seam::from_object)
            .filter(|s| !s.segments.is_empty())
            .ok_or(SELECT)
    };
    let pair = [next()?, next()?];
    if paths.next().is_some() {
        return Err(SELECT);
    }
    Ok(pair)
}

fn keep(selected: &[Value]) -> Vec<Value> {
    selected.iter().map(|o| json!({"id": o["id"]})).collect()
}

fn paths(selected: &[Value]) -> impl Iterator<Item = &Value> {
    selected
        .iter()
        .filter(|object| object["name"] != CUTTING_LINE && object["name"] != MARKS)
}

fn pieces_and_marks(selected: &[Value]) -> (Vec<&Value>, Vec<&Value>) {
    let shapes: Vec<_> = paths(selected).collect();
    let outlines: Vec<_> = shapes.iter().map(|shape| seam::outline(shape)).collect();
    let inside_another = |i: usize| {
        (0..shapes.len())
            .filter(|other| *other != i)
            .any(|other| seam::lies_inside(&outlines[i], &outlines[other]))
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
