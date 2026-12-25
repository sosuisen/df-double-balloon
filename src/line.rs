use std::f64::consts::TAU;

use crate::geometry::{Point, Ring, push_number, push_point};
use crate::inset::Trace;
use crate::noise::Noise;
use crate::random::Random;

const THINNEST: f64 = 0.2;
const RANGE_SAMPLES: i32 = 360;
const DASH_PERIOD: f64 = 5.;
const DASH_PART: f64 = 0.6;
const DOT_PERIOD: f64 = 2.;
/// The most dashes or dots of all the rings of a picture together.
pub const MOST_MARKS: f64 = 2000.;

/// The width of a line at each part of its way around.
pub struct Width {
    widest: f64,
    wobble: f64,
    noise: Noise,
    lowest: f64,
    highest: f64,
}

impl Width {
    /// Returns a width that is never above `widest`. `wobble` is from 0 to 1.
    pub fn new(widest: f64, wobble: f64, random: &mut Random) -> Self {
        let noise = Noise::new([3., 4., 5., 7., 9.], random);
        let values = (0..RANGE_SAMPLES)
            .map(|sample| noise.value(TAU * f64::from(sample) / f64::from(RANGE_SAMPLES)));
        let (lowest, highest) = values.fold((1., -1.), |(lowest, highest), value| {
            (value.min(lowest), value.max(highest))
        });
        Self {
            widest,
            wobble,
            noise,
            lowest,
            highest,
        }
    }

    /// Returns the width at `part` of the way around, from 0 to 1.
    fn at(&self, part: f64) -> f64 {
        let thinning = (self.noise.value(TAU * part) - self.lowest) / (self.highest - self.lowest);
        self.widest * (1. - self.wobble * (1. - THINNEST) * thinning.clamp(0., 1.))
    }
}

/// A line along a ring. Its width can change on the way.
pub struct Line<'a> {
    ring: &'a Ring,
    width: &'a Width,
    distances: Vec<f64>,
    most_marks: f64,
}

/// A point on a line and the width of the line there.
#[derive(Clone, Copy)]
struct Mark {
    point: Point,
    width: f64,
}

impl<'a> Line<'a> {
    /// Returns a line whose middle is the ring. It never has more than `most_marks` dashes or dots,
    /// but always at least one.
    pub fn new(ring: &'a Ring, width: &'a Width, most_marks: f64) -> Self {
        Self {
            ring,
            width,
            distances: ring.distances(),
            most_marks,
        }
    }

    /// Returns the path data of the whole line.
    pub fn solid(&self) -> String {
        let marks: Vec<Mark> = self
            .distances
            .iter()
            .map(|distance| self.mark(*distance))
            .collect();
        solid(&marks[..])
    }

    /// Returns the path data of dashes along the line.
    pub fn dashes(&self) -> String {
        let (count, period) = fit(
            self.length(),
            self.width.widest * DASH_PERIOD,
            self.most_marks,
        );
        let mut path = String::new();
        for index in 0..count {
            let start = period * f64::from(index);
            let end = start + period * DASH_PART;
            let first = self.distances.partition_point(|passed| *passed <= start);
            let last = self.distances.partition_point(|passed| *passed < end);
            let inside = self.distances[first..last]
                .iter()
                .map(|distance| self.mark(*distance));
            let marks: Vec<Mark> = std::iter::once(self.mark(start))
                .chain(inside)
                .chain(std::iter::once(self.mark(end)))
                .collect();
            for pair in marks.windows(2) {
                piece(&mut path, pair[0], pair[1]);
            }
            for mark in &marks[1..marks.len() - 1] {
                dot(&mut path, *mark);
            }
        }
        path
    }

    /// Returns the path data of dots along the line.
    pub fn dots(&self) -> String {
        let (count, period) = fit(
            self.length(),
            self.width.widest * DOT_PERIOD,
            self.most_marks,
        );
        let mut path = String::new();
        for index in 0..count {
            dot(&mut path, self.mark(period * f64::from(index)));
        }
        path
    }

    fn length(&self) -> f64 {
        self.distances[self.distances.len() - 1]
    }

    fn mark(&self, distance: f64) -> Mark {
        let length = self.length().max(1e-12);
        Mark {
            point: self.ring.point_at(&self.distances, distance),
            width: self.width.at(distance / length),
        }
    }
}

/// Returns the path data of an open line along the trace.
pub fn open(trace: &[Trace], width: &Width) -> String {
    let marks: Vec<Mark> = trace
        .iter()
        .map(|step| Mark {
            point: step.point,
            width: width.at(step.part),
        })
        .collect();
    let mut path = solid(&marks);
    if let Some(last) = marks.last() {
        dot(&mut path, *last);
    }
    path
}

fn solid(marks: &[Mark]) -> String {
    let mut path = String::new();
    for pair in marks.windows(2) {
        piece(&mut path, pair[0], pair[1]);
        dot(&mut path, pair[0]);
    }
    path
}

/// Adds a piece of the line between two marks. It goes clockwise on the screen, as a dot does,
/// so that the pieces and the dots fill together.
fn piece(path: &mut String, from: Mark, to: Mark) {
    let side = (to.point - from.point).turned().unit();
    if side == Point::new(0., 0.) {
        return;
    }
    let corners = [
        from.point - side * (from.width / 2.),
        to.point - side * (to.width / 2.),
        to.point + side * (to.width / 2.),
        from.point + side * (from.width / 2.),
    ];
    for (index, corner) in corners.iter().enumerate() {
        push_point(path, if index == 0 { 'M' } else { 'L' }, *corner);
    }
    path.push('Z');
}

/// Adds a round dot at the mark, with the width of the line there.
fn dot(path: &mut String, mark: Mark) {
    let radius = mark.width / 2.;
    push_point(path, 'M', Point::new(mark.point.x - radius, mark.point.y));
    for across in [mark.width, -mark.width] {
        push_point(path, 'a', Point::new(radius, radius));
        path.push_str(" 0 1 1 ");
        push_number(path, across);
        path.push_str(" 0");
    }
    path.push('Z');
}

/// Returns how many periods near `wanted` fit into `length`, and the exact period.
/// There are never more than `most` periods, but at least one.
fn fit(length: f64, wanted: f64, most: f64) -> (i32, f64) {
    let count = (length / wanted).round().min(most.floor()).max(1.);
    (count as i32, length / count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Body, Kind};
    use crate::geometry::Rect;

    fn circle(diameter: f64) -> Ring {
        Body {
            rect: Rect {
                left: 0.,
                top: 0.,
                right: diameter,
                bottom: diameter,
            },
            kind: Kind::Ellipse,
        }
        .plain()
    }

    fn widths(wobble: f64, seed: u32) -> Vec<f64> {
        let width = Width::new(10., wobble, &mut Random::new(seed));
        (0..3600)
            .map(|index| width.at(f64::from(index) / 3600.))
            .collect()
    }

    fn even(widest: f64) -> Width {
        Width::new(widest, 0., &mut Random::new(1))
    }

    fn signed_areas(path: &str) -> Vec<f64> {
        path.split('M')
            .filter(|piece| !piece.is_empty() && !piece.contains('a'))
            .map(|piece| {
                let numbers: Vec<f64> = piece
                    .split(['L', 'Z', ' '])
                    .filter(|text| !text.is_empty())
                    .map(|text| text.parse().unwrap())
                    .collect();
                let corners: Vec<Point> = numbers
                    .chunks(2)
                    .map(|pair| Point::new(pair[0], pair[1]))
                    .collect();
                (0..corners.len())
                    .map(|index| corners[index].cross(corners[(index + 1) % corners.len()]))
                    .sum::<f64>()
            })
            .collect()
    }

    // 太さのゆらぎが0のとき、太さはどこでも指定した値である。
    #[test]
    fn width_without_wobble_is_the_same_everywhere() {
        assert!(widths(0., 1).iter().all(|width| *width == 10.));
    }

    // 太さのゆらぎが最大のとき、太さは指定した値からその2割まで変わる。
    #[test]
    fn width_with_full_wobble_goes_from_the_given_value_to_a_fifth_of_it() {
        for seed in 0..100 {
            let widths = widths(1., seed);
            let thinnest = widths.iter().copied().fold(f64::INFINITY, f64::min);
            let widest = widths.iter().copied().fold(0., f64::max);

            assert!((thinnest - 2.).abs() < 0.01);
            assert!((widest - 10.).abs() < 0.01);
        }
    }

    // 線の部品は、点と同じく、画面の上で時計回りに進む。逆回りの部品はない。
    #[test]
    fn pieces_of_a_line_all_go_clockwise_like_the_dots() {
        let ring = circle(100.);
        let width = even(4.);
        let line = Line::new(&ring, &width, MOST_MARKS);

        for path in [line.solid(), line.dashes()] {
            let areas = signed_areas(&path);
            assert!(!areas.is_empty());
            assert!(areas.iter().all(|area| *area >= 0.));
            assert!(areas.iter().any(|area| *area > 0.));
            assert!(path.contains("0 1 1"));
        }
    }

    // 通常の線は、輪の点ごとに1つの部品と1つの点でできている。
    #[test]
    fn solid_line_has_a_piece_and_a_dot_for_each_point() {
        let ring = circle(100.);

        let width = even(2.);
        let line = Line::new(&ring, &width, MOST_MARKS);

        assert_eq!(line.solid().matches('M').count(), 720);
    }

    // 破線と点線は、輪の長さを太さの5倍と2倍の周期で割った数になる。
    #[test]
    fn dashes_and_dots_fit_around_the_ring() {
        let ring = circle(100.);
        let dots = |widest| {
            Line::new(&ring, &even(widest), MOST_MARKS)
                .dots()
                .matches('M')
                .count()
        };
        let length = Line::new(&ring, &even(2.), MOST_MARKS).length();

        assert_eq!(dots(2.), 79);
        assert_eq!(dots(40.), 4);
        assert_eq!(fit(length, 2. * DASH_PERIOD, MOST_MARKS).0, 31);
        assert_eq!(fit(length, 40. * DASH_PERIOD, MOST_MARKS).0, 2);
    }

    // 大きな輪の細い線でも、破線と点線の数は2000までである。
    #[test]
    fn dashes_and_dots_stop_at_the_limit_on_a_large_ring() {
        let ring = circle(16384.);
        let width = even(0.5);
        let line = Line::new(&ring, &width, MOST_MARKS);

        assert_eq!(line.dots().matches('M').count(), 2000);
        assert!(line.dashes().len() < 400_000);
    }
}
