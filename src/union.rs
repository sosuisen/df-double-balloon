use crate::geometry::{Point, Rect, Ring};

struct Segment {
    ring: usize,
    index: usize,
    from: Point,
    to: Point,
    around: Rect,
}

/// A place on a ring: the index of the segment and the part of it before the place.
#[derive(Clone, Copy)]
struct Place {
    ring: usize,
    position: f64,
}

/// A point where two segments cross, and its place on each of them.
struct Crossing {
    point: Point,
    places: [Place; 2],
}

/// One of the two ways through a crossing.
#[derive(Clone, Copy)]
struct Way {
    crossing: usize,
    side: usize,
}

/// A part of a ring from one crossing to the next. `points` holds the start, not the end.
struct Arc {
    points: Vec<Point>,
    end: Way,
}

/// Returns the outline of the area that the rings cover together. The rings go clockwise on the
/// screen, and they may cross themselves. A ring around a hole goes the other way.
pub fn union(rings: &[&Ring]) -> Vec<Ring> {
    let crossings = crossings(rings);
    let mut arcs: [Vec<Option<Arc>>; 2] =
        std::array::from_fn(|_| crossings.iter().map(|_| None).collect());
    let mut outline = Vec::new();
    for (index, ring) in rings.iter().enumerate() {
        let mut ways: Vec<Way> = (0..crossings.len())
            .flat_map(|crossing| [0, 1].map(|side| Way { crossing, side }))
            .filter(|way| crossings[way.crossing].places[way.side].ring == index)
            .collect();
        let position = |way: Way| crossings[way.crossing].places[way.side].position;
        ways.sort_by(|one, other| position(*one).total_cmp(&position(*other)));
        if ways.is_empty() {
            if is_border(rings, index, 0, ring.points()[0].lerp(ring.next(0), 0.5)) {
                outline.push(Ring(ring.points().to_vec()));
            }
            continue;
        }
        let count = ring.points().len();
        for (place, start) in ways.iter().enumerate() {
            let end = ways[(place + 1) % ways.len()];
            let first = position(*start) as usize;
            let mut last = position(end) as usize;
            if place + 1 == ways.len() {
                last += count;
            }
            let mut points = vec![crossings[start.crossing].point];
            points.extend((first + 1..=last).map(|index| ring.points()[index % count]));
            let (longest, middle) = middle(&points, crossings[end.crossing].point);
            if is_border(rings, index, (first + longest) % count, middle) {
                arcs[start.side][start.crossing] = Some(Arc { points, end });
            }
        }
    }
    for side in 0..2 {
        for crossing in 0..crossings.len() {
            let points = chain(&mut arcs, Way { crossing, side });
            if points.len() > 2 {
                outline.push(Ring(points));
            }
        }
    }
    outline
}

/// Takes the arcs that follow each other, from the one that starts at `start`, and returns their
/// points.
fn chain(arcs: &mut [Vec<Option<Arc>>; 2], start: Way) -> Vec<Point> {
    let mut points = Vec::new();
    let mut next = arcs[start.side][start.crossing].take();
    while let Some(arc) = next {
        points.extend(arc.points);
        let Way { crossing, side } = arc.end;
        next = arcs[1 - side][crossing]
            .take()
            .or_else(|| arcs[side][crossing].take());
    }
    points
}

fn crossings(rings: &[&Ring]) -> Vec<Crossing> {
    let mut segments: Vec<Segment> = rings
        .iter()
        .enumerate()
        .flat_map(|(ring, points)| {
            points
                .points()
                .iter()
                .enumerate()
                .map(move |(index, from)| {
                    let to = points.next(index);
                    Segment {
                        ring,
                        index,
                        from: *from,
                        to,
                        around: Rect::around(&[*from, to]),
                    }
                })
        })
        .collect();
    segments.sort_by(|one, other| one.around.left.total_cmp(&other.around.left));
    let mut crossings = Vec::new();
    for (place, one) in segments.iter().enumerate() {
        for other in &segments[place + 1..] {
            if other.around.left > one.around.right {
                break;
            }
            if other.around.bottom < one.around.top || one.around.bottom < other.around.top {
                continue;
            }
            if one.ring == other.ring {
                let apart = one.index.abs_diff(other.index);
                if apart == 1 || apart + 1 == rings[one.ring].points().len() {
                    continue;
                }
            }
            crossings.extend(crossing(one, other));
        }
    }
    crossings
}

fn crossing(one: &Segment, other: &Segment) -> Option<Crossing> {
    let (step, other_step) = (one.to - one.from, other.to - other.from);
    let turn = step.cross(other_step);
    if turn == 0. {
        return None;
    }
    let part = (other.from - one.from).cross(other_step) / turn;
    let other_part = (other.from - one.from).cross(step) / turn;
    let place = |segment: &Segment, part: f64| Place {
        ring: segment.ring,
        position: segment.index as f64 + part,
    };
    ((0.0..1.).contains(&part) && (0.0..1.).contains(&other_part)).then(|| Crossing {
        point: one.from + step * part,
        places: [place(one, part), place(other, other_part)],
    })
}

/// Returns whether the segment of the ring lies between the covered area and the rest. `middle` is
/// a point on the segment.
fn is_border(rings: &[&Ring], ring: usize, segment: usize, middle: Point) -> bool {
    rings
        .iter()
        .enumerate()
        .all(|(index, other)| index == ring || other.winding(middle) <= 0)
        && rings[ring].winding_outside(segment, middle) == 0
}

/// Returns the middle of the longest segment of the open line through the points and `end`, with
/// the index of the segment in the line.
fn middle(points: &[Point], end: Point) -> (usize, Point) {
    let ends = points[1..].iter().copied().chain([end]);
    points
        .iter()
        .copied()
        .zip(ends)
        .enumerate()
        .max_by(|(_, one), (_, other)| {
            let length = |segment: &(Point, Point)| segment.0.distance(segment.1);
            length(one).total_cmp(&length(other))
        })
        .map_or((0, end), |(index, (from, to))| (index, from.lerp(to, 0.5)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rectangle(left: f64, top: f64, right: f64, bottom: f64) -> Ring {
        Ring(vec![
            Point::new(left, top),
            Point::new(right, top),
            Point::new(right, bottom),
            Point::new(left, bottom),
        ])
    }

    fn signed_area(ring: &Ring) -> f64 {
        let points = ring.points();
        (0..points.len())
            .map(|index| points[index].cross(ring.next(index)))
            .sum::<f64>()
            / 2.
    }

    // 重なる2つの輪からは、重なった部分の線を含まない、1つの輪ができる。
    #[test]
    fn rings_that_overlap_become_one_ring_without_the_parts_inside() {
        let (first, second) = (rectangle(0., 0., 10., 10.), rectangle(5., 4., 15., 14.));
        let rings = union(&[&first, &second]);

        assert_eq!(rings.len(), 1);
        assert!((signed_area(&rings[0]) - 170.).abs() < 1e-9);
        assert_eq!(rings[0].points().len(), 8);
        for inside in [Point::new(10., 10.), Point::new(5., 4.)] {
            assert!(!rings[0].points().contains(&inside));
        }
    }

    // 離れた2つの輪は、2つの輪のまま残る。
    #[test]
    fn rings_apart_stay_two_rings() {
        let rings = union(&[&rectangle(0., 0., 10., 10.), &rectangle(20., 0., 30., 10.)]);

        assert_eq!(rings.len(), 2);
    }

    // 一方がもう一方の中にあるとき、外側の輪だけが残る。
    #[test]
    fn ring_inside_the_other_disappears() {
        let (large, small) = (rectangle(0., 0., 10., 10.), rectangle(2., 2., 4., 4.));

        for rings in [union(&[&large, &small]), union(&[&small, &large])] {
            assert_eq!(rings.len(), 1);
            assert_eq!(rings[0].points(), large.points());
        }
    }

    // 2つの輪が穴を囲むとき、穴の輪は、外側の輪と逆向きに進む。
    #[test]
    fn ring_around_a_hole_goes_the_other_way() {
        let cup = Ring(vec![
            Point::new(0., 0.),
            Point::new(3., 0.),
            Point::new(3., 7.),
            Point::new(7., 7.),
            Point::new(7., 0.),
            Point::new(10., 0.),
            Point::new(10., 10.),
            Point::new(0., 10.),
        ]);
        let mut areas: Vec<f64> = union(&[&cup, &rectangle(-1., 1., 11., 3.)])
            .iter()
            .map(signed_area)
            .collect();
        areas.sort_by(f64::total_cmp);

        assert_eq!(areas.len(), 2);
        assert!((areas[0] + 16.).abs() < 1e-9);
        assert!((areas[1] - 100.).abs() < 1e-9);
    }

    // 輪が自分自身と交わるとき、裏返った小さな輪は消え、残りの輪が残る。
    #[test]
    fn small_loop_of_a_ring_that_crosses_itself_disappears() {
        let ring = Ring(vec![
            Point::new(0., 0.),
            Point::new(10., 0.),
            Point::new(10., 10.),
            Point::new(-2., 10.),
            Point::new(-2., 12.),
            Point::new(0., 12.),
        ]);
        let rings = union(&[&ring]);

        assert_eq!(rings.len(), 1);
        assert!((signed_area(&rings[0]) - 100.).abs() < 1e-9);
    }
}
