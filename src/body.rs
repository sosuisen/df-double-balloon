use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::geometry::{Point, Rect, Ring};
use crate::noise::Noise;

const POINTS: f64 = 360.;
const CORNER_POINTS: i32 = 16;
const DEEPEST_DENT: f64 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Ellipse,
    RoundedRectangle { radius: f64 },
}

/// The main part of a balloon, without its tail.
#[derive(Debug, Clone, Copy)]
pub struct Body {
    pub rect: Rect,
    pub kind: Kind,
}

impl Body {
    /// Returns the outline of the body. It goes clockwise on the screen and starts at the middle of
    /// the right side.
    pub fn plain(&self) -> Ring {
        match self.kind {
            Kind::Ellipse => self.ellipse(),
            Kind::RoundedRectangle { radius } => self.rounded_rectangle(radius),
        }
    }

    /// Returns the outline with dents of the noise. No dent is deeper than `deepest`.
    pub fn wobbled(&self, noise: &Noise, deepest: f64) -> Ring {
        let plain = self.plain();
        if deepest <= 0. {
            return plain;
        }
        let points = plain.points();
        let count = points.len();
        let dented = points
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let before = points[(index + count - 1) % count];
                let inward = (plain.next(index) - before).turned().unit();
                let dent = deepest * (1. + noise.value(self.angle_of(*point))) / 2.;
                *point + inward * dent
            })
            .collect();
        Ring(dented)
    }

    /// Returns the angle of the point around the center, measured as if the body were a circle.
    /// A smaller body of the same kind gives the same angle in the same place.
    fn angle_of(&self, point: Point) -> f64 {
        let center = self.rect.center();
        let (half_width, half_height) = (self.rect.width() / 2., self.rect.height() / 2.);
        let x = (point.x - center.x) / half_width.max(1e-12);
        let y = (point.y - center.y) / half_height.max(1e-12);
        y.atan2(x)
    }

    /// Returns the deepest dent for the wobble, from 0 to 1.
    pub fn deepest_dent(&self, wobble: f64) -> f64 {
        self.rect.short_side() / 2. * wobble * DEEPEST_DENT
    }

    fn ellipse(&self) -> Ring {
        let center = self.rect.center();
        let (radius_x, radius_y) = (self.rect.width() / 2., self.rect.height() / 2.);
        let step = Point::at_angle(TAU / POINTS, 1.);
        let mut at = Point::new(1., 0.);
        Ring(
            (0..POINTS as i32)
                .map(|_| {
                    let point = Point::new(center.x + radius_x * at.x, center.y + radius_y * at.y);
                    at = Point::new(at.x * step.x - at.y * step.y, at.x * step.y + at.y * step.x);
                    point
                })
                .collect(),
        )
    }

    fn rounded_rectangle(&self, radius: f64) -> Ring {
        let Rect {
            left,
            top,
            right,
            bottom,
        } = self.rect;
        let radius = radius.clamp(0., self.rect.short_side() / 2.);
        let middle = self.rect.center().y;
        let straight = 2. * (self.rect.width() + self.rect.height()) - 8. * radius;
        let perimeter = (straight + TAU * radius).max(1e-12);
        let mut points = Vec::new();
        let edge = |from: Point, to: Point, points: &mut Vec<Point>| {
            let length = from.distance(to);
            if length < 1e-12 {
                return;
            }
            let steps = (length / perimeter * POINTS).ceil().max(1.) as i32;
            points.extend((0..steps).map(|step| from.lerp(to, f64::from(step) / f64::from(steps))));
        };
        let corner = |center: Point, start: f64, points: &mut Vec<Point>| {
            if radius <= 0. {
                return;
            }
            points.extend((0..CORNER_POINTS).map(|step| {
                let angle = start + FRAC_PI_2 * f64::from(step) / f64::from(CORNER_POINTS);
                center + Point::at_angle(angle, radius)
            }));
        };
        let (inner_left, inner_right) = (left + radius, right - radius);
        let (inner_top, inner_bottom) = (top + radius, bottom - radius);
        edge(
            Point::new(right, middle),
            Point::new(right, inner_bottom),
            &mut points,
        );
        corner(Point::new(inner_right, inner_bottom), 0., &mut points);
        edge(
            Point::new(inner_right, bottom),
            Point::new(inner_left, bottom),
            &mut points,
        );
        corner(Point::new(inner_left, inner_bottom), FRAC_PI_2, &mut points);
        edge(
            Point::new(left, inner_bottom),
            Point::new(left, inner_top),
            &mut points,
        );
        corner(Point::new(inner_left, inner_top), PI, &mut points);
        edge(
            Point::new(inner_left, top),
            Point::new(inner_right, top),
            &mut points,
        );
        corner(
            Point::new(inner_right, inner_top),
            PI + FRAC_PI_2,
            &mut points,
        );
        edge(
            Point::new(right, inner_top),
            Point::new(right, middle),
            &mut points,
        );
        if points.is_empty() {
            points.push(Point::new(right, middle));
        }
        Ring(points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    fn body(kind: Kind) -> Body {
        Body {
            rect: Rect {
                left: 0.,
                top: 0.,
                right: 200.,
                bottom: 100.,
            },
            kind,
        }
    }

    fn signed_area(ring: &Ring) -> f64 {
        let points = ring.points();
        (0..points.len())
            .map(|index| points[index].cross(ring.next(index)))
            .sum::<f64>()
            / 2.
    }

    // 楕円の輪郭の点は、すべて枠いっぱいの楕円の上にある。
    #[test]
    fn ellipse_points_lie_on_the_ellipse_of_the_rect() {
        let ring = body(Kind::Ellipse).plain();

        for point in ring.points() {
            let (x, y) = ((point.x - 100.) / 100., (point.y - 50.) / 50.);
            assert!((x.hypot(y) - 1.).abs() < 1e-9);
        }
    }

    // 本体の輪郭は、画面の上で時計回りに進む。
    #[test]
    fn outline_of_a_body_goes_clockwise_on_the_screen() {
        for kind in [Kind::Ellipse, Kind::RoundedRectangle { radius: 16. }] {
            assert!(signed_area(&body(kind).plain()) > 0.);
        }
    }

    // 角丸四角の点は、矩形の辺の上か、角の円の上にあり、面積は角を丸めた矩形と同じである。
    #[test]
    fn rounded_rectangle_has_the_area_of_a_rect_with_round_corners() {
        let ring = body(Kind::RoundedRectangle { radius: 20. }).plain();
        let expected = 200. * 100. - (4. - PI) * 20. * 20.;

        assert!((signed_area(&ring) - expected).abs() / expected < 0.001);
        for point in ring.points() {
            assert!((0.0..=200.).contains(&point.x) && (0.0..=100.).contains(&point.y));
        }
    }

    // 角の丸みが短い辺の半分より大きいとき、半分の丸みと同じ形になる。
    #[test]
    fn corner_radius_stops_at_half_the_short_side() {
        let shape = |radius| body(Kind::RoundedRectangle { radius }).plain().0;

        assert_eq!(shape(50.), shape(500.));
    }

    // 角の丸みが0のとき、矩形の角の点を通る。
    #[test]
    fn rectangle_without_round_corners_has_sharp_corners() {
        let ring = body(Kind::RoundedRectangle { radius: 0. }).plain();

        assert!(ring.points().contains(&Point::new(200., 100.)));
        assert!((signed_area(&ring) - 20_000.).abs() < 1e-6);
    }

    // ゆらぎのへこみは内側へ向かい、短い辺の半分の2割までである。
    #[test]
    fn wobble_dents_go_inward_and_stay_within_the_limit() {
        for kind in [Kind::Ellipse, Kind::RoundedRectangle { radius: 16. }] {
            let body = body(kind);
            let noise = Noise::new([2., 3., 4., 5., 6.], &mut Random::new(7));
            let deepest = body.deepest_dent(1.);
            let (plain, wobbled) = (body.plain(), body.wobbled(&noise, deepest));

            assert_eq!(deepest, 10.);
            assert!(signed_area(&wobbled) < signed_area(&plain));
            for (from, to) in plain.points().iter().zip(wobbled.points()) {
                assert!(from.distance(*to) <= deepest + 1e-9);
            }
        }
    }
}
