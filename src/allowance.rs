use serde_json::{Value, json};

use crate::names::{CUTTING_LINE, MARKS, Role, SEAM_LINE, role};
use crate::piece::{Mark, Piece};
use crate::seam::{Curve, MM, Seam, is_straight};
use crate::{host, selection};

pub fn run(selected: &[Value], allowance: f64) -> Result<Vec<Value>, &'static str> {
    let (seams, marks_inside) = selection::pieces_and_marks(selected);
    if seams.is_empty() {
        return Err("Select one or more pattern pieces.");
    }
    let pieces = seams
        .iter()
        .map(|seam| piece(seam, allowance))
        .collect::<Result<Vec<_>, _>>()?;

    let mut objects: Vec<_> = marks_inside
        .iter()
        .map(|mark| json!({"id": mark["id"]}))
        .collect();
    for (i, (seam, piece)) in seams.iter().zip(&pieces).enumerate() {
        if seam["name"] != SEAM_LINE {
            let name = match role(seam) {
                Some(Role::Seam(Some(strip))) => strip.group,
                _ => seam["name"].as_str().unwrap_or("Piece"),
            };
            host::group(name, vec![seam["id"].clone()]);
        }
        // VectorCraft puts a new object just above the one listed before it, in the same group.
        objects.push(json!({"id": seam["id"], "name": SEAM_LINE}));
        let others = pieces.iter().enumerate().filter(|(j, _)| *j != i);
        let mut marks = piece.marks_at_corners();
        marks.extend(piece.marks_where_others_end(others.map(|(_, other)| other)));
        if !marks.is_empty() {
            objects.push(json!({
                "name": MARKS,
                "type": "compound",
                "path": {"subpaths": marks.iter().map(open_path).collect::<Vec<_>>()},
                "strokes": [host::stroke(host::RED)],
            }));
        }
        if let Some(cutting_line) = piece.cutting_line() {
            objects.push(json!({
                "name": CUTTING_LINE,
                "path": {"subpaths": [closed_path(&cutting_line)]},
                "strokes": [host::stroke(host::GREY)],
            }));
        } else {
            let joins = if piece.has_narrow_tip() {
                host::Joins::Round
            } else {
                host::Joins::Miter
            };
            let cutting_line = host::offset(&seam["id"], allowance, joins);
            host::style(&cutting_line, CUTTING_LINE, host::GREY);
        }
    }
    Ok(objects)
}

fn piece(shape: &Value, allowance: f64) -> Result<Piece, &'static str> {
    let seam = Seam::from_object(shape).ok_or("A seam line has to be a single line.")?;
    if seam.segments.len() < 2 {
        return Err("A seam line needs at least two segments.");
    }
    if seam.opening().is_some_and(|opening| opening.length <= MM) {
        return Err("Close the shape first: its ends meet.");
    }
    Ok(Piece::new(seam, allowance))
}

fn closed_path(curves: &[Curve]) -> Value {
    let anchors: Vec<_> = curves
        .iter()
        .zip(curves.iter().cycle().skip(curves.len() - 1))
        .map(|(curve, previous)| {
            let mut anchor = json!({"p": curve[0]});
            if !is_straight(previous) {
                anchor["in"] = json!(previous[2]);
            }
            if !is_straight(curve) {
                anchor["out"] = json!(curve[1]);
            }
            anchor
        })
        .collect();
    json!({"closed": true, "anchors": anchors})
}

fn open_path(mark: &Mark) -> Value {
    json!({"closed": false, "anchors": mark.map(|point| json!({"p": point}))})
}
