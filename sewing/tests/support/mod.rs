use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use serde_json::{Value, json};

const MM: f64 = 72.0 / 25.4;

pub struct Drawing(Value);

impl Drawing {
    pub fn all(&self, name: &str) -> Vec<&Value> {
        fn within<'a>(node: &'a Value, name: &str, found: &mut Vec<&'a Value>) {
            if node["name"] == name {
                found.push(node);
            }
            let children = node["children"].as_array();
            children
                .into_iter()
                .flatten()
                .for_each(|child| within(child, name, found));
        }
        let mut found = Vec::new();
        self.0["layers"]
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

    pub fn distance_from_left(&self, from: &str, to: &str) -> f64 {
        rounded_millimetres(self.bound(to, "x") - self.bound(from, "x"))
    }

    /// Names of the objects in a group, in the order they were drawn.
    pub fn contents(&self, group: &str) -> Vec<&str> {
        let children = self.find(group)["children"].as_array().unwrap();
        children
            .iter()
            .rev()
            .map(|child| child["name"].as_str().unwrap())
            .collect()
    }

    fn bound(&self, name: &str, key: &str) -> f64 {
        self.find(name)["bounds"][key].as_f64().unwrap()
    }
}

fn rounded_millimetres(points: f64) -> f64 {
    (points / MM * 10.0).round() / 10.0
}

pub fn panel(path: &str) -> Value {
    json!({"command": "path.create", "params": {"d": in_points(path)}})
}

pub fn run(command: &str, params: Value) -> Value {
    json!({"command": format!("plugin.gs.hraba.sewing.{command}"), "params": {"params": params}})
}

pub fn draw(steps: &[Value]) -> Result<Drawing, String> {
    let permissions = ["doc.read", "doc.write", "commands"];
    let mut all = vec![
        json!({"command": "plugin.install", "params": {"path": *PLUGIN, "grant": permissions}}),
        json!({"command": "file.new", "params": {"width": "2000 mm", "height": "1000 mm"}}),
    ];
    all.extend_from_slice(steps);
    all.push(json!({"command": "document.inspect"}));
    vectorcraft(&all).map(Drawing)
}

fn vectorcraft(steps: &[Value]) -> Result<Value, String> {
    let cli = std::env::var("VECTORCRAFT_CLI")
        .unwrap_or("/Applications/VectorCraft.app/Contents/MacOS/vectorcraft-cli".into());
    let mut process = Command::new(cli)
        .args(["run", "--allow-plugin-grants", "--commands", "-"])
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
    let last = output
        .stdout
        .trim_ascii_end()
        .split(|byte| *byte == b'\n')
        .next_back()
        .unwrap();
    Ok(serde_json::from_slice::<Value>(last).unwrap()["result"].take())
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
        "/target/wasm32-unknown-unknown/release/sewing.wasm"
    )
});
