use super::*;

const BORDER_STYLES: [BorderStyle; 5] = [
    BorderStyle::None,
    BorderStyle::Solid,
    BorderStyle::Dashed,
    BorderStyle::Dotted,
    BorderStyle::Double,
];
const BODY_SHAPES: [BodyShape; 2] = [BodyShape::Ellipse, BodyShape::RoundedRectangle];
const TAIL_SHAPES: [TailShape; 3] = [TailShape::Triangle, TailShape::CurlyA, TailShape::CurlyB];

fn balloon() -> DoubleBalloon {
    DoubleBalloon {
        body_shape: BodyShape::Ellipse,
        corner_radius: 16.,
        tail_shape: TailShape::Triangle,
        tail_angle: 0.,
        tail_length: 30.,
        tail_width: 24.,
        tail_sizing: TailSizing::Fixed,
        border_style: BorderStyle::Solid,
        border_width: 2.,
        width_wobble: 0.,
        border_color: Color::parse("000000").unwrap(),
        fill_style: FillStyle::Solid,
        fill_color: Color::parse("ffffff").unwrap(),
        wobble: 0.,
        seed: Seed(1),
        second_angle: 210.,
        second_distance: 50.,
        second_size: 100.,
        second_seed: Seed(2),
    }
}

fn frame(width: f64, height: f64) -> Rect {
    Rect {
        left: 0.,
        top: 0.,
        right: width,
        bottom: height,
    }
}

fn in_frame(balloon: &DoubleBalloon, width: f64, height: f64) -> String {
    balloon
        .draw_in_frame(Frame::new(width, height).unwrap())
        .unwrap()
}

fn tail_in(balloon: &DoubleBalloon, width: f64, height: f64) -> Tail {
    let frame = frame(width, height);
    balloon.tail_in(frame, frame.inset(balloon.margin(frame.short_side())))
}

fn is_small_and_finite(svg: &str) -> bool {
    !svg.contains("inf") && !svg.contains("NaN") && svg.len() < 1024 * 1024
}

// 枠線の種類ごとに、決まった数の線が描かれる。
#[test]
fn each_border_style_draws_its_number_of_lines() {
    for (border_style, lines) in BORDER_STYLES.into_iter().zip([0, 1, 1, 1, 2]) {
        let svg = DoubleBalloon {
            border_style,
            ..balloon()
        }
        .draw()
        .unwrap();

        assert_eq!(svg.matches(r##"fill="#000000""##).count(), lines);
        assert_eq!(svg.matches("<path").count(), lines + 1);
    }
}

// 塗りが「なし」のとき、枠線だけが描かれる。
#[test]
fn balloon_without_fill_draws_only_the_border() {
    let svg = DoubleBalloon {
        fill_style: FillStyle::None,
        ..balloon()
    }
    .draw()
    .unwrap();

    assert_eq!(svg.matches("<path").count(), 1);
    assert!(!svg.contains("#ffffff"));
}

// 枠線と塗りの色が、SVGに反映される。
#[test]
fn colors_appear_in_the_picture() {
    let svg = DoubleBalloon {
        border_color: Color::parse("ff0000").unwrap(),
        fill_color: Color::parse("00ff00").unwrap(),
        ..balloon()
    }
    .draw()
    .unwrap();

    assert!(svg.contains(r##"fill="#ff0000""##));
    assert!(svg.contains(r##"fill="#00ff00""##));
}

// 枠線も塗りも「なし」のとき、枠があってもなくても、両方のフィールドの検証エラーになる。
#[test]
fn balloon_without_border_and_fill_is_an_error_of_both_fields() {
    let nothing = DoubleBalloon {
        border_style: BorderStyle::None,
        fill_style: FillStyle::None,
        ..balloon()
    };
    let names = |invalid: Invalid| {
        invalid
            .errors()
            .iter()
            .map(|error| error.name.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(
        names(nothing.draw().unwrap_err()),
        ["border_style", "fill_style"]
    );
    assert!(
        nothing
            .draw_in_frame(Frame::new(300., 200.).unwrap())
            .is_err()
    );
}

// 同じ値からは同じSVGができ、ゆらぎがあるとシードごとに違うSVGになる。
#[test]
fn same_values_give_the_same_picture_and_another_seed_gives_another() {
    let wobbly = |seed| {
        DoubleBalloon {
            wobble: 1.,
            width_wobble: 1.,
            seed: Seed(seed),
            ..balloon()
        }
        .draw()
        .unwrap()
    };

    assert_eq!(wobbly(42), wobbly(42));
    assert_ne!(wobbly(42), wobbly(43));
}

// 本体の形としっぽの形は、どの組み合わせでも違う絵になる。
#[test]
fn each_body_and_tail_shape_gives_another_picture() {
    let mut pictures = Vec::new();
    for body_shape in BODY_SHAPES {
        for tail_shape in TAIL_SHAPES {
            pictures.push(
                DoubleBalloon {
                    body_shape,
                    tail_shape,
                    ..balloon()
                }
                .draw()
                .unwrap(),
            );
        }
    }

    for (index, picture) in pictures.iter().enumerate() {
        assert!(!pictures[index + 1..].contains(picture));
    }
}

// 枠がないとき、1つ目の本体は160×100で、しっぽと2つ目の本体の分だけ絵が広がる。
#[test]
fn picture_without_a_frame_grows_for_the_tail_and_the_second_body() {
    let natural = balloon().natural_frame();

    assert!((natural.width() - 254.8).abs() < 0.5);
    assert!((natural.height() - 139.9).abs() < 0.5);
    let down = DoubleBalloon {
        tail_angle: 90.,
        ..balloon()
    }
    .natural_frame();
    assert!((down.width() - 224.8).abs() < 0.5);
    assert!((down.height() - 169.9).abs() < 0.5);
}

// 枠がないときの絵は、その大きさの枠の絵と同じである。
#[test]
fn picture_without_a_frame_is_the_one_of_its_own_frame() {
    for tail_sizing in [TailSizing::Fixed, TailSizing::Scaled] {
        let balloon = DoubleBalloon {
            tail_sizing,
            ..balloon()
        };
        let natural = balloon.natural_frame();

        assert_eq!(
            balloon.draw().unwrap(),
            in_frame(&balloon, natural.width(), natural.height())
        );
    }
}

// 枠があるとき、SVGは枠と同じ大きさになる。小数の大きさでも同じである。
#[test]
fn picture_in_a_frame_has_the_size_of_the_frame() {
    let svg = in_frame(&balloon(), 300.25, 40.);

    assert!(svg.contains(r#"width="300.25" height="40" viewBox="0 0 300.25 40""#));
}

// 固定のしっぽは、枠の大きさによらず、入力した長さと幅のままである。
#[test]
fn fixed_tail_keeps_its_length_and_width_in_any_frame() {
    for (width, height) in [(200., 120.), (800., 300.), (300., 900.)] {
        let tail = tail_in(&balloon(), width, height);

        assert_eq!((tail.length, tail.width), (30., 24.));
    }
}

// 伸縮のしっぽは、枠がないときの絵に対する枠の縦横の比で、伸び縮みする。
#[test]
fn scaled_tail_follows_the_ratio_of_the_frame() {
    let scaled = DoubleBalloon {
        tail_sizing: TailSizing::Scaled,
        tail_angle: 90.,
        ..balloon()
    };
    let natural = scaled.natural_frame();
    let tail = tail_in(&scaled, natural.width() * 3., natural.height() * 2.);

    assert!((tail.length - 60.).abs() < 1e-9);
    assert!((tail.width - 72.).abs() < 1e-9);
    assert!(tail.direction.distance(Point::new(0., 1.)) < 1e-9);
}

// 伸縮のしっぽを斜めに向けると、横長の枠では向きも横へ寝る。
#[test]
fn scaled_tail_turns_with_a_wide_frame() {
    let scaled = DoubleBalloon {
        tail_sizing: TailSizing::Scaled,
        tail_angle: 45.,
        ..balloon()
    };
    let natural = scaled.natural_frame();
    let tail = tail_in(&scaled, natural.width() * 4., natural.height());

    assert!(tail.direction.x > 3.9 * tail.direction.y);
}

// 小さい枠では、しっぽの長さは向きの方の広がりの半分まで、幅は短い辺の4割までになる。
#[test]
fn tail_shrinks_in_a_small_frame() {
    let long = DoubleBalloon {
        tail_length: 10_000.,
        tail_width: 10_000.,
        ..balloon()
    };
    let tail = tail_in(&long, 100., 40.);
    let margin = long.margin(40.);

    assert!((tail.length - (100. - 2. * margin) / 2.).abs() < 1e-9);
    assert!((tail.width - (40. - 2. * margin) * 0.4).abs() < 1e-9);
}

// とても長いしっぽでも、枠がないときの絵は、本体の大きさに見合う大きさで止まる。
#[test]
fn picture_without_a_frame_stays_small_for_a_very_long_tail() {
    let natural = DoubleBalloon {
        tail_length: 10_000.,
        ..balloon()
    }
    .natural_frame();

    assert!(natural.width() < 600. && natural.height() < 200.);
}

// 範囲の端の値をどう組み合わせても、枠がなければ、無限大やNaNのない小さなSVGになる。
#[test]
fn every_mix_of_extreme_values_gives_a_small_finite_picture() {
    for border_style in BORDER_STYLES {
        for body_shape in BODY_SHAPES {
            for tail_shape in TAIL_SHAPES {
                for (low, high) in [(true, false), (false, true), (true, true)] {
                    let pick = |least: f64, most: f64| if low { least } else { most };
                    let svg = DoubleBalloon {
                        border_style,
                        body_shape,
                        tail_shape,
                        corner_radius: pick(0., 10_000.),
                        tail_angle: if high { 360. } else { 135. },
                        tail_length: pick(1., 10_000.),
                        tail_width: if high { 10_000. } else { 1. },
                        border_width: pick(0.5, 10_000.),
                        width_wobble: pick(0., 1.),
                        wobble: if high { 1. } else { 0. },
                        seed: Seed(if high { u32::MAX } else { 0 }),
                        ..balloon()
                    }
                    .draw()
                    .unwrap();

                    assert!(is_small_and_finite(&svg));
                }
            }
        }
    }
}

// どの枠でも、範囲の端の値から、無限大やNaNのない、1MiB未満の、いつも同じSVGになる。
#[test]
fn every_frame_gives_the_same_small_finite_picture() {
    for (width, height) in [
        (1., 1.),
        (16384., 1.),
        (1., 16384.),
        (16384., 16384.),
        (123.45, 67.89),
    ] {
        for border_style in BORDER_STYLES {
            for body_shape in BODY_SHAPES {
                for tail_shape in TAIL_SHAPES {
                    for (high, tail_sizing) in
                        [(false, TailSizing::Fixed), (true, TailSizing::Scaled)]
                    {
                        let pick = |least: f64, most: f64| if high { most } else { least };
                        let balloon = DoubleBalloon {
                            border_style,
                            body_shape,
                            tail_shape,
                            tail_sizing,
                            corner_radius: pick(0., 10_000.),
                            tail_angle: pick(0., 250.),
                            tail_length: pick(1., 10_000.),
                            tail_width: pick(1., 10_000.),
                            border_width: pick(0.5, 10_000.),
                            width_wobble: pick(0., 1.),
                            wobble: pick(0., 1.),
                            ..balloon()
                        };
                        let svg = in_frame(&balloon, width, height);

                        assert!(is_small_and_finite(&svg));
                        assert_eq!(svg, in_frame(&balloon, width, height));
                    }
                }
            }
        }
    }
}

fn pictures_of_each_choice(balloon: impl Fn(BodyShape, TailShape) -> DoubleBalloon) -> Vec<String> {
    BODY_SHAPES
        .into_iter()
        .flat_map(|body| TAIL_SHAPES.map(|tail| balloon(body, tail).draw().unwrap()))
        .collect()
}

// 2つ目の角度、距離、サイズを変えると、どの形でも、絵が変わる。
#[test]
fn each_value_of_the_second_balloon_changes_the_picture() {
    let plain = pictures_of_each_choice(|body_shape, tail_shape| DoubleBalloon {
        body_shape,
        tail_shape,
        ..balloon()
    });
    for (second_angle, second_distance, second_size) in
        [(100., 50., 100.), (210., 70., 100.), (210., 50., 60.)]
    {
        let changed = pictures_of_each_choice(|body_shape, tail_shape| DoubleBalloon {
            body_shape,
            tail_shape,
            second_angle,
            second_distance,
            second_size,
            ..balloon()
        });

        assert!(plain.iter().zip(&changed).all(|(one, other)| one != other));
    }
}

// 2つ目のシードは、2つ目の本体の輪郭のゆらぎだけを変える。
#[test]
fn second_seed_changes_only_the_outline_of_the_second_body() {
    let with = |second_seed, wobble| DoubleBalloon {
        second_seed: Seed(second_seed),
        wobble,
        ..balloon()
    };
    let shapes = |second_seed| {
        let balloon = with(second_seed, 1.);
        let area = frame(300., 200.);
        let noises =
            [1, second_seed].map(|seed| Noise::new([2., 3., 4., 5., 6.], &mut Random::new(seed)));
        Shape::new(
            area,
            &balloon.pair(balloon.entered_tail()),
            &Wobble {
                noises: &noises,
                amount: 1.,
            },
        )
    };

    assert_eq!(with(2, 0.).draw().unwrap(), with(3, 0.).draw().unwrap());
    assert_ne!(with(2, 1.).draw().unwrap(), with(3, 1.).draw().unwrap());
    assert_eq!(shapes(2).first.0, shapes(3).first.0);
    assert_ne!(shapes(2).second.0, shapes(3).second.0);
}

// 2つのフキダシのどの重なり方でも、どの枠でも、無限大やNaNのない小さなSVGになる。
#[test]
fn every_place_of_the_second_balloon_gives_a_small_finite_picture() {
    for (width, height) in [
        (1., 1.),
        (16384., 1.),
        (1., 16384.),
        (16384., 16384.),
        (300., 200.),
    ] {
        for border_style in [BorderStyle::Dashed, BorderStyle::Double] {
            for body_shape in BODY_SHAPES {
                for second_angle in [0., 33., 90., 180., 360.] {
                    for (second_distance, second_size) in [
                        (0., 100.),
                        (0., 10.),
                        (50., 200.),
                        (100., 100.),
                        (200., 200.),
                        (200., 10.),
                    ] {
                        for wobble in [0., 1.] {
                            let svg = in_frame(
                                &DoubleBalloon {
                                    border_style,
                                    body_shape,
                                    second_angle,
                                    second_distance,
                                    second_size,
                                    wobble,
                                    border_width: 0.5,
                                    second_seed: Seed(1),
                                    ..balloon()
                                },
                                width,
                                height,
                            );

                            assert!(is_small_and_finite(&svg));
                        }
                    }
                }
            }
        }
    }
}
