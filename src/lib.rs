//! A drawing function that draws a double speech balloon of comics.

mod body;
mod geometry;
mod inset;
mod line;
mod noise;
mod random;
mod shape;
mod tail;
mod union;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Frame, Invalid, Message, Seed, export};

use body::Kind;
use geometry::{Point, Rect, Ring, push_point};
use line::{Line, MOST_MARKS, Width};
use noise::Noise;
use random::Random;
use shape::{Pair, Second, Shape, Wobble};
use tail::{Bend, Tail};

#[derive(Arguments)]
#[drawing_function(
    namespace = "sosuisen",
    name(en = "Double speech balloon", ja = "二重フキダシ"),
    description(
        en = "Draws two speech balloons of comics that overlap and share one outline.",
        ja = "2つのフキダシをずらして重ね、ひと続きの輪郭で描きます。"
    ),
    plugin_version = 1
)]
pub struct DoubleBalloon {
    #[field(label(en = "Body shape", ja = "本体の形"), default = BodyShape::Ellipse)]
    body_shape: BodyShape,
    #[field(
        label(en = "Corner radius", ja = "角の丸み"),
        min = 0.0,
        max = 10000.0,
        default = 16.0
    )]
    corner_radius: f64,
    #[field(label(en = "Tail shape", ja = "しっぽの形"), default = TailShape::Triangle)]
    tail_shape: TailShape,
    #[field(
        label(en = "Tail direction", ja = "しっぽの向き"),
        min = 0.0,
        max = 360.0,
        default = 40.0
    )]
    tail_angle: f64,
    #[field(
        label(en = "Tail length", ja = "しっぽの長さ"),
        min = 1.0,
        max = 10000.0,
        default = 30.0
    )]
    tail_length: f64,
    #[field(
        label(en = "Tail base width", ja = "しっぽの根元の幅"),
        min = 1.0,
        max = 10000.0,
        default = 24.0
    )]
    tail_width: f64,
    #[field(label(en = "Tail size", ja = "しっぽの大きさ"), default = TailSizing::Fixed)]
    tail_sizing: TailSizing,
    #[field(label(en = "Border style", ja = "枠線の種類"), default = BorderStyle::Solid)]
    border_style: BorderStyle,
    #[field(
        label(en = "Border width", ja = "枠線の太さ"),
        min = 0.5,
        max = 10000.0,
        default = 2.0
    )]
    border_width: f64,
    #[field(
        label(en = "Width wobble", ja = "太さのゆらぎ"),
        min = 0.0,
        max = 1.0,
        default = 0.0
    )]
    width_wobble: f64,
    #[field(label(en = "Border color", ja = "枠線の色"), default = "000000")]
    border_color: Color,
    #[field(label(en = "Fill", ja = "塗り"), default = FillStyle::Solid)]
    fill_style: FillStyle,
    #[field(label(en = "Fill color", ja = "塗りの色"), default = "ffffff")]
    fill_color: Color,
    #[field(
        label(en = "Outline wobble", ja = "輪郭のゆらぎ"),
        min = 0.0,
        max = 1.0,
        default = 0.0
    )]
    wobble: f64,
    #[field(label(en = "Seed", ja = "シード"))]
    seed: Seed,
    #[field(
        label(en = "Second angle", ja = "2つ目の角度"),
        min = 0.0,
        max = 360.0,
        default = 210.0
    )]
    second_angle: f64,
    #[field(
        label(en = "Second distance", ja = "2つ目の距離"),
        min = 0.0,
        max = 200.0,
        default = 50.0
    )]
    second_distance: f64,
    #[field(
        label(en = "Second size", ja = "2つ目のサイズ"),
        min = 10.0,
        max = 200.0,
        default = 100.0
    )]
    second_size: f64,
    #[field(label(en = "Second seed", ja = "2つ目のシード"))]
    second_seed: Seed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum BodyShape {
    #[label(en = "Ellipse", ja = "楕円")]
    Ellipse,
    #[label(en = "Rounded rectangle", ja = "角丸四角")]
    RoundedRectangle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum TailShape {
    #[label(en = "Triangle", ja = "三角")]
    Triangle,
    #[label(en = "Curly A", ja = "丸めA")]
    CurlyA,
    #[label(en = "Curly B", ja = "丸めB")]
    CurlyB,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum TailSizing {
    #[label(en = "Fixed", ja = "固定")]
    Fixed,
    #[label(en = "Scaled", ja = "伸縮")]
    Scaled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum BorderStyle {
    #[label(en = "None", ja = "なし")]
    None,
    #[label(en = "Solid", ja = "通常")]
    Solid,
    #[label(en = "Dashed", ja = "破線")]
    Dashed,
    #[label(en = "Dotted", ja = "点線")]
    Dotted,
    #[label(en = "Double", ja = "二重線")]
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum FillStyle {
    #[label(en = "None", ja = "なし")]
    None,
    #[label(en = "Filled", ja = "あり")]
    Solid,
}

const BODY_WITHOUT_FRAME: Rect = Rect {
    left: 0.,
    top: 0.,
    right: 160.,
    bottom: 100.,
};
const NATURAL_ROUNDS: i32 = 24;
const LONGEST_TAIL_PART: f64 = 0.5;
const WIDEST_TAIL_PART: f64 = 0.4;
const WIDEST_BORDER_PART: f64 = 0.4;
const WIDEST_MARGIN: f64 = 2.;
const MARGIN_PART: f64 = 0.02;
fn nothing_to_draw() -> Message {
    Message::new()
        .en("The border style and the fill cannot both be None. Choose one of them.")
        .ja("枠線の種類と塗りの両方を「なし」にはできません。どちらかを選んでください。")
}

impl Draw for DoubleBalloon {
    fn draw(&self) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(self.natural_frame()))
    }

    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(Rect {
            left: 0.,
            top: 0.,
            right: frame.width(),
            bottom: frame.height(),
        }))
    }
}

impl DoubleBalloon {
    fn check(&self) -> Result<(), Invalid> {
        if self.border_style == BorderStyle::None && self.fill_style == FillStyle::None {
            return Err(Invalid::field(Self::FIELD.border_style, nothing_to_draw())
                .and(Invalid::field(Self::FIELD.fill_style, nothing_to_draw())));
        }
        Ok(())
    }

    fn svg(&self, frame: Rect) -> String {
        const WAVES: [f64; 5] = [2., 3., 4., 5., 6.];
        let mut random = Random::new(self.seed.0);
        let noises = [
            Noise::new(WAVES, &mut random),
            Noise::new(WAVES, &mut Random::new(self.second_seed.0)),
        ];
        let widest = self.widest_border(frame.short_side());
        let area = frame.inset(self.margin(frame.short_side()));
        let wobble = Wobble {
            noises: &noises,
            amount: self.wobble,
        };
        let shape = Shape::new(area, &self.pair(self.tail_in(frame, area)), &wobble);
        let outline = shape.outline();
        let fill = self.fill(&outline);
        let border = self.border(&outline, widest, &mut random);
        let (width, height) = (frame.width(), frame.height());
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">{fill}{border}</svg>"#
        )
    }

    fn pair(&self, tail: Tail) -> Pair {
        Pair {
            kind: self.body_kind(),
            tail,
            second: Second {
                direction: Point::at_angle(self.second_angle.to_radians(), 1.),
                distance: self.second_distance / 100.,
                size: self.second_size / 100.,
            },
        }
    }

    /// Returns the frame of the picture without a frame from the app. The first body is 160
    /// by 100, and the frame grows for the tail and the second body.
    fn natural_frame(&self) -> Rect {
        let around = |tail: &Tail| self.pair(*tail).around(BODY_WITHOUT_FRAME);
        let mut tail = self.entered_tail();
        for _ in 0..NATURAL_ROUNDS {
            let longest = around(&tail).extent(tail.direction) * LONGEST_TAIL_PART;
            let length = self.tail_length.min(longest);
            if length == tail.length {
                break;
            }
            tail.length = length;
        }
        tail.width = tail
            .width
            .min(around(&tail).short_side() * WIDEST_TAIL_PART);
        let area = around(&tail);
        let mut margin = 0.;
        for _ in 0..NATURAL_ROUNDS {
            margin = self.margin(area.short_side() + 2. * margin);
        }
        Rect {
            left: 0.,
            top: 0.,
            right: area.width() + 2. * margin,
            bottom: area.height() + 2. * margin,
        }
    }

    /// Returns the tail for the frame. It is never longer than a half of the area in its
    /// direction.
    fn tail_in(&self, frame: Rect, area: Rect) -> Tail {
        let mut tail = self.entered_tail();
        if self.tail_sizing == TailSizing::Scaled {
            let natural = self.natural_frame();
            let scale = |vector: Point| {
                Point::new(
                    vector.x * frame.width() / natural.width(),
                    vector.y * frame.height() / natural.height(),
                )
            };
            let along = scale(tail.direction * tail.length);
            tail.direction = along.unit();
            tail.length = along.length();
            tail.width = scale(tail.direction.turned() * tail.width).length();
        }
        tail.length = tail
            .length
            .min(area.extent(tail.direction) * LONGEST_TAIL_PART);
        tail.width = tail.width.min(area.short_side() * WIDEST_TAIL_PART);
        tail
    }

    fn entered_tail(&self) -> Tail {
        Tail::new(
            Point::at_angle(self.tail_angle.to_radians(), 1.),
            self.tail_length,
            self.tail_width,
            match self.tail_shape {
                TailShape::Triangle => Bend::Straight,
                TailShape::CurlyA => Bend::Counterclockwise,
                TailShape::CurlyB => Bend::Clockwise,
            },
        )
    }

    fn body_kind(&self) -> Kind {
        match self.body_shape {
            BodyShape::Ellipse => Kind::Ellipse,
            BodyShape::RoundedRectangle => Kind::RoundedRectangle {
                radius: self.corner_radius,
            },
        }
    }

    fn widest_border(&self, short_side: f64) -> f64 {
        self.border_width.min(short_side * WIDEST_BORDER_PART)
    }

    fn margin(&self, short_side: f64) -> f64 {
        let margin = (short_side * MARGIN_PART).min(WIDEST_MARGIN);
        match self.border_style {
            BorderStyle::None => margin,
            _ => margin + self.widest_border(short_side) / 2.,
        }
    }

    fn fill(&self, outline: &[Ring]) -> String {
        match self.fill_style {
            FillStyle::None => String::new(),
            FillStyle::Solid => {
                let path: String = outline.iter().map(polygon).collect();
                filled(&path, self.fill_color)
            }
        }
    }

    fn border(&self, outline: &[Ring], widest: f64, random: &mut Random) -> String {
        let mut width = || Width::new(widest, self.width_wobble, random);
        let outer = width();
        let length = |ring: &Ring| ring.distances()[ring.points().len()];
        let whole: f64 = outline.iter().map(length).sum();
        let along = |draw: fn(&Line) -> String| -> String {
            outline
                .iter()
                .map(|ring| {
                    let most_marks = MOST_MARKS * length(ring) / whole.max(1e-12);
                    draw(&Line::new(ring, &outer, most_marks))
                })
                .collect()
        };
        let paths = match self.border_style {
            BorderStyle::None => vec![],
            BorderStyle::Solid => vec![along(|line| line.solid())],
            BorderStyle::Dashed => vec![along(|line| line.dashes())],
            BorderStyle::Dotted => vec![along(|line| line.dots())],
            BorderStyle::Double => {
                let inner = width();
                let inside = inset::inset(outline, widest * 2.)
                    .iter()
                    .map(|trace| line::open(trace, &inner))
                    .collect();
                vec![along(|line| line.solid()), inside]
            }
        };
        paths
            .iter()
            .filter(|path| !path.is_empty())
            .map(|path| filled(path, self.border_color))
            .collect()
    }
}

fn polygon(ring: &Ring) -> String {
    let mut path = String::new();
    for (index, point) in ring.points().iter().enumerate() {
        push_point(&mut path, if index == 0 { 'M' } else { 'L' }, *point);
    }
    path.push('Z');
    path
}

fn filled(path: &str, color: Color) -> String {
    let color = color.hex();
    format!(r##"<path d="{path}" fill="#{color}"/>"##)
}

export!(DoubleBalloon);

#[cfg(test)]
mod tests;
