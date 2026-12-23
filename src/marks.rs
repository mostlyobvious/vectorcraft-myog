use serde_json::Value;

use crate::seam::{MM, Seam, add, scale, subtract};
use crate::{gusset, host, selection};

pub fn run(selected: &[Value], spacing: f64, reverse: bool) -> Result<Vec<Value>, &'static str> {
    let [a, b] = selection::seam_pair(selected)?;
    let common = a.length().min(b.length());
    let count = ((common - 0.01 * MM) / spacing).floor() as usize;
    if count == 0 {
        return Err("Choose a spacing shorter than both seam lines.");
    }
    if count > 25 {
        return Err("Increase the spacing to draw at most 25 pairs of marks.");
    }
    draw(&a, "A", spacing, count, false);
    draw(&b, "B", spacing, count, reverse);
    Ok(selection::keep(selected))
}

fn draw(seam: &Seam, name: &str, spacing: f64, count: usize, reverse: bool) {
    let inward = if seam.clockwise() { MM } else { -MM };
    let length = seam.length();
    let mut ticks = String::new();
    let mut marks = Vec::new();
    let corners = seam.points();
    let mut index = 0;
    let mut start = 0.;
    for i in 1..=count {
        let number = if reverse { count + 1 - i } else { i };
        let distance = number as f64 * spacing;
        let at = if reverse { length - distance } else { distance };
        let (point, normal) = loop {
            let segment = &seam.segments[index];
            let distance = at - start;
            let past = ((distance - segment.length) / MM * 100.).round() as i64;
            match past {
                0 => {
                    let corner = &corners[index + 1];
                    break (corner.position, scale(corner.inward, MM));
                }
                1.. => {
                    start += segment.length;
                    index += 1;
                }
                _ => {
                    let position = segment.position_after(distance);
                    let point = segment.beside(position, 0.);
                    break (point, subtract(segment.beside(position, inward), point));
                }
            }
        };
        let beside = |mm| add(point, scale(normal, mm));
        let [x, y] = point;
        let [u, v] = beside(3.);
        ticks.push_str(&format!("M{x} {y} L{u} {v} "));
        marks.push(gusset::marker(number, beside(7.), 6. * MM));
    }
    marks.push(host::outline(&format!("Ticks {name}"), &ticks, host::BLACK));
    host::group(&format!("Matched marks {name}"), marks);
}
