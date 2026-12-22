use serde_json::Value;

use crate::seam::{MM, Seam, Segment};
use crate::{host, pieces_and_marks};

const GAP: f64 = 40.0 * MM;
const TEXT_SIZE: f64 = 20.0;

pub fn run(
    selected: &[Value],
    width: f64,
    taper: f64,
    split: usize,
    allowance: f64,
) -> Result<Vec<Value>, &'static str> {
    const ONE_PANEL: &str = "Select one panel: its seam line, or the piece with its allowance.";
    let (pieces, _) = pieces_and_marks(selected);
    let [panel] = pieces[..] else {
        return Err(ONE_PANEL);
    };
    let seam = Seam::from_object(panel).ok_or(ONE_PANEL)?;
    if seam.segments.is_empty() {
        return Err("The selected path has no length.");
    }
    let end = if taper == 0. { width } else { taper };
    let last = if seam.closed {
        1
    } else {
        seam.segments.len() + 1
    };
    let bound = |i: usize| panel["bounds"][i].as_f64().unwrap_or_default();
    let left = bound(0);
    let mut top = bound(3) + GAP;
    let mut strip = |segments: &[Segment], numbers, widths| {
        draw(segments, numbers, widths, [left, top], allowance)?;
        top += width.max(end) + GAP + 2. * allowance;
        Ok(())
    };
    if split == 0 {
        if seam.closed && width != end {
            return Err("Choose a split point so the closed strip can return to its start width.");
        }
        strip(&seam.segments, [1, last], [width, end])?;
    } else {
        if !(2..=seam.segments.len()).contains(&split) {
            return Err("Split at a numbered point between the start and end.");
        }
        let (first, second) = seam.segments.split_at(split - 1);
        let (join, finish) = if seam.closed {
            (end, width)
        } else {
            let fraction = length(first) / seam.length();
            (width + (end - width) * fraction, end)
        };
        strip(first, [1, split], [width, join])?;
        strip(second, [split, last], [join, finish])?;
    }
    number_panel(&seam);
    Ok(crate::keep(selected))
}

fn number_panel(seam: &Seam) {
    let numbers = seam
        .points()
        .iter()
        .enumerate()
        .map(|(i, point)| {
            marker(
                i + 1,
                [0, 1].map(|axis| point.position[axis] + point.inward[axis] * 8.0 * MM),
                TEXT_SIZE,
            )
        })
        .collect();
    host::group("Panel numbers", numbers);
}

pub fn marker(number: usize, centre: [f64; 2], width: f64) -> Value {
    let number = number.to_string();
    host::group(
        &number,
        vec![
            host::circle(centre, width / 2.0, host::BLACK),
            host::text(&number, centre, width * 0.7, host::WHITE),
        ],
    )
}

fn length(segments: &[Segment]) -> f64 {
    segments.iter().map(|s| s.length).sum()
}

fn draw(
    segments: &[Segment],
    [first, last]: [usize; 2],
    [width, end]: [f64; 2],
    [left, top]: [f64; 2],
    allowance: f64,
) -> Result<(), &'static str> {
    let sewn = length(segments);
    let sin = (width - end) / (2. * sewn);
    if sin.abs() as f32 >= 1.0 {
        return Err("Reduce the width change: the strip is too short for this taper.");
    }
    let cos = (1. - sin * sin).sqrt();
    let right = left + sewn * cos;
    let middle = top + width.max(end) / 2.;
    let text_size = TEXT_SIZE.min(width.min(end) / 3.0);
    let name = |kind: &str| {
        if first == 1 {
            kind.to_owned()
        } else {
            format!("{kind} 2")
        }
    };
    let outline = |extra: f64| {
        let x0 = left - extra;
        let x1 = right + extra;
        let a = width / 2. + extra * (1. + sin) / cos;
        let b = end / 2. + extra * (1. - sin) / cos;
        format!(
            "M{x0} {} L{x1} {} L{x1} {} L{x0} {} Z",
            middle - a,
            middle - b,
            middle + b,
            middle + a
        )
    };
    let mut parts = vec![host::outline(
        &name("Gusset seam"),
        &outline(0.),
        host::BLACK,
    )];
    if allowance > 0.0 {
        parts.push(host::outline(
            &name("Gusset cut"),
            &outline(allowance),
            host::GREY,
        ));
    }

    let inset = text_size * 0.65;
    let number = |number: usize, x: f64| {
        marker(
            number,
            [x, middle - width / 2. + ((x - left) * sin + inset) / cos],
            text_size,
        )
    };
    parts.push(number(first, left + inset));
    let mut notches = String::new();
    let mut x = left;
    let mut half = width / 2.;
    for (i, segment) in segments.iter().enumerate() {
        let length = format!("{} mm", (segment.length / MM * 10.0).round() / 10.0);
        let span = segment.length * cos;
        let size_that_fits = span * 0.8 / (length.len() as f64 * 0.5);
        parts.push(host::text(
            &length,
            [x + span / 2.0, middle],
            text_size.min(size_that_fits),
            host::BLACK,
        ));
        x += span;
        half -= segment.length * sin;
        if i + 1 < segments.len() {
            parts.push(number(first + i + 1, x));
            let outside = x + allowance * sin;
            let outer = half + allowance * cos;
            notches.push_str(&format!(
                "M{outside} {} L{x} {} M{x} {} L{outside} {} ",
                middle - outer,
                middle - half,
                middle + half,
                middle + outer
            ));
        }
    }
    parts.push(number(last, right - inset));
    if allowance > 0.0 && !notches.is_empty() {
        parts.push(host::outline(
            &name("Gusset notches"),
            &notches,
            host::BLACK,
        ));
    }
    host::group(&name("Gusset"), parts);
    Ok(())
}
