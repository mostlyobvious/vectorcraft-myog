use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Deserializer, Value, json};

const MM: f64 = 72.0 / 25.4;

pub type Point = [f64; 2];

pub struct Drawing {
    layers: Value,
    saved: Value,
    pub file: std::path::PathBuf,
    pub notice: Value,
}

impl Drawing {
    pub fn materials(&self) -> Result<Value, String> {
        let file = self.file.with_extension("toml");
        let exporter = Path::new(*PLUGIN).with_file_name("myog_materials.wasm");
        vectorcraft(
            &[
                json!({"command":"plugin.install","params":{"path":exporter}}),
                json!({"command":"file.open","params":{"path":self.file}}),
            ],
            &file,
        )?;
        let text = std::fs::read_to_string(file).unwrap();
        Ok(toml::from_str(&text).unwrap())
    }

    pub fn all(&self, name: &str) -> Vec<&Value> {
        fn within<'a>(node: &'a Value, name: &str, found: &mut Vec<&'a Value>) {
            if node["name"] == name {
                found.push(node);
            }
            node["children"]
                .as_array()
                .into_iter()
                .flatten()
                .for_each(|child| within(child, name, found));
        }
        let mut found = Vec::new();
        self.layers
            .as_array()
            .unwrap()
            .iter()
            .for_each(|layer| within(layer, name, &mut found));
        found
    }

    pub fn find(&self, name: &str) -> &Value {
        let found = self.all(name);
        assert_eq!(found.len(), 1, "expected one {name}");
        found[0]
    }

    pub fn size(&self, name: &str) -> [f64; 2] {
        ["width", "height"].map(|key| rounded_millimetres(self.bound(name, key)))
    }

    /// Names of the objects in a group, in the order they were drawn.
    pub fn contents(&self, group: &str) -> Vec<&str> {
        self.find(group)["children"]
            .as_array()
            .unwrap()
            .iter()
            .rev()
            .map(|child| child["name"].as_str().unwrap())
            .collect()
    }

    pub fn centres(&self, group: &str) -> Vec<(&str, Point)> {
        self.find(group)["children"]
            .as_array()
            .unwrap()
            .iter()
            .rev()
            .map(|child| (child["name"].as_str().unwrap(), centre(child)))
            .collect()
    }

    pub fn straight_lengths(&self, name: &str) -> Vec<f64> {
        self.curves(name)
            .concat()
            .into_iter()
            .map(|[a, _, _, b]| rounded_millimetres((b[0] - a[0]).hypot(b[1] - a[1])))
            .collect()
    }

    pub fn points(&self, name: &str) -> Vec<Point> {
        self.lines(name).concat()
    }

    pub fn lines(&self, name: &str) -> Vec<Vec<Point>> {
        let points = |curves: Vec<[Point; 4]>| {
            let mut points: Vec<_> = curves
                .iter()
                .map(|curve| curve[0])
                .chain(curves.last().map(|curve| curve[3]))
                .collect();
            if points.first() == points.last() {
                points.pop();
            }
            points
                .into_iter()
                .map(|point| point.map(rounded_millimetres))
                .collect()
        };
        self.curves(name).into_iter().map(points).collect()
    }

    pub fn distances_along_curves(&self, name: &str, centre: Point) -> Vec<f64> {
        self.curves(name)
            .concat()
            .iter()
            .filter(|curve| curve[0] != curve[1] || curve[2] != curve[3])
            .flat_map(|curve| {
                (0..=4).map(|step| {
                    let t = f64::from(step) / 4.0;
                    let u = 1.0 - t;
                    let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    let [x, y] = [0, 1].map(|axis| {
                        (0..4).map(|i| weights[i] * curve[i][axis]).sum::<f64>() - centre[axis] * MM
                    });
                    rounded_millimetres(x.hypot(y))
                })
            })
            .collect()
    }

    fn curves(&self, name: &str) -> Vec<Vec<[Point; 4]>> {
        fn subpaths<'a>(node: &'a Value, found: &mut Vec<&'a Value>) {
            match node {
                Value::Object(fields) if fields.contains_key("anchors") => found.push(node),
                Value::Object(fields) => fields.values().for_each(|v| subpaths(v, found)),
                Value::Array(items) => items.iter().for_each(|v| subpaths(v, found)),
                _ => {}
            }
        }
        fn named<'a>(node: &'a Value, name: &str, found: &mut Vec<&'a Value>) {
            match node {
                Value::Object(fields) if node["name"] == name => {
                    fields.values().for_each(|v| subpaths(v, found));
                }
                Value::Object(fields) => fields.values().for_each(|v| named(v, name, found)),
                Value::Array(items) => items.iter().for_each(|v| named(v, name, found)),
                _ => {}
            }
        }
        let point = |anchor: &Value, key: &str| {
            let key = if anchor[key].is_null() { "p" } else { key };
            [0, 1].map(|axis| anchor[key][axis].as_f64().unwrap())
        };
        let curves = |subpath: &Value| {
            let anchors = subpath["anchors"].as_array().unwrap();
            let open = usize::from(subpath["closed"] != true);
            anchors
                .iter()
                .zip(anchors.iter().cycle().skip(1))
                .take(anchors.len() - open)
                .map(|(a, b)| {
                    [
                        point(a, "p"),
                        point(a, "out"),
                        point(b, "in"),
                        point(b, "p"),
                    ]
                })
                .collect()
        };
        let mut found = Vec::new();
        named(&self.saved["document"], name, &mut found);
        found.into_iter().map(curves).collect()
    }

    fn bound(&self, name: &str, key: &str) -> f64 {
        self.find(name)["bounds"][key].as_f64().unwrap()
    }
}

pub fn centre(object: &Value) -> Point {
    [("x", "width"), ("y", "height")].map(|(start, size)| {
        let [start, size] = [start, size].map(|key| object["bounds"][key].as_f64().unwrap());
        rounded_millimetres(start + size / 2.0)
    })
}

pub fn rounded_millimetres(points: f64) -> f64 {
    (points / MM * 10.0).round() / 10.0
}

pub fn panel(path: &str) -> Value {
    println!("Shape: {path}");
    json!({"command": "path.create", "params": {"d": in_points(path)}})
}

pub fn run(command: &str, params: Value) -> Value {
    json!({"command": format!("plugin.gs.hraba.myog.{command}"), "params": {"params": params}})
}

pub fn draw(steps: &[Value]) -> Result<Drawing, String> {
    let permissions = ["doc.read", "doc.write", "commands"];
    let mut all = vec![
        json!({"command": "plugin.install", "params": {"path": *PLUGIN, "grant": permissions}}),
        json!({"command": "file.new", "params": {"width": "2000 mm", "height": "1000 mm"}}),
    ];
    all.extend_from_slice(steps);
    all.push(json!({"command": "document.inspect"}));
    static DRAWINGS: AtomicUsize = AtomicUsize::new(0);
    let number = DRAWINGS.fetch_add(1, Ordering::Relaxed);
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{number}.vectorcraft"));
    let replies = vectorcraft(&all, &file)?;
    let notice = replies
        .iter()
        .find_map(|r| r["result"].get("notice"))
        .cloned()
        .unwrap_or_default();
    let layers = replies
        .into_iter()
        .find(|r| r["command"] == "document.inspect")
        .unwrap()["result"]["layers"]
        .take();
    // Images and the like follow the JSON in the same file.
    let saved = std::fs::read(&file).unwrap();
    let saved = Deserializer::from_slice(&saved).into_iter().next();
    Ok(Drawing {
        file,
        notice,
        layers,
        saved: saved.unwrap().unwrap(),
    })
}

fn vectorcraft(steps: &[Value], file: &Path) -> Result<Vec<Value>, String> {
    let cli = std::env::var("VECTORCRAFT_CLI")
        .unwrap_or("/Applications/VectorCraft.app/Contents/MacOS/vectorcraft-cli".into());
    let mut process = Command::new(cli)
        .args([
            "run",
            "--allow-plugin-grants",
            "--commands",
            "-",
            "--export",
        ])
        .arg(file)
        .env("VECTORCRAFT_NO_PREFS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(json!(steps).to_string().as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    if !output.status.success() {
        return Err(String::from_utf8(output.stderr).unwrap());
    }
    Ok(output
        .stdout
        .split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .collect())
}

fn in_points(path: &str) -> String {
    let word_in_points = |word: &str| match word.find(|c: char| c.is_ascii_digit()) {
        Some(at) => format!("{}{}", &word[..at], word[at..].parse::<f64>().unwrap() * MM),
        None => word.into(),
    };
    path.split(' ')
        .map(word_in_points)
        .collect::<Vec<_>>()
        .join(" ")
}

static PLUGIN: LazyLock<&str> = LazyLock::new(|| {
    let built = Command::new(env!("CARGO"))
        .args(["build", "--release", "--target", "wasm32-unknown-unknown"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .unwrap();
    assert!(built.success());
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/target/wasm32-unknown-unknown/release/myog.wasm"
    )
});
