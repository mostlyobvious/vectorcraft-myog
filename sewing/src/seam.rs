use serde_json::Value;

pub const MM: f64 = 72.0 / 25.4;

type Vector = [f64; 2];

pub struct Seam {
    pub closed: bool,
    pub segments: Vec<Segment>,
}

pub struct Segment {
    pub length: f64,
    curve: [Vector; 4],
}

pub struct SeamPoint {
    pub position: Vector,
    pub inward: Vector,
}

impl Seam {
    pub fn from_path(path: &Value) -> Self {
        let closed = path["closed"] == true;
        let anchors = path["anchors"].as_array().map_or(&[][..], Vec::as_slice);
        let next = anchors.iter().cycle().skip(1);
        let count = anchors.len().saturating_sub(if closed { 0 } else { 1 });
        let segments = anchors
            .iter()
            .zip(next)
            .take(count)
            .map(|(from, to)| Segment::between(from, to))
            .filter(|segment| segment.length > 0.01 * MM)
            .collect();
        Self { closed, segments }
    }

    pub fn length(&self) -> f64 {
        self.segments.iter().map(|segment| segment.length).sum()
    }

    pub fn points(&self) -> Vec<SeamPoint> {
        let side = if self.clockwise() { 1.0 } else { -1.0 };
        let last = self.segments.len() - 1;
        let point = |position, before: Option<&Segment>, after: Option<&Segment>| {
            let arriving = before.or(after).map_or([0.0; 2], |s| {
                if before.is_some() {
                    s.end_direction()
                } else {
                    s.start_direction()
                }
            });
            let leaving = after.map_or(arriving, Segment::start_direction);
            let along = unit([arriving[0] + leaving[0], arriving[1] + leaving[1]]);
            SeamPoint {
                position,
                inward: [-along[1] * side, along[0] * side],
            }
        };
        let mut points: Vec<_> = (0..=last)
            .map(|i| {
                let before = if i > 0 {
                    Some(i - 1)
                } else {
                    self.closed.then_some(last)
                };
                point(
                    self.segments[i].curve[0],
                    before.map(|b| &self.segments[b]),
                    Some(&self.segments[i]),
                )
            })
            .collect();
        if !self.closed {
            points.push(point(
                self.segments[last].curve[3],
                Some(&self.segments[last]),
                None,
            ));
        }
        points
    }

    fn clockwise(&self) -> bool {
        let doubled_area: f64 = self
            .segments
            .iter()
            .flat_map(|segment| segment.curve.windows(2))
            .map(|pair| pair[0][0] * pair[1][1] - pair[1][0] * pair[0][1])
            .sum();
        doubled_area > 0.0
    }
}

impl Segment {
    fn between(from: &Value, to: &Value) -> Self {
        let handle = |anchor: &Value, name: &str| {
            vector(&anchor[name])
                .or(vector(&anchor["p"]))
                .unwrap_or_default()
        };
        let curve = [
            handle(from, "p"),
            handle(from, "out"),
            handle(to, "in"),
            handle(to, "p"),
        ];
        Self {
            length: length_of(&curve),
            curve,
        }
    }

    fn start_direction(&self) -> Vector {
        let [start, others @ ..] = self.curve;
        others
            .map(|point| subtract(point, start))
            .into_iter()
            .find(|v| norm(*v) > 0.0)
            .map_or([0.0; 2], unit)
    }

    fn end_direction(&self) -> Vector {
        let [others @ .., end] = self.curve;
        others
            .map(|point| subtract(end, point))
            .into_iter()
            .rfind(|v| norm(*v) > 0.0)
            .map_or([0.0; 2], unit)
    }
}

/// Simpson's rule over the speed of the cubic curve.
fn length_of(curve: &[Vector; 4]) -> f64 {
    const STEPS: usize = 400;
    let speed = |step: usize| {
        let t = step as f64 / STEPS as f64;
        let u = 1.0 - t;
        norm([0, 1].map(|axis| {
            let leg = |i: usize| curve[i + 1][axis] - curve[i][axis];
            3.0 * (u * u * leg(0) + 2.0 * u * t * leg(1) + t * t * leg(2))
        }))
    };
    let inner: f64 = (1..STEPS)
        .map(|step| speed(step) * if step % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    (speed(0) + inner + speed(STEPS)) / (3 * STEPS) as f64
}

fn vector(value: &Value) -> Option<Vector> {
    Some([value[0].as_f64()?, value[1].as_f64()?])
}

fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1]]
}

fn norm(v: Vector) -> f64 {
    v[0].hypot(v[1])
}

fn unit(v: Vector) -> Vector {
    let length = norm(v);
    if length > 0.0 {
        v.map(|axis| axis / length)
    } else {
        v
    }
}
