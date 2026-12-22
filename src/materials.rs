#![cfg(target_family = "wasm")]

mod plugin;
pub mod seam;

use base64::{Engine, engine::general_purpose::STANDARD};
use seam::{MM, Seam, cross};
use serde_json::{Value, json};

const MANIFEST: &str = include_str!("../materials/manifest.json");
const HEADER: &str = "id,name,quantity,area_m2_each,area_m2_total,cut_mm_each,seam_mm_each,length_mm_each,length_mm_total\n";

fn run(input: &Value, _: &Value) -> Result<Value, &'static str> {
    if input["version"] != 5 {
        return Err("Unsupported VectorCraft document version.");
    }
    let mut csv = String::from(HEADER);
    visit(&input["document"]["layers"], &mut csv)?;
    if csv == HEADER {
        return Err("No MYOG pieces found. Name a path Cut: or Length: followed by its part name.");
    }
    Ok(json!({"dataBase64": STANDARD.encode(csv)}))
}

fn visit(nodes: &Value, csv: &mut String) -> Result<(), &'static str> {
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
                row(
                    csv,
                    node,
                    name.strip_prefix("Cut:").unwrap_or(name),
                    Some(path(&outline["kind"])?),
                    Some(path(&stitching["kind"])?),
                )?;
            } else if cut.is_some() {
                return Err("A MYOG piece is missing its seam line.");
            }
            visit(children, csv)?;
        } else if let Some(label) = name.strip_prefix("Cut:") {
            row(csv, node, label, Some(path(kind)?), None)?;
        } else if let Some(label) = name.strip_prefix("Length:") {
            row(csv, node, label, None, Some(path(kind)?))?;
        }
    }
    Ok(())
}

fn path(kind: &Value) -> Result<Seam, &'static str> {
    Seam::from_object(kind)
        .filter(|s| !s.segments.is_empty())
        .ok_or("Each measured path needs one continuous outline.")
}

fn row(
    csv: &mut String,
    node: &Value,
    label: &str,
    cut: Option<Seam>,
    line: Option<Seam>,
) -> Result<(), &'static str> {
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
    let name = name.replace('"', "\"\"");
    let id = &node["id"];
    csv.push_str(&format!("{id},\"{name}\",{quantity},"));
    let quantity = f64::from(quantity);
    if let Some(cut) = cut {
        if !cut.closed {
            return Err("Close each cutting outline before exporting its area.");
        }
        let area = area_m2(&cut);
        let seam = line
            .map(|s| format!("{:.2}", s.length() / MM))
            .unwrap_or_default();
        csv.push_str(&format!(
            "{area:.9},{:.9},{:.2},{seam},,\n",
            area * quantity,
            cut.length() / MM
        ));
    } else if let Some(line) = line {
        let length = line.length() / MM;
        csv.push_str(&format!(",,,,{length:.2},{:.2}\n", length * quantity));
    }
    Ok(())
}

fn area_m2(cut: &Seam) -> f64 {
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
    signed.abs() / 20. / (1000. * MM).powi(2)
}
