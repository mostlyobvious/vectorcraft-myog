use crate::seam::{Curve, MM, Seam, Segment, Vector, cross, dot, line, norm, scale, subtract};

/// A pattern piece: its seam line, and the cutting line one allowance outside it. An open seam line
/// leaves out the piece's opening, which is cut without an allowance.
pub struct Piece {
    seam: Seam,
    outward: f64,
    outline: Vec<(Segment, f64)>,
    corners: Vec<Corner>,
}

/// Where two segments meet: how far along each of them the cutting lines cross, and where.
struct Corner {
    before: f64,
    after: f64,
    cut: Option<Vector>,
}

pub type Mark = [Vector; 2];

impl Piece {
    pub fn new(seam: Seam, allowance: f64) -> Self {
        let outward = if seam.clockwise() {
            -allowance
        } else {
            allowance
        };
        let mut outline: Vec<_> = seam.segments.iter().map(|s| (s.clone(), outward)).collect();
        outline.extend(seam.opening().map(|opening| (opening, 0.0)));
        let corners = (0..outline.len())
            .map(|i| Corner::between(&outline[before(i, outline.len())], &outline[i], allowance))
            .collect();
        Self {
            seam,
            outward,
            outline,
            corners,
        }
    }

    /// None for a closed seam line: VectorCraft's own offset also copes with tight inward curves,
    /// where this line would cross itself, but it can't leave a side out.
    pub fn cutting_line(&self) -> Option<Vec<Curve>> {
        if self.seam.closed {
            return None;
        }
        let count = self.outline.len();
        let mut curves = Vec::new();
        for (i, (segment, distance)) in self.outline.iter().enumerate() {
            let [arriving, leaving] = [&self.corners[i], &self.corners[(i + 1) % count]];
            if arriving.cut.is_none() {
                let (previous, previous_distance) = &self.outline[before(i, count)];
                let end = previous.beside(arriving.before, *previous_distance);
                curves.push(line(end, segment.beside(arriving.after, *distance)));
            }
            curves.extend(segment.offset(*distance, arriving.after, leaving.before));
        }
        Some(curves)
    }

    /// A tip too narrow for the cutting lines to meet. Offset Path would cut it off at the seam line.
    pub fn has_narrow_tip(&self) -> bool {
        let past_the_seam = |corner: &Corner| corner.cut.is_none() && corner.before > 1.0;
        self.corners.iter().any(past_the_seam)
    }

    /// Marks at the points to line up when sewing. Square corners between straight segments line up
    /// by themselves.
    pub fn marks_at_corners(&self) -> Vec<Mark> {
        let count = self.seam.segments.len();
        let first = if self.seam.closed { 0 } else { 1 };
        (first..count)
            .flat_map(|i| self.marks_at_corner(i))
            .collect()
    }

    /// Marks where a segment of another piece ends partway along one of this piece's.
    pub fn marks_where_others_end<'a>(&self, others: impl Iterator<Item = &'a Self>) -> Vec<Mark> {
        let mut ends: Vec<(usize, f64)> = Vec::new();
        for (segment, length) in others.flat_map(|other| ends_along(&self.seam, &other.seam)) {
            if !ends
                .iter()
                .any(|end| end.0 == segment && same(end.1, length))
            {
                ends.push((segment, length));
            }
        }
        ends.into_iter()
            .map(|(segment, length)| {
                let segment = &self.seam.segments[segment];
                let position = segment.position_after(length);
                [0.0, self.outward].map(|distance| segment.beside(position, distance))
            })
            .collect()
    }

    fn marks_at_corner(&self, index: usize) -> Vec<Mark> {
        const SHARP: f64 = 45.0;
        let segments = &self.seam.segments;
        let before = &segments[before(index, segments.len())];
        let after = &segments[index];
        let [arriving, leaving] = [before.end_direction(), after.start_direction()];
        let turn = cross(arriving, leaving)
            .atan2(dot(arriving, leaving))
            .to_degrees();
        if before.is_straight() && after.is_straight() && (turn.abs() - 90.0).abs() < 1.0 {
            return Vec::new();
        }
        let point = after.start();
        let outside_turn = if self.seam.clockwise() { turn } else { -turn };
        let cut = self.corners[index].cut;
        if outside_turn <= SHARP {
            return vec![[
                point,
                cut.unwrap_or_else(|| after.beside(0.0, self.outward)),
            ]];
        }
        // One mark carries on from the straight segment, the other is square to it. A tip too narrow
        // for the cutting lines to meet is cut straight across, so nothing carries on there.
        let (segment, other, end) = if before.is_straight() || !after.is_straight() {
            (before, after, 1.0)
        } else {
            (after, before, 0.0)
        };
        let carried_on = |position| segment.beside(position, 0.0);
        let cutting_line = |position| other.beside(position, self.outward);
        let along = cut
            .and_then(|_| crossing([end, 1.0 - end], carried_on, cutting_line))
            .map(|[position, _]| [point, carried_on(position)]);
        along
            .into_iter()
            .chain([[point, segment.beside(end, self.outward)]])
            .collect()
    }
}

impl Corner {
    fn between(
        (before, before_distance): &(Segment, f64),
        (after, after_distance): &(Segment, f64),
        allowance: f64,
    ) -> Self {
        const MITER_LIMIT: f64 = 4.0;
        let first = |position| before.beside(position, *before_distance);
        let second = |position| after.beside(position, *after_distance);
        let ends = [1.0, 0.0];
        // Where the seam is all but smooth, the crossing would add a second point next to the ends.
        let already_meet = norm(subtract(second(0.0), first(1.0))) < 0.01 * MM;
        already_meet
            .then_some(ends)
            .or_else(|| crossing(ends, first, second))
            .map(|[s, t]| (s, t, first(s)))
            .filter(|(.., cut)| norm(subtract(*cut, after.start())) <= MITER_LIMIT * allowance)
            .map_or_else(
                || {
                    let turn = cross(before.end_direction(), after.start_direction());
                    let outside = turn.signum() != before_distance.signum();
                    let tip = outside && before_distance == after_distance;
                    let past_the_tip = if tip { allowance } else { 0.0 };
                    Self {
                        before: 1.0 + past_the_tip / before.length,
                        after: -past_the_tip / after.length,
                        cut: None,
                    }
                },
                |(before, after, cut)| Self {
                    before,
                    after,
                    cut: Some(cut),
                },
            )
    }
}

fn before(index: usize, count: usize) -> usize {
    (index + count - 1) % count
}

/// Newton's method for the place where two lines cross.
fn crossing(
    [mut s, mut t]: [f64; 2],
    first: impl Fn(f64) -> Vector,
    second: impl Fn(f64) -> Vector,
) -> Option<[f64; 2]> {
    const STEP: f64 = 1e-5;
    for _ in 0..12 {
        let [a, b] = [first(s), second(t)];
        let gap = subtract(b, a);
        if norm(gap) < 1e-6 {
            return Some([s, t]);
        }
        let along = scale(subtract(first(s + STEP), a), 1.0 / STEP);
        let across = scale(subtract(second(t + STEP), b), 1.0 / STEP);
        let area = cross(along, across);
        s += cross(gap, across) / area;
        t += cross(gap, along) / area;
    }
    None
}

/// Two pieces are sewn together where two or more segments in a row have the same lengths. Returns
/// the segments of `mine` that run on past the end of the matching one, and the length at that end.
fn ends_along(mine: &Seam, theirs: &Seam) -> Vec<(usize, f64)> {
    let lengths = |seam: &Seam| -> Vec<f64> { seam.segments.iter().map(|s| s.length).collect() };
    let my_lengths = lengths(mine);
    let mut their_lengths = lengths(theirs);
    let mut ends = Vec::new();
    for _ in 0..2 {
        ends.extend(longer_neighbours(
            (&my_lengths, mine.closed),
            (&their_lengths, theirs.closed),
        ));
        their_lengths.reverse();
    }
    ends
}

fn longer_neighbours(mine: (&[f64], bool), theirs: (&[f64], bool)) -> Vec<(usize, f64)> {
    let at = |(lengths, closed): (&[f64], bool), index: isize| {
        if closed {
            Some(lengths[index.rem_euclid(lengths.len() as isize) as usize])
        } else {
            lengths.get(usize::try_from(index).ok()?).copied()
        }
    };
    let pair = |i: isize, j: isize| Some((at(mine, i)?, at(theirs, j)?));
    let matches = |i, j| pair(i, j).is_some_and(|(a, b)| same(a, b));
    let count = mine.0.len() as isize;
    let mut found = Vec::new();
    for i in 0..count {
        for j in 0..theirs.0.len() as isize {
            let run = (0..count)
                .find(|run| !matches(i + run, j + run))
                .unwrap_or(count);
            if run < 2 {
                continue;
            }
            let runs_on = |(a, b): &(f64, f64)| a > b && !same(*a, *b);
            if let Some((a, b)) = pair(i - 1, j - 1).filter(runs_on) {
                found.push(((i - 1).rem_euclid(count) as usize, a - b));
            }
            if let Some((_, b)) = pair(i + run, j + run).filter(runs_on) {
                found.push(((i + run).rem_euclid(count) as usize, b));
            }
        }
    }
    found
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= MM
}
