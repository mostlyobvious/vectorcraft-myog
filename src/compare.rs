use serde_json::Value;

use crate::seam::{MM, Seam};

const SELECT: &str = "Select two seam lines, each a single path with length.";
const PAIRS: &str = "Enter interior point pairs in sewing order, like 2:3 4:5.";

pub fn report(selected: &[Value], params: &Value) -> Result<String, &'static str> {
    let mut paths = crate::paths(selected);
    let mut distances = || {
        let seam = paths.next().and_then(Seam::from_object).ok_or(SELECT)?;
        let mut points = Vec::new();
        let mut distance = 0.;
        for segment in seam.segments {
            distance += segment.length / MM;
            points.push(distance);
        }
        let end = points.pop().ok_or(SELECT)?;
        Ok((points, end))
    };
    let (a, end_a) = distances()?;
    let (b, end_b) = distances()?;
    if paths.next().is_some() {
        return Err(SELECT);
    }
    let mut report = format!("mm A {end_a:.2}, B {end_b:.2} | B-A interval / cumulative");
    let mut previous = (0., 0.);
    let mut append = |label: &str, x: f64, y: f64| {
        if x <= previous.0 || y <= previous.1 {
            return Err(PAIRS);
        }
        let cumulative = difference(y - x);
        let interval = difference((y - previous.1) - (x - previous.0));
        report.push_str(&format!(" | {label} {interval}/{cumulative}"));
        previous = (x, y);
        Ok(())
    };
    for pair in params["marks"]
        .as_str()
        .unwrap_or_default()
        .split_whitespace()
    {
        let (left, right) = pair.split_once(':').ok_or(PAIRS)?;
        let x = point(&a, left)?;
        let mut y = point(&b, right)?;
        if params["reverse"] == true {
            y = end_b - y;
        }
        append(pair, x, y)?;
    }
    append("end", end_a, end_b)?;
    if report.len() > 200 {
        return Err("The report exceeds 200 characters. Compare fewer point pairs.");
    }
    Ok(report)
}

fn difference(mm: f64) -> String {
    format!("{mm:+.2}").replace("-0.00", "+0.00")
}

fn point(stations: &[f64], text: &str) -> Result<f64, &'static str> {
    let n: usize = text.parse().map_err(|_| PAIRS)?;
    stations
        .get(n.checked_sub(2).ok_or(PAIRS)?)
        .copied()
        .ok_or(PAIRS)
}
