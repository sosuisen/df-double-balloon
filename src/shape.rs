use crate::body::{Body, Kind};
use crate::geometry::{Point, Rect, Ring};
use crate::noise::Noise;
use crate::tail::Tail;
use crate::union::union;

const FIT_ROUNDS: i32 = 12;
const CLOSE_ENOUGH: f64 = 1e-4;
const LEAST_BODY_PART: f64 = 0.1;
const SHIFT_PART: f64 = 1e-7;

/// Where the second body lies. `distance` is a part of the diameter of the first body in
/// `direction`, and `size` is a part of its size.
#[derive(Debug, Clone, Copy)]
pub struct Second {
    pub direction: Point,
    pub distance: f64,
    pub size: f64,
}

/// Two bodies of the same kind. The tail is on the first one.
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    pub kind: Kind,
    pub tail: Tail,
    pub second: Second,
}

/// The outlines of the two balloons in their area. They may cross.
pub struct Shape {
    pub first: Ring,
    pub second: Ring,
}

/// The wobble of the outlines: the noise of each body and how deep its dents go, from 0 to 1.
pub struct Wobble<'a> {
    pub noises: &'a [Noise; 2],
    pub amount: f64,
}

/// A map that stretches each axis on its own.
struct Stretch {
    from: Rect,
    to: Rect,
}

impl Pair {
    /// Returns the rectangle around both balloons when the first body fills `rect`.
    pub fn around(&self, rect: Rect) -> Rect {
        let body = Body {
            rect,
            kind: self.kind,
        };
        let plain = body.plain();
        let with_tail = self.tail.attach(&plain, rect.center());
        Rect::around(with_tail.points()).joined(self.second_body(&body, &plain).rect)
    }

    fn second_body(&self, body: &Body, plain: &Ring) -> Body {
        let Second {
            direction,
            distance,
            size,
        } = self.second;
        let center = body.rect.center();
        let (radius, _) = plain.exit(&plain.distances(), center, direction);
        let moved = center + direction * (2. * radius * distance);
        let half_width = body.rect.width() * size / 2.;
        let half_height = body.rect.height() * size / 2.;
        Body {
            rect: Rect {
                left: moved.x - half_width,
                top: moved.y - half_height,
                right: moved.x + half_width,
                bottom: moved.y + half_height,
            },
            kind: match body.kind {
                Kind::Ellipse => Kind::Ellipse,
                Kind::RoundedRectangle { radius } => Kind::RoundedRectangle {
                    radius: radius.min(body.rect.short_side() / 2.) * size,
                },
            },
        }
    }

    /// Returns a rectangle for the first body, so that both balloons are as large as `area`.
    fn first_rect(&self, area: Rect) -> Rect {
        let mut rect = area;
        for _ in 0..FIT_ROUNDS {
            let around = self.around(rect);
            let part_x = area.width() / around.width().max(1e-12);
            let part_y = area.height() / around.height().max(1e-12);
            let width = (rect.width() * part_x).max(area.width() * LEAST_BODY_PART);
            let height = (rect.height() * part_y).max(area.height() * LEAST_BODY_PART);
            rect.right = rect.left + width;
            rect.bottom = rect.top + height;
            if (part_x - 1.).abs() < CLOSE_ENOUGH && (part_y - 1.).abs() < CLOSE_ENOUGH {
                break;
            }
        }
        rect
    }
}

impl Shape {
    /// Returns the two balloons that fill `area` together. The bodies give way to the tail, so the
    /// tail keeps its length.
    pub fn new(area: Rect, pair: &Pair, wobble: &Wobble) -> Self {
        let first = Body {
            rect: pair.first_rect(area),
            kind: pair.kind,
        };
        let second = pair.second_body(&first, &first.plain());
        let stretch = Stretch {
            from: pair.around(first.rect),
            to: area,
        };
        let wobbled =
            |body: &Body, noise: &Noise| body.wobbled(noise, body.deepest_dent(wobble.amount));
        let first_body = wobbled(&first, &wobble.noises[0]);
        Self {
            first: stretch.map(&pair.tail.attach(&first_body, first.rect.center())),
            second: stretch.map(&wobbled(&second, &wobble.noises[1])),
        }
    }

    /// Returns the outline of both balloons as one figure, without the parts where they overlap.
    pub fn outline(&self) -> Vec<Ring> {
        let shift = Rect::around(self.second.points()).short_side() * SHIFT_PART;
        let shift = Point::new(shift * 0.79, shift * 0.61);
        let second = Ring(
            self.second
                .points()
                .iter()
                .map(|point| *point + shift)
                .collect(),
        );
        union(&[&self.first, &second])
    }
}

impl Stretch {
    fn map(&self, ring: &Ring) -> Ring {
        let scale_x = self.to.width() / self.from.width().max(1e-12);
        let scale_y = self.to.height() / self.from.height().max(1e-12);
        Ring(
            ring.points()
                .iter()
                .map(|point| {
                    Point::new(
                        self.to.left + (point.x - self.from.left) * scale_x,
                        self.to.top + (point.y - self.from.top) * scale_y,
                    )
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;
    use crate::tail::Bend;

    const KINDS: [Kind; 2] = [Kind::Ellipse, Kind::RoundedRectangle { radius: 16. }];

    fn area(width: f64, height: f64) -> Rect {
        Rect {
            left: 0.,
            top: 0.,
            right: width,
            bottom: height,
        }
    }

    fn pair(kind: Kind, degrees: f64, distance: f64, size: f64) -> Pair {
        let at = |degrees: f64| Point::at_angle(degrees.to_radians(), 1.);
        Pair {
            kind,
            tail: Tail::new(at(degrees + 180.), 40., 20., Bend::Straight),
            second: Second {
                direction: at(degrees),
                distance,
                size,
            },
        }
    }

    fn shape(area: Rect, pair: &Pair, seeds: [u32; 2], amount: f64) -> Shape {
        let noises = seeds.map(|seed| Noise::new([2., 3., 4., 5., 6.], &mut Random::new(seed)));
        Shape::new(
            area,
            pair,
            &Wobble {
                noises: &noises,
                amount,
            },
        )
    }

    // 2つのフキダシは、しっぽの先まで含めて、領域いっぱいに収まる。
    #[test]
    fn both_balloons_fill_their_area_with_the_tail() {
        for kind in KINDS {
            for degrees in [0., 45., 90., 200., 300.] {
                for (distance, size) in [(0., 1.), (0.5, 1.), (2., 2.), (0.3, 0.1)] {
                    let area = area(300., 200.);
                    let shape = shape(area, &pair(kind, degrees, distance, size), [1, 2], 0.);
                    let around = Rect::around(shape.first.points())
                        .joined(Rect::around(shape.second.points()));

                    assert!((around.left - area.left).abs() < 1e-9);
                    assert!((around.top - area.top).abs() < 1e-9);
                    assert!((around.right - area.right).abs() < 1e-9);
                    assert!((around.bottom - area.bottom).abs() < 1e-9);
                }
            }
        }
    }

    // 本体は、2つ目の本体としっぽの分だけ縮むので、しっぽは指定の長さを保つ。
    #[test]
    fn bodies_give_way_to_the_tail() {
        let pair = pair(Kind::Ellipse, 0., 0.5, 1.);
        let rect = pair.first_rect(area(340., 200.));

        assert!((rect.width() - 200.).abs() < 0.05);
        assert!((rect.height() - 200.).abs() < 0.05);
    }

    // 2つ目の中心は、1つ目の中心から、その角度の方向の径に距離の割合を掛けた長さだけ離れている。
    #[test]
    fn second_center_is_a_part_of_the_diameter_away() {
        for (degrees, center) in [
            (0., Point::new(180., 50.)),
            (90., Point::new(100., 90.)),
            (180., Point::new(20., 50.)),
            (270., Point::new(100., 10.)),
        ] {
            for kind in KINDS {
                let pair = pair(kind, degrees, 0.4, 1.);
                let body = Body {
                    rect: area(200., 100.),
                    kind,
                };
                let second = pair.second_body(&body, &body.plain());

                assert!(second.rect.center().distance(center) < 1e-9);
            }
        }
    }

    // サイズが100%のとき、2つの本体は、どの角度でも、距離が100%より少し短ければ重なり、少し長ければ離れる。
    #[test]
    fn bodies_of_the_same_size_touch_at_the_full_distance() {
        for kind in KINDS {
            for degrees in [0., 30., 75., 130., 260.] {
                let rings = |distance| {
                    shape(
                        area(300., 200.),
                        &pair(kind, degrees, distance, 1.),
                        [1, 2],
                        0.,
                    )
                    .outline()
                    .len()
                };

                assert_eq!((rings(0.98), rings(1.02)), (1, 2), "{kind:?} {degrees}");
            }
        }
    }

    // 2つ目の本体は、1つ目の本体を、角の丸みも含めて、サイズの割合で拡大や縮小した形である。
    #[test]
    fn second_body_is_a_scaled_copy_of_the_first() {
        let pair = pair(Kind::RoundedRectangle { radius: 20. }, 0., 0., 0.5);
        let body = Body {
            rect: area(200., 100.),
            kind: pair.kind,
        };
        let second = pair.second_body(&body, &body.plain());

        assert_eq!((second.rect.width(), second.rect.height()), (100., 50.));
        assert_eq!(second.kind, Kind::RoundedRectangle { radius: 10. });
    }

    // 同じ大きさ、同じシードの本体が完全に重なっても、輪郭は1つで、しっぽを含む。
    #[test]
    fn bodies_in_the_same_place_have_one_outline_with_the_tail() {
        for kind in KINDS {
            for amount in [0., 1.] {
                let shape = shape(area(300., 200.), &pair(kind, 180., 0., 1.), [7, 7], amount);
                let outline = shape.outline();

                assert_eq!(outline.len(), 1);
                let bodies = Rect::around(shape.second.points());
                assert!(Rect::around(outline[0].points()).right > bodies.right + 30.);
            }
        }
    }
}
