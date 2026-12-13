mod support;

use serde_json::{Value, json};
use support::{Drawing, draw, panel, run};

const ROUNDED_SIDE_PANEL: &str = "M20 20 L120 20 C230 20 320 110 320 220 L320 520 L20 520 Z";
const OPEN_TOP_SIDE_PANEL: &str = "M20 20 L20 320 L220 320 L220 20";
const POCKET: &str = "M400 20 L510 20 L510 157 L400 157 Z";

mod seam_allowance {
    use super::*;

    #[test]
    fn pocket_gets_a_cutting_line_10_mm_outside_its_seam_line() {
        let drawing = draw(&[panel(POCKET), seam_allowance(10)]).unwrap();

        assert_eq!(drawing.contents("Piece"), ["Seam line", "Cutting line"]);
        assert_eq!(drawing.size("Seam line"), [110.0, 137.0]);
        assert_eq!(drawing.size("Cutting line"), [130.0, 157.0]);
        assert_eq!(drawing.find("Cutting line")["fill"], "None");
    }

    #[test]
    fn rounded_panel_gets_the_same_allowance_on_every_side() {
        let drawing = draw(&[panel(ROUNDED_SIDE_PANEL), seam_allowance(10)]).unwrap();

        assert_eq!(drawing.size("Cutting line"), [320.0, 520.0]);
    }

    #[test]
    fn several_selected_pieces_each_get_their_own() {
        let drawing = draw(&[
            panel(POCKET),
            panel(ROUNDED_SIDE_PANEL),
            select_all(),
            seam_allowance(10),
        ])
        .unwrap();

        assert_eq!(drawing.all("Piece").len(), 2);
        assert_eq!(drawing.all("Cutting line").len(), 2);
    }

    #[test]
    fn piece_takes_the_name_of_its_shape() {
        let rename =
            json!({"command": "object.setProps", "params": {"id": 2, "name": "Front pocket"}});

        let drawing = draw(&[panel(POCKET), rename, seam_allowance(10)]).unwrap();

        assert_eq!(
            drawing.contents("Front pocket"),
            ["Seam line", "Cutting line"]
        );
    }

    #[test]
    fn running_again_on_a_piece_replaces_its_cutting_line() {
        let drawing = draw(&[
            panel(POCKET),
            seam_allowance(10),
            select_all(),
            seam_allowance(15),
        ])
        .unwrap();

        assert_eq!(drawing.contents("Piece"), ["Seam line", "Cutting line"]);
        assert_eq!(drawing.size("Cutting line"), [140.0, 167.0]);
    }

    #[test]
    fn open_shape_is_refused() {
        let error = draw(&[panel(OPEN_TOP_SIDE_PANEL), seam_allowance(10)])
            .err()
            .unwrap();

        assert!(error.contains("Close the shape first"), "{error}");
    }
}

mod gusset {
    use super::*;

    #[test]
    fn strip_is_as_long_as_the_rounded_panels_seam_line() {
        let drawing = draw(&[panel(ROUNDED_SIDE_PANEL), gusset(60, 10)]).unwrap();

        assert_eq!(drawing.size("Gusset seam"), [1514.0, 60.0]);
        assert_eq!(drawing.size("Gusset cut"), [1534.0, 80.0]);
    }

    #[test]
    fn segment_lengths_follow_the_seam_line_from_its_first_point() {
        let drawing = draw(&[panel(ROUNDED_SIDE_PANEL), gusset(60, 10)]).unwrap();

        assert_eq!(
            lengths(&drawing),
            ["100 mm", "314 mm", "300 mm", "300 mm", "500 mm"]
        );
    }

    #[test]
    fn closed_panel_and_its_strip_share_numbers_and_the_strip_joins_at_point_one() {
        let drawing = draw(&[panel(ROUNDED_SIDE_PANEL), gusset(60, 10)]).unwrap();

        assert_eq!(drawing.contents("Panel numbers"), ["1", "2", "3", "4", "5"]);
        assert_eq!(numbers(&drawing), ["1", "2", "3", "4", "5", "1"]);
    }

    #[test]
    fn strip_runs_around_three_sides_of_a_panel_with_an_open_top() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(80, 10)]).unwrap();

        assert_eq!(drawing.size("Gusset seam"), [800.0, 80.0]);
        assert_eq!(numbers(&drawing), ["1", "2", "3", "4"]);
    }

    #[test]
    fn strip_lies_40_mm_below_the_panel_with_a_length_in_the_middle_of_each_side() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(80, 10)]).unwrap();

        assert_eq!(
            drawing.points("Gusset seam"),
            [[20.0, 360.0], [820.0, 360.0], [820.0, 440.0], [20.0, 440.0]]
        );
        let middle_of = |length: &str| -> Vec<[f64; 2]> {
            let labels = drawing.centres("Gusset").into_iter();
            labels
                .filter(|(name, _)| *name == length)
                .map(|(_, centre)| centre.map(f64::round))
                .collect()
        };
        assert_eq!(middle_of("300 mm"), [[170.0, 400.0], [670.0, 400.0]]);
        assert_eq!(middle_of("200 mm"), [[420.0, 400.0]]);
    }

    #[test]
    fn notches_cross_the_allowance_on_both_edges_of_the_strip() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(80, 10)]).unwrap();

        assert_eq!(
            drawing.lines("Gusset notches"),
            [
                [[320.0, 350.0], [320.0, 360.0]],
                [[320.0, 440.0], [320.0, 450.0]],
                [[520.0, 350.0], [520.0, 360.0]],
                [[520.0, 440.0], [520.0, 450.0]],
            ]
        );
    }

    #[test]
    fn two_points_drawn_almost_on_top_of_each_other_count_as_one() {
        let doubled_corner = "M0 0 L0 100 L0.005 100 L100 100 L100 0";
        let half_millimetre_step = "M0 0 L0 100 L0.5 100 L100 100 L100 0";

        let doubled = draw(&[panel(doubled_corner), gusset(60, 10)]).unwrap();
        let step = draw(&[panel(half_millimetre_step), gusset(60, 10)]).unwrap();

        assert_eq!(lengths(&doubled), ["100 mm", "100 mm", "100 mm"]);
        assert_eq!(lengths(&step), ["100 mm", "0.5 mm", "99.5 mm", "100 mm"]);
    }

    #[test]
    fn number_at_the_end_of_a_slit_sits_on_its_point() {
        let panel_with_a_slit = "M0 0 L100 0 L100 100 L50 100 L50 50 L50 100 L0 100 Z";

        let drawing = draw(&[panel(panel_with_a_slit), gusset(60, 10)]).unwrap();

        let (name, [x, y]) = drawing.centres("Panel numbers")[4];
        assert_eq!(name, "5");
        assert!((x - 50.0).abs() < 1.0 && (y - 50.0).abs() < 1.0);
    }

    #[test]
    fn numbers_are_inside_the_panel_next_to_their_points() {
        let drawn_backwards = "M220 20 L220 320 L20 320 L20 20";
        let numbers = |shape| -> Vec<_> {
            let drawing = draw(&[panel(shape), gusset(80, 10)]).unwrap();
            let centres = drawing.centres("Panel numbers").into_iter();
            centres.map(|(_, centre)| centre.map(f64::round)).collect()
        };

        assert_eq!(
            numbers(OPEN_TOP_SIDE_PANEL),
            [[28.0, 20.0], [26.0, 314.0], [214.0, 314.0], [212.0, 20.0]]
        );
        assert_eq!(
            numbers(drawn_backwards),
            [[212.0, 20.0], [214.0, 314.0], [26.0, 314.0], [28.0, 20.0]]
        );
    }

    #[test]
    fn strip_without_seam_allowance_has_only_a_seam_line() {
        let drawing = draw(&[panel(ROUNDED_SIDE_PANEL), gusset(60, 0)]).unwrap();

        assert_eq!(drawing.size("Gusset seam"), [1514.0, 60.0]);
        assert!(drawing.all("Gusset cut").is_empty());
        assert!(drawing.all("Gusset notches").is_empty());
    }

    #[test]
    fn strips_numbers_are_under_its_top_edge_at_the_panels_points() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(80, 10)]).unwrap();

        let centres = drawing.centres("Gusset").into_iter();
        let numbers: Vec<_> = centres
            .filter(|(name, _)| name.parse::<u32>().is_ok())
            .map(|(_, centre)| centre.map(f64::round))
            .collect();
        assert_eq!(
            numbers,
            [
                [24.0, 364.0],
                [320.0, 364.0],
                [520.0, 364.0],
                [816.0, 364.0]
            ]
        );
    }

    #[test]
    fn length_label_shrinks_to_fit_a_short_side() {
        let panel_with_a_short_side = "M0 0 L0 100 L10 100 L10 0";

        let drawing = draw(&[panel(panel_with_a_short_side), gusset(60, 10)]).unwrap();

        let [width, _] = drawing.size("10 mm");
        assert!((5.0..10.0).contains(&width), "{width}");
    }

    #[test]
    fn labels_shrink_on_a_narrow_strip() {
        let wide = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(60, 10)]).unwrap();
        let narrow = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(12, 10)]).unwrap();

        let [wide, narrow] = [wide, narrow].map(|drawing| drawing.size("200 mm")[0]);
        assert!((0.5..0.65).contains(&(narrow / wide)), "{narrow} of {wide}");
    }

    #[test]
    fn piece_with_seam_allowance_is_measured_along_its_seam_line() {
        let drawing = draw(&[
            panel(ROUNDED_SIDE_PANEL),
            seam_allowance(10),
            select_all(),
            gusset(60, 10),
        ])
        .unwrap();

        assert_eq!(drawing.size("Gusset seam"), [1514.0, 60.0]);
        assert_eq!(drawing.contents("Piece"), ["Seam line", "Cutting line"]);
    }

    #[test]
    fn two_selected_panels_are_refused() {
        let error = draw(&[
            panel(ROUNDED_SIDE_PANEL),
            panel(POCKET),
            select_all(),
            gusset(60, 10),
        ])
        .err()
        .unwrap();

        assert!(error.contains("Select one panel"), "{error}");
    }
}

#[test]
fn shape_drawn_afterwards_keeps_the_chosen_fill() {
    let red_fill = json!({"command": "paint.setFill", "params": {"color": "#ff0000"}});
    let shape =
        json!({"command": "shape.rectangle", "params": {"x": 0, "y": 0, "width": 9, "height": 9}});

    let drawing = draw(&[
        red_fill,
        panel(POCKET),
        seam_allowance(10),
        select_all(),
        gusset(60, 10),
        shape,
    ])
    .unwrap();

    assert_eq!(drawing.find("<Rectangle>")["fill"], "#ff0000");
}

fn seam_allowance(allowance: u32) -> Value {
    run("seam_allowance", json!({"allowance": allowance}))
}

fn gusset(width: u32, allowance: u32) -> Value {
    run("gusset", json!({"width": width, "allowance": allowance}))
}

fn select_all() -> Value {
    json!({"command": "select.all"})
}

fn lengths(drawing: &Drawing) -> Vec<&str> {
    drawing
        .contents("Gusset")
        .into_iter()
        .filter(|name| name.ends_with(" mm"))
        .collect()
}

fn numbers(drawing: &Drawing) -> Vec<&str> {
    drawing
        .contents("Gusset")
        .into_iter()
        .filter(|name| name.parse::<u32>().is_ok())
        .collect()
}
