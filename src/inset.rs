use std::f64::consts::FRAC_PI_6;

use crate::geometry::{Point, Rect, Ring};

const LONGEST_STEP_PART: f64 = 1. / 200.;
const ARC_STEP: f64 = FRAC_PI_6 / 3.;
const TOLERANCE: f64 = 0.98;
const INSIDE_PART: f64 = 0.04;
const INSIDE_TOLERANCE: f64 = 0.039;
const SHORTEST_LINE_PART: f64 = 0.25;
const END_ROUNDS: i32 = 16;

/// A point on a line. `part` tells how far around the outline it is. 1 is a full turn.
#[derive(Debug, Clone, Copy)]
pub struct Trace {
    pub point: Point,
    pub part: f64,
}

/// A point of a line, and the point of the outline that it was moved from. A point at a sharp
/// corner never fits: the line ends before it.
#[derive(Clone, Copy)]
struct Moved {
    trace: Trace,
    from: Point,
    fits_never: bool,
}

struct Outline {
    ring: Ring,
    distances: Vec<f64>,
}

/// Returns the lines that lie `gap` inside the outline. No part of them is nearer to the outline.
/// A closed line ends at the point where it starts. The covered area is on the right side of each
/// ring of the outline.
pub fn inset(outline: &[Ring], gap: f64) -> Vec<Vec<Trace>> {
    let outlines: Vec<Outline> = outline.iter().filter_map(Outline::new).collect();
    let is_near = |point: Point, limit: f64| {
        outlines
            .iter()
            .any(|outline| outline.is_near(point, gap * limit))
    };
    let fits = |moved: &Moved| {
        let just_inside = moved.from.lerp(moved.trace.point, INSIDE_PART);
        !is_near(moved.trace.point, TOLERANCE) && !is_near(just_inside, INSIDE_TOLERANCE)
    };
    outlines
        .iter()
        .filter(|outline| outline.has_room(gap))
        .flat_map(|outline| lines(&outline.moved(gap), &fits))
        .filter(|line| length(line) > gap * SHORTEST_LINE_PART)
        .collect()
}

fn length(line: &[Trace]) -> f64 {
    line.windows(2)
        .map(|pair| pair[0].point.distance(pair[1].point))
        .sum()
}

/// Returns the parts of the closed line through the points where the points fit.
fn lines(moved: &[Moved], fits: &impl Fn(&Moved) -> bool) -> Vec<Vec<Trace>> {
    let fitting: Vec<bool> = moved
        .iter()
        .map(|moved| !moved.fits_never && fits(moved))
        .collect();
    let count = moved.len();
    let at = |index: usize| {
        let mut moved = moved[index % count];
        moved.trace.part += (index / count) as f64;
        moved
    };
    let Some(start) = fitting.iter().position(|fitting| !fitting) else {
        return vec![(0..=count).map(|index| at(index).trace).collect()];
    };
    let mut lines = Vec::new();
    let mut line = Vec::new();
    for index in start..start + count {
        let (here, next) = (fitting[index % count], fitting[(index + 1) % count]);
        if here {
            line.push(at(index).trace);
        }
        if here && !next {
            line.push(last_fitting(at(index), at(index + 1), fits));
            lines.push(std::mem::take(&mut line));
        } else if next && !here {
            line.push(last_fitting(at(index + 1), at(index), fits));
        }
    }
    lines
}

/// Returns the last point that fits on the way from `inside`, which fits, to `outside`.
fn last_fitting(inside: Moved, outside: Moved, fits: &impl Fn(&Moved) -> bool) -> Trace {
    let between = |way: f64| Moved {
        trace: Trace {
            point: inside.trace.point.lerp(outside.trace.point, way),
            part: inside.trace.part + (outside.trace.part - inside.trace.part) * way,
        },
        from: inside.from.lerp(outside.from, way),
        fits_never: false,
    };
    let (mut low, mut high) = (0., 1.);
    for _ in 0..END_ROUNDS {
        let middle = (low + high) / 2.;
        if fits(&between(middle)) {
            low = middle;
        } else {
            high = middle;
        }
    }
    between(low).trace
}

impl Outline {
    /// Returns the outline with its long segments cut into short ones, or `None` for a ring without
    /// a length.
    fn new(ring: &Ring) -> Option<Self> {
        let longest = ring.distances()[ring.points().len()] * LONGEST_STEP_PART;
        let mut points = Vec::new();
        for (index, from) in ring.points().iter().enumerate() {
            let to = ring.next(index);
            let distance = from.distance(to);
            if distance <= longest * 1e-6 {
                continue;
            }
            let steps = (distance / longest).ceil() as i32;
            points.extend((0..steps).map(|step| from.lerp(to, f64::from(step) / f64::from(steps))));
        }
        if points.len() < 3 {
            return None;
        }
        let ring = Ring(points);
        let distances = ring.distances();
        Some(Self { ring, distances })
    }

    /// Returns whether a line can lie `gap` inside the ring. A ring around a hole always has room,
    /// because its line lies around it.
    fn has_room(&self, gap: f64) -> bool {
        let points = self.ring.points();
        let area: f64 = (0..points.len())
            .map(|index| points[index].cross(self.ring.next(index)))
            .sum();
        area <= 0. || Rect::around(points).short_side() > 2. * gap * TOLERANCE
    }

    /// Returns the outline with each segment moved `gap` to its inner side. It crosses itself where
    /// there is no room.
    fn moved(&self, gap: f64) -> Vec<Moved> {
        let points = self.ring.points();
        let count = points.len();
        let whole = self.distances[count];
        let mut traces = Vec::with_capacity(count);
        for (index, point) in points.iter().enumerate() {
            let before = (*point - points[(index + count - 1) % count]).unit();
            let after = (self.ring.next(index) - *point).unit();
            let turn = before.cross(after).atan2(before.dot(after));
            let mut push = |offset: Point, fits_never: bool| {
                traces.push(Moved {
                    trace: Trace {
                        point: *point + offset * gap,
                        part: self.distances[index] / whole,
                    },
                    from: *point,
                    fits_never,
                });
            };
            if turn.abs() <= FRAC_PI_6 {
                push(
                    (before + after).turned().unit() * (1. / (turn / 2.).cos()),
                    false,
                );
            } else if turn > 0. {
                push(before.turned(), true);
                push(after.turned(), true);
            } else {
                let steps = (turn.abs() / ARC_STEP).ceil() as i32;
                let normal = before.turned();
                for step in 0..=steps {
                    let angle = turn * f64::from(step) / f64::from(steps);
                    push(normal * angle.cos() + normal.turned() * angle.sin(), false);
                }
            }
        }
        traces
    }

    /// Returns whether the outline comes nearer to the point than `limit`. It skips the points that
    /// cannot be near, because the way along the outline is never shorter than the straight way.
    fn is_near(&self, point: Point, limit: f64) -> bool {
        let points = self.ring.points();
        let mut index = 0;
        while index < points.len() {
            let from = points[index];
            let to_point = point - from;
            let distance = to_point.length();
            if distance < limit {
                return true;
            }
            let step = self.ring.next(index) - from;
            let part = (to_point.dot(step) / step.dot(step)).clamp(0., 1.);
            if (to_point - step * part).length() < limit {
                return true;
            }
            let safe = self.distances[index] + distance - limit;
            index += 1;
            index += self.distances[index + 1..].partition_point(|passed| *passed <= safe);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Kind};
    use crate::union::union;

    fn body(kind: Kind, left: f64) -> Ring {
        Body {
            rect: Rect {
                left,
                top: 0.,
                right: left + 200.,
                bottom: 100.,
            },
            kind,
        }
        .plain()
    }

    fn nearest(outline: &[Ring], point: Point) -> f64 {
        outline
            .iter()
            .flat_map(|ring| {
                let distances = ring.distances();
                let whole = distances[distances.len() - 1];
                (0..5000)
                    .map(move |step| ring.point_at(&distances, whole * f64::from(step) / 5000.))
            })
            .map(|other| other.distance(point))
            .fold(f64::INFINITY, f64::min)
    }

    // 1つの輪の内側の線は、どこでも間隔の分だけ輪から離れた、閉じた1本の線である。
    #[test]
    fn line_inside_a_ring_is_closed_and_keeps_its_gap() {
        for kind in [Kind::Ellipse, Kind::RoundedRectangle { radius: 16. }] {
            let outline = [body(kind, 0.)];
            let lines = inset(&outline, 6.);

            assert_eq!(lines.len(), 1);
            assert!(
                lines[0][0]
                    .point
                    .distance(lines[0][lines[0].len() - 1].point)
                    < 1e-9
            );
            for trace in &lines[0] {
                assert!((nearest(&outline, trace.point) - 6.).abs() < 0.2);
            }
        }
    }

    // 浅く重なった2つの本体でも、内側の線は重なりを横切らず、ひと続きの輪郭に沿って間隔を保つ。
    #[test]
    fn line_inside_two_bodies_does_not_cross_their_overlap() {
        for left in [60., 120., 190.] {
            let outline = union(&[&body(Kind::Ellipse, 0.), &body(Kind::Ellipse, left + 0.001)]);
            let lines = inset(&outline, 6.);

            assert_eq!(outline.len(), 1);
            assert!(!lines.is_empty());
            let middle = Point::new(100. + left / 2., 50.);
            for trace in lines.iter().flatten() {
                assert!((nearest(&outline, trace.point) - 6.).abs() < 0.2);
                assert!(trace.point.distance(middle) > 9.);
            }
        }
    }

    // 間隔に見合う広さがないとき、内側の線はない。
    #[test]
    fn no_line_inside_when_there_is_no_room() {
        assert!(inset(&[body(Kind::Ellipse, 0.)], 60.).is_empty());
    }

    // 長くて細いとげの中には、内側の線は入らない。
    #[test]
    fn line_does_not_go_into_a_thin_spike() {
        let spike = Ring(vec![
            Point::new(0., 0.),
            Point::new(100., 0.),
            Point::new(100., 49.),
            Point::new(1000., 50.),
            Point::new(100., 51.),
            Point::new(100., 100.),
            Point::new(0., 100.),
        ]);
        let lines = inset(&[spike], 6.);

        assert!(!lines.is_empty());
        assert!(lines.iter().flatten().all(|trace| trace.point.x < 95.));
    }
}
