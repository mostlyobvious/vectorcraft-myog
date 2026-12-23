use serde_json::{Value, json};

use crate::names::{Role, role};
use crate::seam::{self, Seam};

pub fn seam_pair(selected: &[Value]) -> Result<[Seam; 2], &'static str> {
    const SELECT: &str = "Select two seam lines, each a single path with length.";
    let mut paths = paths(selected);
    let mut next = || {
        paths
            .next()
            .and_then(Seam::from_object)
            .filter(|s| !s.segments.is_empty())
            .ok_or(SELECT)
    };
    let pair = [next()?, next()?];
    if paths.next().is_some() {
        return Err(SELECT);
    }
    Ok(pair)
}

pub fn keep(selected: &[Value]) -> Vec<Value> {
    selected.iter().map(|o| json!({"id": o["id"]})).collect()
}

pub fn pieces_and_marks(selected: &[Value]) -> (Vec<&Value>, Vec<&Value>) {
    let shapes: Vec<_> = paths(selected).collect();
    let outlines: Vec<_> = shapes.iter().map(|shape| seam::outline(shape)).collect();
    let inside_another = |i: usize| {
        (0..shapes.len())
            .filter(|other| *other != i)
            .any(|other| seam::lies_inside(&outlines[i], &outlines[other]))
    };
    let mut pieces = Vec::new();
    let mut marks: Vec<_> = selected
        .iter()
        .filter(|object| matches!(role(object), Some(Role::Notches)))
        .collect();
    for (i, shape) in shapes.iter().enumerate() {
        if matches!(role(shape), Some(Role::Seam(_))) || !inside_another(i) {
            pieces.push(*shape);
        } else {
            marks.push(*shape);
        }
    }
    (pieces, marks)
}

fn paths(selected: &[Value]) -> impl Iterator<Item = &Value> {
    selected
        .iter()
        .filter(|object| !matches!(role(object), Some(Role::Cut | Role::Marks | Role::Notches)))
}
