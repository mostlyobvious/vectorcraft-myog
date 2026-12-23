#![cfg(target_family = "wasm")]

mod plugin;
pub mod seam;

use base64::{Engine, engine::general_purpose::STANDARD};
use seam::{MM, Seam, cross};
use serde_json::{Value, json};

const MANIFEST: &str = include_str!("../materials/manifest.json");

#[derive(serde::Serialize)]
struct Materials {
    parts: Vec<Part>,
}

#[derive(serde::Serialize)]
struct Part {
    id: u64,
    name: String,
    quantity: u32,
    area_mm2: Option<f64>,
    seam_mm: Option<f64>,
    cut_mm: Option<f64>,
    length_mm: Option<f64>,
}

fn run(input: &Value, _: &Value) -> Result<Value, &'static str> {
    if input["version"] != 5 {
        return Err("Unsupported VectorCraft document version.");
    }
    let mut parts = Vec::new();
    visit(&input["document"]["layers"], &mut parts)?;
    if parts.is_empty() {
        return Err("No MYOG pieces found. Name a path Cut: or Length: followed by its part name.");
    }
    let text = toml::to_string(&Materials { parts })
        .map_err(|_| "Cannot write material quantities as TOML.")?;
    Ok(json!({"dataBase64": STANDARD.encode(text)}))
}

fn visit(nodes: &Value, parts: &mut Vec<Part>) -> Result<(), &'static str> {
    for node in nodes.as_array().into_iter().flatten() {
        let kind = &node["kind"];
        let name = node["name"].as_str().unwrap_or_default();
        let children = &kind["children"];
        if let Some(items) = children.as_array() {
            let mut seam: Option<&Value> = None;
            let mut cut: Option<&Value> = None;
            for item in items {
                let slot = match item["name"].as_str() {
                    Some("Seam line" | "Gusset seam" | "Gusset seam 2") => &mut seam,
                    Some("Cutting line" | "Gusset cut" | "Gusset cut 2") => &mut cut,
                    _ => continue,
                };
                if slot.replace(item).is_some() {
                    return Err("Keep each seam and its cutting line in their own group.");
                }
            }
            if let Some(stitching) = seam {
                let outline = match cut {
                    Some(outline) => outline,
                    None if stitching["name"] != "Seam line" => stitching,
                    None => return Err("A MYOG piece is missing its cutting line."),
                };
                parts.push(part(
                    node,
                    name.strip_prefix("Cut:").unwrap_or(name),
                    Some(path(&outline["kind"])?),
                    Some(path(&stitching["kind"])?),
                )?);
            } else if cut.is_some() {
                return Err("A MYOG piece is missing its seam line.");
            }
            visit(children, parts)?;
        } else if let Some(label) = name.strip_prefix("Cut:") {
            parts.push(part(node, label, Some(path(kind)?), None)?);
        } else if let Some(label) = name.strip_prefix("Length:") {
            parts.push(part(node, label, None, Some(path(kind)?))?);
        }
    }
    Ok(())
}

fn path(kind: &Value) -> Result<Seam, &'static str> {
    Seam::from_path(kind, 0.0)
        .filter(|s| !s.segments.is_empty())
        .ok_or("Each measured path needs one continuous outline.")
}

fn part(
    node: &Value,
    label: &str,
    cut: Option<Seam>,
    line: Option<Seam>,
) -> Result<Part, &'static str> {
    let label = label.trim();
    let (name, quantity) = match label.rsplit_once(" x") {
        Some((name, n)) if n.starts_with(|c: char| c.is_ascii_digit()) => (
            name,
            n.parse::<std::num::NonZeroU32>()
                .map_err(|_| "Use a positive whole quantity, like Side x2.")?
                .get(),
        ),
        _ => (label, 1),
    };
    if name.is_empty() {
        return Err("Give every measured part a name.");
    }
    if cut.as_ref().is_some_and(|s| !s.closed) {
        return Err("Close each cutting outline before exporting its area.");
    }
    let mm = |s: &Seam| (s.length() / MM * 100.).round() / 100.;
    let (seam_mm, length_mm) = if cut.is_some() {
        (line.as_ref().map(mm), None)
    } else {
        (None, line.as_ref().map(mm))
    };
    Ok(Part {
        id: node["id"].as_u64().ok_or("Missing part identifier.")?,
        name: name.to_owned(),
        quantity,
        area_mm2: cut.as_ref().map(area_mm2),
        seam_mm,
        cut_mm: cut.as_ref().map(mm),
        length_mm,
    })
}

fn area_mm2(cut: &Seam) -> f64 {
    // Green's theorem integrated over each cubic Bézier segment.
    let signed: f64 = cut
        .segments
        .iter()
        .map(|segment| {
            let [a, b, c, d] = segment.curve;
            6. * (cross(a, b) + cross(c, d))
                + 3. * (cross(a, c) + cross(b, c) + cross(b, d))
                + cross(a, d)
        })
        .sum();
    (signed.abs() / 20. / MM.powi(2) * 1000.).round() / 1000.
}
