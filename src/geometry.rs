use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns the point at the angle and the distance from the origin. The angle 0 is to the
    /// right, and a larger angle turns clockwise on the screen.
    pub fn at_angle(angle: f64, distance: f64) -> Self {
        Self::new(angle.cos() * distance, angle.sin() * distance)
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn distance(self, other: Self) -> f64 {
        (other - self).length()
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn cross(self, other: Self) -> f64 {
        self.x * other.y - self.y * other.x
    }

    /// Returns the vector turned a quarter clockwise on the screen.
    pub fn turned(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// Returns the vector with the length 1, or the zero vector for a vector too short to have a
    /// direction.
    pub fn unit(self) -> Self {
        let length = self.length();
        if length < 1e-12 {
            Self::new(0., 0.)
        } else {
            self * (1. / length)
        }
    }

    pub fn lerp(self, other: Self, part: f64) -> Self {
        self + (other - self) * part
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f64> for Point {
    type Output = Self;

    fn mul(self, scale: f64) -> Self {
        Self::new(self.x * scale, self.y * scale)
    }
}

/// Adds the number to the text, with two digits after the point at most.
pub fn push_number(text: &mut String, value: f64) {
    let hundredths = (value * 100.).round() as i64;
    if hundredths < 0 {
        text.push('-');
    }
    let hundredths = hundredths.unsigned_abs();
    let mut digits = [0_u8; 20];
    let mut count = 0;
    let mut whole = hundredths / 100;
    loop {
        digits[count] = b'0' + (whole % 10) as u8;
        count += 1;
        whole /= 10;
        if whole == 0 {
            break;
        }
    }
    text.extend(digits[..count].iter().rev().map(|digit| char::from(*digit)));
    let rest = (hundredths % 100) as u8;
    if rest > 0 {
        text.push('.');
        text.push(char::from(b'0' + rest / 10));
        if !rest.is_multiple_of(10) {
            text.push(char::from(b'0' + rest % 10));
        }
    }
}

/// Adds the command and the point to the path data.
pub fn push_point(path: &mut String, command: char, point: Point) {
    path.push(command);
    push_number(path, point.x);
    path.push(' ');
    push_number(path, point.y);
}

/// A rectangle with its sides parallel to the axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Rect {
    pub fn width(self) -> f64 {
        self.right - self.left
    }

    pub fn height(self) -> f64 {
        self.bottom - self.top
    }

    pub fn short_side(self) -> f64 {
        self.width().min(self.height())
    }

    pub fn center(self) -> Point {
        Point::new((self.left + self.right) / 2., (self.top + self.bottom) / 2.)
    }

    /// Returns the rectangle with each side moved in by `distance`.
    pub fn inset(self, distance: f64) -> Self {
        Self {
            left: self.left + distance,
            top: self.top + distance,
            right: self.right - distance,
            bottom: self.bottom - distance,
        }
    }

    /// Returns the smallest rectangle around the points.
    pub fn around(points: &[Point]) -> Self {
        points.iter().fold(
            Self {
                left: f64::INFINITY,
                top: f64::INFINITY,
                right: f64::NEG_INFINITY,
                bottom: f64::NEG_INFINITY,
            },
            |rect, point| Self {
                left: rect.left.min(point.x),
                top: rect.top.min(point.y),
                right: rect.right.max(point.x),
                bottom: rect.bottom.max(point.y),
            },
        )
    }

    /// Returns the smallest rectangle around both rectangles.
    pub fn joined(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }

    /// Returns how far the rectangle reaches in the direction, from one side to the other.
    pub fn extent(self, direction: Point) -> f64 {
        direction.x.abs() * self.width() + direction.y.abs() * self.height()
    }
}

/// A closed polyline. The last point joins the first one.
pub struct Ring(pub Vec<Point>);

impl Ring {
    pub fn points(&self) -> &[Point] {
        &self.0
    }

    /// Returns the distance along the ring from the first point to each point, and to the first
    /// point again at the end.
    pub fn distances(&self) -> Vec<f64> {
        let mut distances = Vec::with_capacity(self.0.len() + 1);
        let mut distance = 0.;
        distances.push(distance);
        for (index, point) in self.0.iter().enumerate() {
            distance += point.distance(self.next(index));
            distances.push(distance);
        }
        distances
    }

    /// Returns the point after the point at `index`.
    pub fn next(&self, index: usize) -> Point {
        self.0[(index + 1) % self.0.len()]
    }

    /// Returns the farthest point where the ray from `center` in `direction` meets the ring: how
    /// far it is from `center`, and its distance along the ring. Both are 0 without such a point.
    pub fn exit(&self, distances: &[f64], center: Point, direction: Point) -> (f64, f64) {
        let mut found = (0., 0.);
        for (index, start) in self.0.iter().enumerate() {
            let step = self.next(index) - *start;
            let turn = direction.cross(step);
            if turn.abs() < 1e-12 {
                continue;
            }
            let offset = *start - center;
            let reach = offset.cross(step) / turn;
            let part = offset.cross(direction) / turn;
            if (0.0..=1.).contains(&part) && reach > found.0 {
                found = (reach, distances[index] + part * step.length());
            }
        }
        found
    }

    /// Returns how many times the ring goes clockwise on the screen around the point.
    pub fn winding(&self, point: Point) -> i32 {
        self.winding_without(None, point)
    }

    /// Returns how many times the ring goes around the points just outside of one of its
    /// segments. `point` is a point on this segment.
    pub fn winding_outside(&self, segment: usize, point: Point) -> i32 {
        let step = self.next(segment) - self.0[segment];
        let inside_counted = if step.y == 0. {
            step.x > 0.
        } else {
            step.y < 0.
        };
        self.winding_without(Some(segment), point) - i32::from(inside_counted)
    }

    fn winding_without(&self, segment: Option<usize>, point: Point) -> i32 {
        let mut turns = 0;
        for (index, from) in self.0.iter().enumerate() {
            let to = self.next(index);
            if (from.y <= point.y) == (to.y <= point.y) || Some(index) == segment {
                continue;
            }
            let side = (to - *from).cross(point - *from);
            if to.y > from.y && side > 0. {
                turns += 1;
            } else if to.y < from.y && side < 0. {
                turns -= 1;
            }
        }
        turns
    }

    /// Returns the point at the distance along the ring. `distances` is from `Ring::distances`.
    pub fn point_at(&self, distances: &[f64], distance: f64) -> Point {
        let length = distances[distances.len() - 1];
        let distance = distance.rem_euclid(length.max(1e-12));
        let index = distances
            .partition_point(|passed| *passed <= distance)
            .clamp(1, self.0.len())
            - 1;
        let step = distances[index + 1] - distances[index];
        let part = if step < 1e-12 {
            0.
        } else {
            (distance - distances[index]) / step
        };
        self.0[index].lerp(self.next(index), part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> Ring {
        Ring(vec![
            Point::new(0., 0.),
            Point::new(10., 0.),
            Point::new(10., 10.),
            Point::new(0., 10.),
        ])
    }

    // 輪の距離は、最初の点から順に、辺の長さを足したものである。
    #[test]
    fn distances_of_a_ring_add_up_its_sides() {
        assert_eq!(square().distances(), [0., 10., 20., 30., 40.]);
    }

    // 輪に沿った距離の点は、一周を超えても、輪の上の正しい点である。
    #[test]
    fn point_at_a_distance_follows_the_ring_and_wraps_around() {
        let ring = square();
        let distances = ring.distances();

        assert_eq!(ring.point_at(&distances, 15.), Point::new(10., 5.));
        assert_eq!(ring.point_at(&distances, 35.), Point::new(0., 5.));
        assert_eq!(ring.point_at(&distances, 45.), Point::new(5., 0.));
        assert_eq!(ring.point_at(&distances, -5.), Point::new(0., 5.));
    }

    // SVGの数は、小数点以下2桁までで、末尾の0は書かれない。
    #[test]
    fn number_has_two_digits_after_the_point_at_most() {
        let written = |value: f64| {
            let mut text = String::new();
            push_number(&mut text, value);
            text
        };

        assert_eq!(written(12.), "12");
        assert_eq!(written(12.5), "12.5");
        assert_eq!(written(-0.126), "-0.13");
        assert_eq!(written(3.004), "3");
        assert_eq!(written(16384.07), "16384.07");
    }

    // 輪は、中の点を1回まわり、外の点はまわらない。
    #[test]
    fn ring_goes_around_only_the_points_inside_it() {
        assert_eq!(square().winding(Point::new(5., 5.)), 1);
        assert_eq!(square().winding(Point::new(9.9, 0.1)), 1);
        assert_eq!(square().winding(Point::new(10.1, 5.)), 0);
        assert_eq!(square().winding(Point::new(5., -0.1)), 0);
    }

    // どの辺でも、すぐ外側の点は、輪の外にある。
    #[test]
    fn points_just_outside_each_side_are_outside_the_ring() {
        let ring = square();

        for index in 0..4 {
            let middle = ring.points()[index].lerp(ring.next(index), 0.5);
            assert_eq!(ring.winding_outside(index, middle), 0);
        }
    }

    // 長さのないベクトルの単位ベクトルは、ゼロベクトルである。
    #[test]
    fn unit_of_a_zero_vector_is_zero() {
        assert_eq!(Point::new(0., 0.).unit(), Point::new(0., 0.));
        assert!(Point::new(3., 4.).unit().distance(Point::new(0.6, 0.8)) < 1e-12);
    }

    // 矩形の広がりは、向きの成分で、幅と高さを足したものである。
    #[test]
    fn extent_of_a_rect_mixes_its_width_and_height_by_the_direction() {
        let rect = Rect {
            left: 0.,
            top: 0.,
            right: 30.,
            bottom: 10.,
        };

        assert_eq!(rect.extent(Point::new(1., 0.)), 30.);
        assert_eq!(rect.extent(Point::new(0., -1.)), 10.);
    }
}
