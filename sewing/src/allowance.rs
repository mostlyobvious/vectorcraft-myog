use serde_json::Value;

use crate::{CUTTING_LINE, host, kept};

pub fn run(selected: &[Value], allowance: f64) -> Result<Vec<Value>, &'static str> {
    let is_cutting_line = |object: &Value| object["name"] == CUTTING_LINE;
    let seams: Vec<_> = selected.iter().filter(|o| !is_cutting_line(o)).collect();
    if seams.is_empty() {
        return Err("Select one or more pattern pieces.");
    }
    if !seams.iter().all(|seam| is_closed(seam)) {
        return Err("Close the shape first: a seam allowance goes all the way around.");
    }
    for (i, seam) in selected.iter().enumerate() {
        if is_cutting_line(seam) {
            continue;
        }
        let cutting_line = host::offset(&seam["id"], allowance);
        host::style(&cutting_line, CUTTING_LINE, host::GREY);
        // A piece made earlier keeps its group; only its cutting line is replaced.
        if !selected.get(i + 1).is_some_and(is_cutting_line) {
            let name = seam["name"].as_str().unwrap_or("Piece");
            host::rename(&seam["id"], "Seam line");
            host::group(name, vec![seam["id"].clone(), cutting_line]);
        }
    }
    Ok(seams.into_iter().map(kept).collect())
}

fn is_closed(object: &Value) -> bool {
    let subpaths = object["path"]["subpaths"].as_array();
    subpaths.is_some_and(|subpaths| subpaths.iter().all(|subpath| subpath["closed"] == true))
}
