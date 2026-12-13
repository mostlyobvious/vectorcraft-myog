use serde_json::{Value, json};

pub type Color = [u8; 3];

pub const BLACK: Color = [0; 3];
pub const WHITE: Color = [0xff; 3];
pub const GREY: Color = [0xbb; 3];
pub const RED: Color = [0xe6, 0, 0];

const LINE_WIDTH: f64 = 1.0;

const MANIFEST: &str = include_str!("manifest.json");

#[used]
#[unsafe(link_section = "vc_manifest")]
static MANIFEST_SECTION: [u8; MANIFEST.len()] = *MANIFEST.as_bytes().first_chunk().unwrap();

#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn vc_call(id: *const u8, id_len: usize, args: *const u8, args_len: usize) -> i32;
    fn vc_call_result(out: *mut u8, out_cap: usize) -> i32;
}

/// Returns null when the command fails: VectorCraft then fails the whole run and reports why.
fn call(command: &str, args: Value) -> Value {
    let args = args.to_string();
    unsafe {
        if vc_call(command.as_ptr(), command.len(), args.as_ptr(), args.len()) != 0 {
            return Value::Null;
        }
        let mut result = vec![0; vc_call_result(std::ptr::null_mut(), 0).max(0) as usize];
        vc_call_result(result.as_mut_ptr(), result.len());
        serde_json::from_slice(&result).unwrap_or_default()
    }
}

pub fn outline(name: &str, path: &str, color: Color) -> Value {
    let id = call("path.create", json!({"d": path}))["id"].take();
    style(&id, name, color);
    id
}

pub fn offset(id: &Value, distance: f64, joins: &str) -> Value {
    call("select.set", json!({"ids": [id]}));
    let args = json!({"offset": distance, "joins": joins});
    call("object.path.offsetPath", args)["ids"][0].take()
}

/// `objectOnly` keeps the colours the user has chosen for the next shape they draw.
pub fn style(id: &Value, name: &str, color: Color) {
    call(
        "paint.setFill",
        json!({"id": id, "none": true, "objectOnly": true}),
    );
    call(
        "paint.setStroke",
        json!({"id": id, "color": hex(color), "objectOnly": true}),
    );
    call(
        "stroke.set",
        json!({"id": id, "weight": LINE_WIDTH, "objectOnly": true}),
    );
    rename(id, name);
}

/// The same line as `style` gives, for an object in the plug-in's output.
pub fn stroke(color: Color) -> Value {
    let [r, g, b] = color.map(|part| f64::from(part) / 255.0);
    json!({"paint": {"type": "solid", "color": {"model": "rgb", "r": r, "g": g, "b": b}}, "width": LINE_WIDTH})
}

pub fn circle([x, y]: [f64; 2], radius: f64, color: Color) -> Value {
    let (left, right) = (x - radius, x + radius);
    let arc = format!("A{radius} {radius} 0 1 0");
    let path = format!("M{left} {y} {arc} {right} {y} {arc} {left} {y} Z");
    let id = call("path.create", json!({"d": path}))["id"].take();
    call(
        "paint.setFill",
        json!({"id": id, "color": hex(color), "objectOnly": true}),
    );
    call(
        "paint.setStroke",
        json!({"id": id, "none": true, "objectOnly": true}),
    );
    id
}

pub fn text(text: &str, [x, y]: [f64; 2], size: f64, color: Color) -> Value {
    const HALF_DIGIT_HEIGHT: f64 = 0.33;
    let baseline = y + size * HALF_DIGIT_HEIGHT;
    let args = json!({"text": text, "x": x, "y": baseline, "size": size, "justify": "center", "color": hex(color)});
    call("text.create", args)["id"].take()
}

pub fn group(name: &str, ids: Vec<Value>) -> Value {
    let id = call("object.group", json!({"ids": ids}))["id"].take();
    rename(&id, name);
    id
}

fn rename(id: &Value, name: &str) {
    call("object.setProps", json!({"id": id, "name": name}));
}

fn hex([r, g, b]: Color) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
