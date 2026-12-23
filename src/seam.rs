use serde_json::Value;

pub const MM: f64 = 72.0 / 25.4;

pub type Vector = [f64; 2];
pub type Curve = [Vector; 4];

pub struct Seam {
    pub closed: bool,
    pub segments: Vec<Segment>,
}

#[derive(Clone)]
pub struct Segment {
    pub length: f64,
    pub(crate) curve: Curve,
}

pub struct SeamPoint {
    pub position: Vector,
    pub inward: Vector,
}

impl Seam {
    pub fn from_object(object: &Value) -> Option<Self> {
        Self::from_path(object, 0.01 * MM)
    }

    pub fn from_path(object: &Value, min_length: f64) -> Option<Self> {
        let [path] = object["path"]["subpaths"].as_array()?.as_slice() else {
            return None;
        };
        let closed = path["closed"] == true;
        let anchors = path["anchors"].as_array().map_or(&[][..], Vec::as_slice);
        let segments = anchors
            .iter()
            .zip(anchors.iter().cycle().skip(1))
            .take(anchors.len().saturating_sub(if closed { 0 } else { 1 }))
            .map(|(from, to)| Segment::between(from, to))
            .filter(|segment| segment.length > min_length)
            .collect();
        Some(Self { closed, segments })
    }

    pub fn opening(&self) -> Option<Segment> {
        let [first, .., last] = self.segments.as_slice() else {
            return None;
        };
        (!self.closed).then(|| Segment::line(last.end(), first.start()))
    }

    pub fn length(&self) -> f64 {
        self.segments.iter().map(|segment| segment.length).sum()
    }

    pub fn points(&self) -> Vec<SeamPoint> {
        let clockwise = self.clockwise();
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
            let [x, y] = unit(add(arriving, leaving));
            SeamPoint {
                position,
                inward: if clockwise { [-y, x] } else { [y, -x] },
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

    pub fn clockwise(&self) -> bool {
        let points = self.segments.iter().flat_map(|segment| segment.curve);
        let doubled_area: f64 = points
            .clone()
            .zip(points.cycle().skip(1))
            .map(|(a, b)| cross(a, b))
            .sum();
        doubled_area > 0.0
    }
}

impl Segment {
    fn between(from: &Value, to: &Value) -> Self {
        let curve = curve_between(from, to);
        Self {
            length: length_until(&curve, 1.0),
            curve,
        }
    }

    pub fn line(from: Vector, to: Vector) -> Self {
        Self {
            length: norm(subtract(to, from)),
            curve: line(from, to),
        }
    }

    pub fn start(&self) -> Vector {
        self.curve[0]
    }

    pub fn end(&self) -> Vector {
        self.curve[3]
    }

    pub fn is_straight(&self) -> bool {
        is_straight(&self.curve)
    }

    /// Where the segment is after the given length, from 0 to 1.
    pub fn position_after(&self, length: f64) -> f64 {
        let mut position = length / self.length;
        if !self.is_straight() {
            // At a missing handle, distance grows quadratically from the endpoint.
            if self.curve[0] == self.curve[1] {
                position = position.sqrt();
            } else if self.curve[2] == self.curve[3] {
                position = 1.0 - (1.0 - position).sqrt();
            }
            for _ in 0..4 {
                let error = length_until(&self.curve, position) - length;
                position -= error / norm(velocity(&self.curve, position));
            }
        }
        position
    }

    /// A point beside the segment, on its left when drawn with y pointing up and the distance is
    /// positive. Past either end the segment continues straight on.
    pub fn beside(&self, position: f64, distance: f64) -> Vector {
        let on_segment = if self.is_straight() {
            0.0
        } else {
            position.clamp(0.0, 1.0)
        };
        let direction = self.direction(on_segment);
        let along = scale(direction, (position - on_segment) * self.length);
        let aside = [-direction[1] * distance, direction[0] * distance];
        add(add(point_at(&self.curve, on_segment), along), aside)
    }

    pub fn offset(&self, distance: f64, from: f64, to: f64) -> Vec<Curve> {
        const PIECES: usize = 6;
        let beside = |position| self.beside(position, distance);
        if self.is_straight() {
            return vec![line(beside(from), beside(to))];
        }
        let (first, last) = (from.max(0.0), to.min(1.0));
        let step = (last - first) / PIECES as f64;
        let knots: Vec<_> = (0..=PIECES)
            .map(|i| {
                let position = first + i as f64 * step;
                let nudge = if i == PIECES { -step } else { step } / 100.0;
                let point = beside(position);
                let moved = subtract(beside(position + nudge), point);
                (point, scale(moved, step / nudge / 3.0))
            })
            .collect();
        let mut curves = Vec::new();
        if from < 0.0 {
            curves.push(line(beside(from), knots[0].0));
        }
        curves.extend(knots.windows(2).map(|pair| {
            let [(a, handle_a), (b, handle_b)] = [pair[0], pair[1]];
            [a, add(a, handle_a), subtract(b, handle_b), b]
        }));
        if to > 1.0 {
            curves.push(line(knots[PIECES].0, beside(to)));
        }
        curves
    }

    fn direction(&self, position: f64) -> Vector {
        if position == 0.0 {
            self.start_direction()
        } else if position == 1.0 {
            self.end_direction()
        } else {
            unit(velocity(&self.curve, position))
        }
    }

    pub fn start_direction(&self) -> Vector {
        let [start, others @ ..] = self.curve;
        others
            .map(|point| subtract(point, start))
            .into_iter()
            .find(|v| norm(*v) > 0.0)
            .map_or([0.0; 2], unit)
    }

    pub fn end_direction(&self) -> Vector {
        let [others @ .., end] = self.curve;
        others
            .map(|point| subtract(end, point))
            .into_iter()
            .rfind(|v| norm(*v) > 0.0)
            .map_or([0.0; 2], unit)
    }
}

pub fn lies_inside(outline: &[Vector], other: &[Vector]) -> bool {
    outline.iter().all(|point| surrounds(other, *point))
}

pub fn outline(object: &Value) -> Vec<Vector> {
    const STEPS: usize = 8;
    let anchors: Vec<_> = object["path"]["subpaths"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|path| path["anchors"].as_array())
        .flatten()
        .collect();
    anchors
        .iter()
        .zip(anchors.iter().cycle().skip(1))
        .flat_map(|(from, to)| {
            let curve = curve_between(from, to);
            (0..STEPS).map(move |step| point_at(&curve, step as f64 / STEPS as f64))
        })
        .collect()
}

/// A point is inside when a line from it to the right crosses the outline an odd number of times.
fn surrounds(outline: &[Vector], [x, y]: Vector) -> bool {
    let crossed = outline
        .iter()
        .zip(outline.iter().cycle().skip(1))
        .filter(|(a, b)| {
            (a[1] > y) != (b[1] > y) && x < a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
        });
    crossed.count() % 2 == 1
}

fn curve_between(from: &Value, to: &Value) -> Curve {
    let handle = |anchor: &Value, name: &str| {
        vector(&anchor[name])
            .or(vector(&anchor["p"]))
            .unwrap_or_default()
    };
    [
        handle(from, "p"),
        handle(from, "out"),
        handle(to, "in"),
        handle(to, "p"),
    ]
}

pub fn line(from: Vector, to: Vector) -> Curve {
    [from, from, to, to]
}

pub fn is_straight(curve: &Curve) -> bool {
    curve[0] == curve[1] && curve[2] == curve[3]
}

/// Simpson's rule over the speed of the cubic curve.
fn length_until(curve: &Curve, end: f64) -> f64 {
    const STEPS: usize = 400;
    let speed = |step: usize| norm(velocity(curve, end * step as f64 / STEPS as f64));
    let inner: f64 = (1..STEPS)
        .map(|step| speed(step) * if step % 2 == 1 { 4.0 } else { 2.0 })
        .sum();
    (speed(0) + inner + speed(STEPS)) * end / (3 * STEPS) as f64
}

fn velocity(curve: &Curve, t: f64) -> Vector {
    let u = 1.0 - t;
    [0, 1].map(|axis| {
        let leg = |i: usize| curve[i + 1][axis] - curve[i][axis];
        3.0 * (u * u * leg(0) + 2.0 * u * t * leg(1) + t * t * leg(2))
    })
}

fn point_at(curve: &Curve, t: f64) -> Vector {
    let u = 1.0 - t;
    let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    [0, 1].map(|axis| (0..4).map(|i| weights[i] * curve[i][axis]).sum())
}

fn vector(value: &Value) -> Option<Vector> {
    Some([value[0].as_f64()?, value[1].as_f64()?])
}

pub fn add(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn scale(v: Vector, factor: f64) -> Vector {
    v.map(|axis| axis * factor)
}

pub fn cross(a: Vector, b: Vector) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn norm(v: Vector) -> f64 {
    // `hypot` is a large function here, and each run has a limited number of instructions.
    dot(v, v).sqrt()
}

fn unit(v: Vector) -> Vector {
    let length = norm(v);
    if length > 0.0 {
        v.map(|axis| axis / length)
    } else {
        v
    }
}
