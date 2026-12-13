use serde_json::{Value, json};

use crate::seam::{MM, Seam};
use crate::{host, is_seam};

const GAP: f64 = 40.0 * MM;
const TEXT_SIZE: f64 = 20.0;

pub fn run(selected: &[Value], width: f64, allowance: f64) -> Result<Vec<Value>, &'static str> {
    const ONE_PANEL: &str = "Select one panel: its seam line, or the piece with its allowance.";
    let mut seams = selected.iter().filter(|object| is_seam(object));
    let (Some(panel), None) = (seams.next(), seams.next()) else {
        return Err(ONE_PANEL);
    };
    let seam = Seam::from_object(panel).ok_or(ONE_PANEL)?;
    if seam.segments.is_empty() {
        return Err("The selected path has no length.");
    }
    let bound = |i: usize| panel["bounds"][i].as_f64().unwrap_or_default();
    number_panel(&seam);
    draw(&seam, [bound(0), bound(3) + GAP], width, allowance);
    Ok(selected.iter().map(|o| json!({"id": o["id"]})).collect())
}

fn number_panel(seam: &Seam) {
    let numbers = seam
        .points()
        .iter()
        .enumerate()
        .map(|(i, point)| {
            let position = [0, 1].map(|axis| point.position[axis] + point.inward[axis] * 8.0 * MM);
            marker(i + 1, position, TEXT_SIZE)
        })
        .collect();
    host::group("Panel numbers", numbers);
}

fn marker(number: usize, centre: [f64; 2], width: f64) -> Value {
    let number = number.to_string();
    let circle = host::circle(centre, width / 2.0, host::BLACK);
    let text = host::text(&number, centre, width * 0.7, host::WHITE);
    host::group(&number, vec![circle, text])
}

fn draw(seam: &Seam, [left, top]: [f64; 2], width: f64, allowance: f64) {
    let (right, bottom) = (left + seam.length(), top + width);
    let text_size = TEXT_SIZE.min(width / 3.0);

    let seam_line = rectangle(left, top, right, bottom);
    let mut parts = vec![host::outline("Gusset seam", &seam_line, host::BLACK)];
    if allowance > 0.0 {
        let cut = rectangle(
            left - allowance,
            top - allowance,
            right + allowance,
            bottom + allowance,
        );
        parts.push(host::outline("Gusset cut", &cut, host::GREY));
    }

    let inset = text_size * 0.65;
    let number = |number: usize, x: f64| marker(number, [x, top + inset], text_size);
    parts.push(number(1, left + inset));
    let mut notches = String::new();
    let mut x = left;
    for (i, segment) in seam.segments.iter().enumerate() {
        let length = format!("{} mm", (segment.length / MM * 10.0).round() / 10.0);
        let size_that_fits = segment.length * 0.8 / (length.len() as f64 * 0.5);
        let middle = [x + segment.length / 2.0, (top + bottom) / 2.0];
        let size = text_size.min(size_that_fits);
        parts.push(host::text(&length, middle, size, host::BLACK));
        x += segment.length;
        if i + 1 < seam.segments.len() {
            parts.push(number(i + 2, x));
            notches.push_str(&format!(
                "M{x} {} L{x} {top} M{x} {bottom} L{x} {} ",
                top - allowance,
                bottom + allowance
            ));
        }
    }
    let last = if seam.closed {
        1
    } else {
        seam.segments.len() + 1
    };
    parts.push(number(last, right - inset));
    if allowance > 0.0 && !notches.is_empty() {
        parts.push(host::outline("Gusset notches", &notches, host::BLACK));
    }
    host::group("Gusset", parts);
}

fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> String {
    format!("M{x0} {y0} L{x1} {y0} L{x1} {y1} L{x0} {y1} Z")
}
