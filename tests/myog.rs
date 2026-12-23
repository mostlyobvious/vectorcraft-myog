mod support;

use serde_json::{Value, json};
use support::{Drawing, Point, centre, draw, panel, rounded_millimetres, run};

const ROUNDED_SIDE_PANEL: &str = "M20 20 L120 20 C230 20 320 110 320 220 L320 520 L20 520 Z";
const OPEN_TOP_SIDE_PANEL: &str = "M20 20 L20 320 L220 320 L220 20";
const POCKET: &str = "M400 20 L510 20 L510 157 L400 157 Z";

const BOWL: &str = "M0 0 L30 40 L110 40 L140 0";
const DART: &str = "M0 0 L5 200 L10 0";
const CLOSED_DART: &str = "M0 0 L5 200 L10 0 Z";
const DRILL_HOLE: &str = "M450 80 C450 77 452 75 455 75 C458 75 460 77 460 80 C460 83 458 85 455 85 C452 85 450 83 450 80 Z";
const FOLD_LINE: &str = "M410 60 L500 60";
const ARCHED_WITH_ONE_HANDLE: &str = "M0 200 L0 0 C80 0 80 80 80 80 L80 200";
// Quarter circles with a radius of 80 mm, around 0,80 and around 80,80.
const ARCHED: &str = "M0 200 L0 0 C44.18278 0 80 35.81722 80 80 L80 200";
const ARCHED_DRAWN_BACKWARDS: &str = "M80 200 L80 80 C80 35.81722 44.18278 0 0 0 L0 200";
const SHOULDER: &str = "M-60 200 L-60 80 L0 80 C0 35.81722 35.81722 0 80 0 L80 200";
const SHOULDER_DRAWN_BACKWARDS: &str = "M80 200 L80 0 C35.81722 0 0 35.81722 0 80 L-60 80 L-60 200";

mod materials {
    use super::*;

    #[test]
    fn two_cut_panels_keep_their_group_id_and_quantity_after_reopening() {
        let drawing = draw(&[
            panel("M20 20 L100 20 L100 200 L20 200 Z"),
            name(2, "Side x2"),
            seam_allowance(10),
        ])
        .unwrap();
        let id = &drawing.find("Side x2")["id"];
        assert_eq!(
            drawing.materials().unwrap(),
            json!({"parts":[{"id":id,"name":"Side","quantity":2,"area_mm2":20000.0,"seam_mm":520.0,"cut_mm":600.0}]})
        );
    }

    #[test]
    fn adding_an_allowance_to_a_named_outline_replaces_its_net_area() {
        let drawing = draw(&[
            panel("M20 20 L100 20 L100 200 L20 200 Z"),
            name(2, "Cut: Shell x2"),
            seam_allowance(10),
            panel("M30 30 L90 30 L90 190 L30 190 Z"),
            name(5, "Cut: Insert"),
            select_all(),
            json!({"command":"object.group"}),
        ])
        .unwrap();
        let materials = drawing.materials().unwrap();
        let parts = materials["parts"].as_array().unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0]["name"], "Shell");
        assert_eq!(parts[0]["area_mm2"], 20000.0);
        assert_eq!(parts[1]["name"], "Insert");
        assert_eq!(parts[1]["area_mm2"], 9600.0);
    }

    #[test]
    fn a_net_insert_and_two_zipper_runs_are_measured_separately() {
        let drawing = draw(&[
            panel("M10 10 L10 210 L110 210 L110 10 Z"),
            name(2, "Cut: Foam, \"soft\""),
            panel("M0 0 C0 60 60 60 60 0"),
            name(3, "Length: Zipper x2"),
            panel(FOLD_LINE),
            name(4, "Fold"),
        ])
        .unwrap();
        assert_eq!(
            drawing.materials().unwrap()["parts"],
            json!([
                {"id":2,"name":"Foam, \"soft\"","quantity":1,"area_mm2":20000.0,"cut_mm":600.0},
                {"id":3,"name":"Zipper","quantity":2,"length_mm":120.0}
            ])
        );
    }

    #[test]
    fn short_segments_count_toward_area_and_length_wherever_the_piece_sits() {
        let drawing = draw(&[
            panel("M0 0 L0.008 0 L80 0 L80 40 L0 40 Z"),
            name(2, "Cut: Front"),
            panel("M0 100 L0.008 100 L80 100 L80 140 L0 140 Z"),
            name(3, "Cut: Back"),
            panel("M0 200 L0.008 200 L80 200"),
            name(4, "Length: Tape"),
        ])
        .unwrap();
        let parts = &drawing.materials().unwrap()["parts"];
        for i in [0, 1] {
            assert_eq!(parts[i]["area_mm2"], 3200.0);
            assert_eq!(parts[i]["cut_mm"], 240.0);
        }
        assert_eq!(parts[2]["length_mm"], 80.0);
    }

    #[test]
    fn the_area_under_a_curve_does_not_depend_on_its_direction_or_location() {
        let drawing = draw(&[
            panel("M0 0 C0 60 60 60 60 0 Z"),
            name(2, "Cut: Flap"),
            panel("M260 100 C260 160 200 160 200 100 Z"),
            name(3, "Cut: Flap xsmall"),
        ])
        .unwrap();
        assert_eq!(
            drawing.materials().unwrap()["parts"],
            json!([
                {"id":2,"name":"Flap","quantity":1,"area_mm2":2160.0,"cut_mm":180.0},
                {"id":3,"name":"Flap xsmall","quantity":1,"area_mm2":2160.0,"cut_mm":180.0}
            ])
        );
    }

    #[test]
    fn both_halves_of_a_split_gusset_include_their_join_allowances() {
        let drawing = draw(&[
            panel(OPEN_TOP_SIDE_PANEL),
            run("gusset", json!({"split":3})),
        ])
        .unwrap();
        let parts = &drawing.materials().unwrap()["parts"];
        assert_eq!(parts[0]["area_mm2"], 41600.0);
        assert_eq!(parts[1]["area_mm2"], 25600.0);
        assert_eq!(parts[1]["name"], "Gusset 2");
    }

    #[test]
    fn a_gusset_without_an_allowance_is_cut_on_the_seam() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(60, 0)]).unwrap();
        let part = &drawing.materials().unwrap()["parts"][0];
        assert_eq!(part["area_mm2"], 48000.0);
        assert_eq!(part["seam_mm"], 1720.0);
        assert_eq!(part["cut_mm"], 1720.0);
    }

    #[test]
    fn a_gusset_given_its_allowance_later_is_measured_along_its_new_cutting_line() {
        let drawing = draw(&[
            panel(POCKET),
            gusset(60, 0),
            select_all(),
            seam_allowance(10),
        ])
        .unwrap();
        let parts = &drawing.materials().unwrap()["parts"];
        assert_eq!(parts[1]["name"], "Gusset");
        assert_eq!(parts[1]["area_mm2"], 41120.0);
        assert_eq!(parts[1]["seam_mm"], 1108.0);
        assert_eq!(parts[1]["cut_mm"], 1188.0);
    }

    #[test]
    fn an_incomplete_cut_list_is_not_a_zero_cost_estimate() {
        for (shape, label, reason) in [
            (POCKET, "Guide", "No MYOG pieces"),
            (POCKET, "Cut: Side x0", "positive whole"),
            (FOLD_LINE, "Cut: Foam", "Close each"),
            ("M0 0 L0 0", "Length: Tape", "continuous outline"),
            (POCKET, "Seam line", "missing its cutting line"),
            (POCKET, "Cutting line", "missing its seam line"),
        ] {
            let drawing = draw(&[panel(shape), name(2, label)]).unwrap();
            let error = drawing.materials().unwrap_err();
            assert!(error.contains(reason), "{error}");
        }
    }
}

mod match_marks {
    use super::*;

    const ARC: &str = "M0 0 C0 60 60 60 60 0";
    const STRIP: &str = "M0 100 L30 100 L120 100";

    fn mark(a: &str, b: &str, params: Value) -> Result<Drawing, String> {
        draw(&[
            panel(a),
            name(2, "Panel"),
            panel(b),
            name(3, "Strip"),
            select_all(),
            run("match_marks", params),
        ])
    }

    #[test]
    fn a_120_mm_curve_and_strip_share_numbers_at_50_and_100_mm() {
        let drawing = mark(ARC, STRIP, json!({})).unwrap();
        assert_eq!(
            drawing.lines("Ticks A"),
            vec![
                vec![[20.3, 42.8], [21.6, 40.1]],
                vec![[57.4, 19.8], [54.5, 18.9]]
            ]
        );
        assert_eq!(
            drawing.lines("Ticks B"),
            vec![
                vec![[50., 100.], [50., 97.]],
                vec![[100., 100.], [100., 97.]]
            ]
        );
        assert_eq!(drawing.contents("Matched marks A"), ["1", "2", "Ticks A"]);
        assert_eq!(drawing.contents("Matched marks B"), ["1", "2", "Ticks B"]);
        assert_eq!(drawing.points("Panel"), [[0., 0.], [60., 0.]]);
        assert_eq!(
            drawing.points("Strip"),
            [[0., 100.], [30., 100.], [120., 100.]]
        );
    }

    #[test]
    fn a_longer_backwards_strip_keeps_the_extra_length_after_the_last_pair() {
        let drawing = mark(
            STRIP,
            "M170 40 L95 40 L0 40",
            json!({"spacing":40,"reverse":true}),
        )
        .unwrap();
        assert_eq!(
            drawing.points("Ticks A"),
            [[40., 100.], [40., 97.], [80., 100.], [80., 97.]]
        );
        assert_eq!(
            drawing.centres("Matched marks B")[..2],
            [("2", [80., 47.]), ("1", [40., 47.])]
        );
    }

    #[test]
    fn a_one_handle_curve_matches_its_reversed_copy_from_the_join_onwards() {
        let drawing = mark(
            "M0 0 L49.9 0 C49.9 0 49.9 100 149.9 100",
            "M149.9 300 C49.9 300 49.9 200 49.9 200 L0 200",
            json!({"reverse":true}),
        )
        .unwrap();
        let starts = |name| {
            drawing
                .lines(name)
                .into_iter()
                .map(|tick| tick[0])
                .collect::<Vec<_>>()
        };
        assert_eq!(
            starts("Ticks A"),
            [[49.9, 0.1], [61.6, 48.4], [94., 85.6], [141.4, 99.7]]
        );
        assert_eq!(
            starts("Ticks B"),
            [[141.4, 299.7], [94., 285.6], [61.6, 248.4], [49.9, 200.1]]
        );
    }

    #[test]
    fn a_clockwise_panel_has_marks_inside_even_at_a_corner() {
        let drawing = mark("M0 0 L50.003 0 L50.003 50 L0 50 Z", STRIP, json!({})).unwrap();
        assert_eq!(
            drawing.points("Ticks A"),
            [[50., 0.], [47.9, 2.1], [50., 50.], [47.9, 47.9]]
        );
    }

    #[test]
    fn no_pair_fits_when_the_shorter_seam_ends_at_the_first_mark() {
        let error = mark(ARC, "M0 80 L50.003 80", json!({})).err().unwrap();
        assert!(error.contains("shorter than both"));
    }

    #[test]
    fn a_pair_just_before_the_end_is_distinct_from_the_endpoint() {
        let drawing = mark(ARC, "M0 80 L50.02 80", json!({})).unwrap();
        let numbers: Vec<_> = drawing
            .all("1")
            .into_iter()
            .filter(|n| n["children"].is_array())
            .collect();
        assert_eq!(numbers.len(), 2);
        for number in numbers {
            assert_eq!(
                rounded_millimetres(number["bounds"]["width"].as_f64().unwrap()),
                6.
            );
        }
    }

    #[test]
    fn twenty_five_pairs_fit_on_two_curves() {
        let drawing = mark(
            "M0 0 C0 255 255 255 255 0",
            "M0 300 C0 555 255 555 255 300",
            json!({"spacing":20}),
        )
        .unwrap();
        assert_eq!(drawing.lines("Ticks A").len(), 25);
        assert_eq!(drawing.lines("Ticks B").len(), 25);
    }

    #[test]
    fn too_many_pairs_prompt_a_wider_spacing() {
        let error = mark("M0 0 L2100 0", "M0 30 L2100 30", json!({"spacing":10}))
            .err()
            .unwrap();
        assert!(error.contains("Increase the spacing"));
    }
}

mod compare_seams {
    use super::*;

    const A: &str = "M0 0 L80 0 L200 0";
    const B: &str = "M0 20 L30 20 L90 20 L200 20";

    fn compare(marks: &str, reverse: bool) -> Value {
        run("compare_seams", json!({"marks": marks, "reverse": reverse}))
    }

    #[test]
    fn matching_totals_hide_ten_millimetres_on_either_side_of_a_mark() {
        let drawing = draw(&[panel(A), panel(B), select_all(), compare("2:3", false)]).unwrap();
        assert_eq!(
            drawing.notice,
            "mm A 200.00, B 200.00 | B-A interval / cumulative | 2:3 +10.00/+10.00 | end -10.00/+0.00"
        );
    }

    #[test]
    fn reading_the_upper_line_backwards_keeps_its_point_numbers_after_reopening() {
        let saved = draw(&[
            panel("M0 0 L50 0 L100 0 L200 0"),
            name(2, "A"),
            panel("M210 20 L115 20 L60 20 L0 20"),
            name(3, "B"),
        ])
        .unwrap();
        let drawing = draw(&[
            json!({"command":"file.open","params":{"path":saved.file}}),
            select_all(),
            compare("2:3 3:2", true),
        ])
        .unwrap();
        assert_eq!(
            drawing.notice,
            "mm A 200.00, B 210.00 | B-A interval / cumulative | 2:3 +10.00/+10.00 | 3:2 +5.00/+15.00 | end -5.00/+10.00"
        );
        for path in ["A", "B"] {
            assert_eq!(drawing.points(path), saved.points(path));
        }
    }

    #[test]
    fn a_quarter_circle_is_longer_than_its_chord() {
        let drawing = draw(&[
            panel("M0 0 L80 80"),
            panel("M0 100 C44.18278 100 80 135.81722 80 180"),
            select_all(),
            run("compare_seams", json!({})),
        ])
        .unwrap();
        assert_eq!(
            drawing.notice,
            "mm A 113.14, B 125.68 | B-A interval / cumulative | end +12.54/+12.54"
        );
    }

    #[test]
    fn neither_cutting_lines_nor_alignment_marks_add_to_closed_seams() {
        let drawing = draw(&[
            panel("M0 0 L50 0 L50 50 L0 50 Z"),
            panel("M100 0 L160 0 L160 50 L100 50 Z"),
            select_all(),
            seam_allowance(10),
            select_all(),
            compare("2:2", false),
        ])
        .unwrap();
        assert_eq!(
            drawing.notice,
            "mm A 200.00, B 220.00 | B-A interval / cumulative | 2:2 +10.00/+10.00 | end +10.00/+20.00"
        );
        assert_eq!(drawing.all("Cutting line").len(), 2);
    }

    #[test]
    fn a_full_notice_keeps_the_final_interval_instead_of_truncating_it() {
        let check = |pairs| {
            draw(&[
                panel("M0 0 L20 0 L40 0 L60 0 L80 0 L100 0 L120 0 L140 0 L160 0 L200 0"),
                panel("M0 20 L30 20 L50 20 L70 20 L90 20 L110 20 L120 20 L140 20 L160 20 L200 20"),
                select_all(),
                compare(pairs, false),
            ])
        };
        let full = check("2:2 3:3 4:4 5:5 6:6 7:7 8:8").unwrap();
        let notice = full.notice.as_str().unwrap();
        assert_eq!(notice.len(), 200);
        assert!(notice.ends_with("end +0.00/+0.00"));
        let error = check("2:2 3:3 4:4 5:5 6:6 7:7 8:8 9:9").err().unwrap();
        assert!(error.contains("Compare fewer point pairs"));
    }

    #[test]
    fn comparing_requires_exactly_two_lines() {
        for lines in [vec![panel(A)], vec![panel(A), panel(B), panel(POCKET)]] {
            let steps = [lines, vec![select_all(), compare("", false)]].concat();
            assert!(
                draw(&steps)
                    .err()
                    .unwrap()
                    .contains("Select two seam lines")
            );
        }
    }

    #[test]
    fn each_interior_point_can_only_be_used_once_in_sewing_order() {
        for marks in ["2", "1:2", "2:4", "2:2 2:3", "2:2 3:2", "2:3 3:2"] {
            let error = draw(&[panel(B), panel(B), select_all(), compare(marks, false)])
                .err()
                .unwrap();
            assert!(
                error.contains("Enter interior point pairs"),
                "{marks}: {error}"
            );
        }
    }
}

mod seam_allowance {
    use super::*;

    #[test]
    fn pocket_gets_a_cutting_line_10_mm_outside_its_seam_line() {
        let drawing = draw(&[panel(POCKET), seam_allowance(10)]).unwrap();

        assert_eq!(drawing.contents("Piece"), ["Seam line", "Cutting line"]);
        assert_eq!(drawing.size("Seam line"), [110.0, 137.0]);
        assert_eq!(drawing.size("Cutting line"), [130.0, 157.0]);
    }

    #[test]
    fn plug_ins_own_menu_item_adds_the_allowance_too() {
        let own_menu_item = json!({
            "command": "plugin.run",
            "params": {"id": "gs.hraba.myog", "params": {"allowance": 10}},
        });

        let drawing = draw(&[panel(POCKET), own_menu_item]).unwrap();

        assert_eq!(drawing.size("Cutting line"), [130.0, 157.0]);
    }

    #[test]
    fn cutting_line_is_thin_and_grey_on_closed_and_open_shapes() {
        for shape in [POCKET, BOWL] {
            let drawing = draw(&[panel(shape), seam_allowance(10)]).unwrap();

            let cutting_line = drawing.find("Cutting line");
            assert_eq!(cutting_line["stroke"], "#bbbbbb");
            assert_eq!(cutting_line["strokeWidth"], 1.0);
            assert_eq!(cutting_line["fill"], "None");
        }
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
        let drawing = draw(&[panel(POCKET), name(2, "Front pocket"), seam_allowance(10)]).unwrap();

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
    fn a_wider_allowance_on_a_gusset_replaces_its_cutting_line_and_keeps_its_notches() {
        let drawing = draw(&[
            panel(POCKET),
            gusset(60, 10),
            select_all(),
            seam_allowance(15),
        ])
        .unwrap();

        let widths: Vec<_> = drawing
            .all("Cutting line")
            .into_iter()
            .map(|line| rounded_millimetres(line["bounds"]["width"].as_f64().unwrap()))
            .collect();
        assert_eq!(widths, [524.0, 140.0]);
        assert!(drawing.all("Gusset cut").is_empty());
        assert_eq!(drawing.lines("Gusset notches").len(), 6);
    }

    #[test]
    fn numbers_sticking_out_of_an_open_panel_are_left_alone() {
        let drawing = draw(&[
            panel(OPEN_TOP_SIDE_PANEL),
            gusset(60, 10),
            select_all(),
            seam_allowance(10),
        ])
        .unwrap();

        let widths: Vec<_> = drawing
            .all("Cutting line")
            .into_iter()
            .map(|line| rounded_millimetres(line["bounds"]["width"].as_f64().unwrap()))
            .collect();
        assert_eq!(widths, [820.0, 220.0]);
        assert_eq!(drawing.contents("Panel numbers"), ["1", "2", "3", "4"]);
        assert_eq!(drawing.all("Number circle").len(), 8);
    }

    #[test]
    fn open_side_is_the_bags_opening_and_gets_no_allowance() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), seam_allowance(10)]).unwrap();

        assert_eq!(
            drawing.points("Cutting line"),
            [[10.0, 20.0], [10.0, 330.0], [230.0, 330.0], [230.0, 20.0]]
        );
    }

    #[test]
    fn sloping_sides_keep_the_allowance_square_to_the_seam() {
        let drawing = draw(&[panel(BOWL), seam_allowance(10)]).unwrap();

        assert_eq!(
            drawing.points("Cutting line"),
            [[-12.5, 0.0], [25.0, 50.0], [115.0, 50.0], [152.5, 0.0]]
        );
    }

    #[test]
    fn curve_keeps_the_allowance_all_along_and_meets_the_next_sides() {
        for shape in [ARCHED, ARCHED_DRAWN_BACKWARDS] {
            let drawing = draw(&[panel(shape), seam_allowance(10)]).unwrap();

            let distances = drawing.distances_along_curves("Cutting line", [0.0, 80.0]);
            assert!(distances.len() > 4 && distances.iter().all(|d| *d == 90.0));
            let points = drawing.points("Cutting line");
            let corner_past_the_curves_end = [-10.0, -10.0];
            assert!(points.contains(&corner_past_the_curves_end), "{points:?}");
            assert!(points.contains(&[0.0, -10.0]), "{points:?}");
            assert!(points.contains(&[90.0, 80.0]), "{points:?}");
            assert!(points.windows(2).all(|p| p[0] != p[1]), "{points:?}");
        }
    }

    #[test]
    fn curve_without_a_handle_at_its_end_keeps_the_allowance_there() {
        let drawing = draw(&[panel(ARCHED_WITH_ONE_HANDLE), seam_allowance(10)]).unwrap();

        let points = drawing.points("Cutting line");
        assert!(points.contains(&[90.0, 80.0]), "{points:?}");
    }

    #[test]
    fn sides_that_barely_bend_get_a_single_point_at_the_bend() {
        let straight_sides = "M0 0 L0 100 L0.05 200 L100 200 L100 0";
        let curve_bending_out = "M0 200 L0 0 C44.18278 0 80 35.81722 80 80 L80.05 200";
        let curve_bending_in = "M0 200 L0 0 C44.18278 0 80 35.81722 80 80 L79.95 200";

        for (shape, bend) in [
            (straight_sides, [-10.0, 100.0]),
            (curve_bending_out, [90.0, 80.0]),
            (curve_bending_in, [90.0, 80.0]),
        ] {
            let drawing = draw(&[panel(shape), seam_allowance(10)]).unwrap();

            let points = drawing.points("Cutting line");
            let at_the_bend = points.iter().filter(|point| **point == bend);
            assert_eq!(at_the_bend.count(), 1, "{points:?}");
        }
    }

    #[test]
    fn slight_bend_still_gets_its_own_corner() {
        let bends_by_about_three_degrees = "M0 0 L0 100 L6 200 L100 200 L100 0";

        let drawing = draw(&[panel(bends_by_about_three_degrees), seam_allowance(10)]).unwrap();

        let points = drawing.points("Cutting line");
        assert!(points.contains(&[-10.0, 100.3]), "{points:?}");
    }

    #[test]
    fn curve_stops_where_its_cutting_line_meets_the_one_of_an_inner_corner() {
        for shape in [SHOULDER, SHOULDER_DRAWN_BACKWARDS] {
            let drawing = draw(&[panel(shape), seam_allowance(10)]).unwrap();

            let distances = drawing.distances_along_curves("Cutting line", [80.0, 80.0]);
            assert!(distances.len() > 4 && distances.iter().all(|d| *d == 90.0));
            let points = drawing.points("Cutting line");
            assert!(points.contains(&[-9.4, 70.0]), "{points:?}");
            assert!(!points.contains(&[-10.0, 80.0]), "{points:?}");
        }
    }

    #[test]
    fn narrow_tip_is_cut_straight_across_past_the_allowance() {
        let drawing = draw(&[panel(DART), seam_allowance(10)]).unwrap();

        assert_eq!(
            drawing.points("Cutting line"),
            [[-10.0, 0.0], [-4.7, 210.2], [14.7, 210.2], [20.0, 0.0]]
        );
    }

    #[test]
    fn narrow_tip_of_a_closed_shape_gets_the_full_allowance() {
        let drawing = draw(&[panel(CLOSED_DART), seam_allowance(10)]).unwrap();

        assert_eq!(drawing.size("Cutting line"), [30.0, 220.0]);
        let tip = drawing.distances_along_curves("Cutting line", [5.0, 200.0]);
        assert!(tip.iter().all(|distance| *distance >= 10.0), "{tip:?}");
    }

    #[test]
    fn corners_stay_pointed_unless_one_is_a_narrow_tip() {
        let triangle = "M0 0 L100 0 L50 100 Z";
        let narrow_notch = "M0 0 L48 0 L50 50 L52 0 L100 0 L100 100 L0 100 Z";

        for shape in [triangle, narrow_notch] {
            let drawing = draw(&[panel(shape), seam_allowance(10)]).unwrap();

            let curved = drawing.distances_along_curves("Cutting line", [0.0, 0.0]);
            assert!(curved.is_empty(), "{shape}: {curved:?}");
        }
    }

    #[test]
    fn marks_inside_a_piece_are_left_alone() {
        for mark in [DRILL_HOLE, FOLD_LINE] {
            let drawing = draw(&[
                panel(POCKET),
                panel(mark),
                name(3, "Mark"),
                select_all(),
                seam_allowance(10),
                select_all(),
                seam_allowance(15),
            ])
            .unwrap();

            assert_eq!(drawing.contents("Piece"), ["Seam line", "Cutting line"]);
            assert_eq!(drawing.size("Cutting line"), [140.0, 167.0]);
            assert_eq!(drawing.lines("Mark").len(), 1);
        }
    }

    #[test]
    fn mark_next_to_a_curved_side_is_inside_the_piece() {
        let hole_near_the_round_corner = "M270 100 L274 100 L274 104 L270 104 Z";

        let drawing = draw_together(&[ROUNDED_SIDE_PANEL, hole_near_the_round_corner]);

        assert_eq!(drawing.all("Cutting line").len(), 1);
    }

    #[test]
    fn slanted_sides_separate_marks_inside_from_pieces_outside() {
        let diamond = "M300 150 L400 200 L300 250 L200 200 Z";
        let just_inside = [
            "M300 155 L390 200 L300 245 L210 200 Z",
            "M357 179.5 L359.5 180.5 L355 180.5 Z",
        ];
        let just_outside = [
            "M355 172 L365 172 L365 176 L355 176 Z",
            "M235 172 L245 172 L245 176 L235 176 Z",
            "M355 224 L365 224 L365 228 L355 228 Z",
            "M235 224 L245 224 L245 228 L235 228 Z",
        ];

        for mark in just_inside {
            let inside = draw_together(&[diamond, mark]);
            assert_eq!(inside.all("Cutting line").len(), 1, "{mark}");
        }
        for piece in just_outside {
            let outside = draw_together(&[diamond, piece]);
            assert_eq!(outside.all("Cutting line").len(), 2, "{piece}");
        }
    }

    #[test]
    fn piece_lying_in_the_bend_of_another_or_across_its_edge_gets_its_own() {
        let l_shape = "M0 0 L200 0 L200 50 L50 50 L50 200 L0 200 Z";
        let in_the_bend = "M100 100 L150 100 L150 150 L100 150 Z";
        let across_the_edge = "M20 100 L80 100 L80 150 L20 150 Z";

        for piece in [in_the_bend, across_the_edge] {
            let drawing = draw_together(&[l_shape, piece]);

            assert_eq!(drawing.all("Cutting line").len(), 2, "{piece}");
        }
    }

    #[test]
    fn piece_drawn_on_top_of_another_keeps_the_allowance_it_already_has() {
        let drawing = draw(&[
            panel(ROUNDED_SIDE_PANEL),
            panel("M100 200 L200 200 L200 300 L100 300 Z"),
            seam_allowance(10),
            select_all(),
            seam_allowance(10),
        ])
        .unwrap();

        assert_eq!(drawing.all("Cutting line").len(), 2);
    }

    #[test]
    fn side_at_a_sharp_angle_to_the_opening_gets_no_allowance_past_its_end() {
        let wedge = "M0 0 L200 20 L200 0";

        let drawing = draw(&[panel(wedge), seam_allowance(10)]).unwrap();

        assert_eq!(
            drawing.points("Cutting line"),
            [[0.0, 0.0], [-1.0, 10.0], [210.0, 31.0], [210.0, 0.0]]
        );
    }

    #[test]
    fn open_shape_whose_ends_meet_is_refused() {
        let ends_at_its_start = "M0 0 L100 0 L100 100 L0 100 L0 0";
        let ends_next_to_its_start = "M0 0 L100 0 L100 100 L0 100 L0 0.5";

        for shape in [ends_at_its_start, ends_next_to_its_start] {
            let error = draw(&[panel(shape), seam_allowance(10)]).err();

            let error = error.unwrap_or_else(|| panic!("{shape} was accepted"));
            assert!(error.contains("Close the shape first"), "{shape}: {error}");
        }
    }

    #[test]
    fn opening_can_be_narrow() {
        let two_millimetres_open = "M0 0 L100 0 L100 100 L0 100 L0 2";

        let drawing = draw(&[panel(two_millimetres_open), seam_allowance(10)]).unwrap();

        assert_eq!(drawing.size("Cutting line"), [120.0, 120.0]);
    }

    #[test]
    fn shape_with_a_hole_is_refused() {
        let hole = "M0 0 L100 0 L100 100 L0 100 Z M40 40 L60 40 L60 60 L40 60 Z";

        let error = draw(&[panel(hole), seam_allowance(10)]).err().unwrap();

        assert!(error.contains("has to be a single line"), "{error}");
    }

    #[test]
    fn shape_needs_two_sides() {
        let one_side = "M0 0 L100 0";

        let error = draw(&[panel(one_side), seam_allowance(10)]).err().unwrap();

        assert!(error.contains("at least two segments"), "{error}");
    }
}

mod alignment_marks {
    use super::*;

    #[test]
    fn rectangle_needs_none() {
        let drawing = draw(&[panel(POCKET), seam_allowance(10)]).unwrap();

        assert!(drawing.all("Alignment marks").is_empty());
    }

    #[test]
    fn bend_is_marked_from_the_seam_to_the_corner_of_the_cutting_line() {
        let narrowing = "M0 0 L0 50 L30 90 L110 90 L140 50 L140 0";
        let widening = "M0 0 L0 50 L-30 90 L170 90 L140 50 L140 0";

        let outer_bend = draw(&[panel(narrowing), seam_allowance(10)]).unwrap();
        let inner_bend = draw(&[panel(widening), seam_allowance(10)]).unwrap();

        assert_eq!(marks(&outer_bend)[0], [[0.0, 50.0], [-10.0, 53.3]]);
        assert_eq!(marks(&inner_bend)[0], [[0.0, 50.0], [-10.0, 46.7]]);
    }

    #[test]
    fn sharp_corner_gets_one_mark_along_a_side_and_one_square_to_it() {
        let drawing = draw(&[panel(BOWL), seam_allowance(10)]).unwrap();

        assert_eq!(
            marks(&drawing),
            [
                [[30.0, 40.0], [37.5, 50.0]],
                [[30.0, 40.0], [22.0, 46.0]],
                [[110.0, 40.0], [122.5, 40.0]],
                [[110.0, 40.0], [110.0, 50.0]],
            ]
        );
    }

    #[test]
    fn curve_is_marked_where_it_starts_and_ends() {
        let along_the_side = [[0.0, 0.0], [0.0, -10.0]];
        let square_to_the_side = [[0.0, 0.0], [-10.0, 0.0]];
        let end_of_the_curve = [[80.0, 80.0], [90.0, 80.0]];

        let forwards = draw(&[panel(ARCHED), seam_allowance(10)]).unwrap();
        let backwards = draw(&[panel(ARCHED_DRAWN_BACKWARDS), seam_allowance(10)]).unwrap();

        assert_eq!(
            marks(&forwards),
            [along_the_side, square_to_the_side, end_of_the_curve]
        );
        assert_eq!(
            marks(&backwards),
            [end_of_the_curve, along_the_side, square_to_the_side]
        );
    }

    #[test]
    fn longer_side_is_marked_where_the_other_pieces_side_ends() {
        let long = "M0 300 L0 0 L60 -80 L60 -200";
        let short = "M500 150 L500 0 L560 -80 L560 -200";
        let short_drawn_backwards = "M560 -200 L560 -80 L500 0 L500 150";
        let end_of_the_short_side = [[0.0, 150.0], [-10.0, 150.0]];

        let alone = draw(&[panel(long), seam_allowance(10)]).unwrap();
        assert!(!marks(&alone).contains(&end_of_the_short_side));

        for other in [short, short_drawn_backwards] {
            let together = draw_together(&[long, other]);
            assert!(marks(&together).contains(&end_of_the_short_side));
            assert_eq!(marks(&together).len(), 2 * marks(&alone).len() + 1);
        }
    }

    #[test]
    fn longer_curve_is_marked_where_the_other_pieces_side_ends() {
        let quarter_circle_last = "M-70 50 L-70 0 L0 0 C55.22847 0 100 44.77153 100 100";
        let quarter_circle_first = "M100 100 C100 44.77153 55.22847 0 0 0 L-70 0 L-70 50";
        let a_third_as_long = "M300 50 L300 0 L370 0 L422.36 0";
        let third_of_the_way = [[50.0, 13.4], [55.0, 4.7]];

        for curved in [quarter_circle_last, quarter_circle_first] {
            let drawing = draw_together(&[curved, a_third_as_long]);

            assert!(marks(&drawing).contains(&third_of_the_way));
        }
    }

    #[test]
    fn marks_are_red() {
        let drawing = draw(&[panel(BOWL), seam_allowance(10)]).unwrap();

        assert_eq!(drawing.find("Alignment marks")["stroke"], "#e60000");
    }

    #[test]
    fn side_with_one_handle_is_marked_as_a_curve() {
        let drawing = draw(&[panel(ARCHED_WITH_ONE_HANDLE), seam_allowance(10)]).unwrap();

        assert!(marks(&drawing).contains(&[[0.0, 0.0], [0.0, -10.0]]));
    }

    #[test]
    fn mark_along_a_side_ends_at_the_cutting_line_of_the_curve_it_meets() {
        // The quarter circle goes around 30,-40 with a radius of 80 mm.
        let side_first = "M0 0 L30 40 C74.18278 40 110 4.18278 110 -40";
        let curve_first = "M110 -40 C110 4.18278 74.18278 40 30 40 L0 0";

        for shape in [side_first, curve_first] {
            let drawing = draw(&[panel(shape), seam_allowance(10)]).unwrap();

            assert_eq!(
                marks(&drawing),
                [[[30.0, 40.0], [37.3, 49.7]], [[30.0, 40.0], [22.0, 46.0]]]
            );
        }
    }

    #[test]
    fn narrow_tip_gets_no_mark_along_its_side() {
        let drawing = draw(&[panel(DART), seam_allowance(10)]).unwrap();

        assert_eq!(marks(&drawing), [[[5.0, 200.0], [-5.0, 200.2]]]);
    }

    #[test]
    fn two_pieces_ending_at_different_places_each_get_a_mark() {
        let back = "M0 300 L0 0 L60 -80 L60 -200";
        let left = "M500 150 L500 0 L560 -80 L560 -200";
        let shorter_right = "M800 120 L800 0 L860 -80 L860 -200";

        let drawing = draw_together(&[back, left, shorter_right]);

        assert!(marks(&drawing).contains(&[[0.0, 150.0], [-10.0, 150.0]]));
        assert!(marks(&drawing).contains(&[[0.0, 120.0], [-10.0, 120.0]]));
    }

    #[test]
    fn two_pieces_ending_at_the_same_place_share_a_mark() {
        let back = "M0 300 L0 0 L60 -80 L60 -200";
        let left = "M500 150 L500 0 L560 -80 L560 -200";
        let right = "M800 150 L800 0 L860 -80 L860 -200";

        let drawing = draw_together(&[back, left, right]);

        let shared = [[0.0, 150.0], [-10.0, 150.0]];
        let count = marks(&drawing).iter().filter(|m| **m == shared).count();
        assert_eq!(count, 1);
    }

    #[test]
    fn closed_piece_is_matched_across_the_point_it_was_started_at() {
        let side_before_the_start = "M0 0 L100 0 L100 150 L-10 200 L0 90 Z";
        let short = "M300 60 L300 0 L400 0 L400 150";

        let drawing = draw_together(&[side_before_the_start, short]);

        assert!(marks(&drawing).contains(&[[0.0, 60.0], [-10.0, 60.0]]));
    }

    #[test]
    fn one_side_of_the_same_length_is_not_enough_to_match() {
        let pocket = "M0 0 L110 0 L110 137 L0 137 Z";
        let shorter_pocket = "M300 0 L410 0 L410 100 L300 100 Z";

        let drawing = draw_together(&[pocket, shorter_pocket]);

        assert!(drawing.all("Alignment marks").is_empty());
    }

    #[test]
    fn running_again_replaces_them() {
        let drawing = draw(&[
            panel(BOWL),
            seam_allowance(10),
            select_all(),
            seam_allowance(20),
        ])
        .unwrap();

        assert_eq!(
            drawing.contents("Piece"),
            ["Seam line", "Alignment marks", "Cutting line"]
        );
        assert_eq!(
            marks(&drawing),
            [
                [[30.0, 40.0], [45.0, 60.0]],
                [[30.0, 40.0], [14.0, 52.0]],
                [[110.0, 40.0], [135.0, 40.0]],
                [[110.0, 40.0], [110.0, 60.0]],
            ]
        );
    }
}

mod gusset {
    use super::*;

    #[test]
    fn a_taper_keeps_both_sewn_edges_as_long_as_the_panel_curve() {
        let drawing = draw(&[
            panel("M0 0 C0 60 60 60 60 0"),
            run("gusset", json!({"width":60,"taper":40})),
        ])
        .unwrap();
        assert_eq!(
            drawing.straight_lengths("Gusset seam"),
            [120., 40., 120., 60.]
        );
        assert_eq!(drawing.size("Gusset seam"), [119.6, 60.]);
        assert_eq!(lengths(&drawing), ["120 mm"]);
    }

    #[test]
    fn a_steep_taper_keeps_the_allowance_and_numbers_parallel_to_the_seam() {
        let drawing = draw(&[
            panel("M20 20 L45 20 L70 20"),
            run("gusset", json!({"width":100,"taper":40,"allowance":10})),
        ])
        .unwrap();
        assert_eq!(
            drawing.points("Gusset cut"),
            [[10., 40.], [70., 85.], [70., 135.], [10., 180.]]
        );
        assert_eq!(
            drawing.points("Gusset notches"),
            [[46., 67.], [40., 75.], [40., 145.], [46., 153.]]
        );
        assert_eq!(
            drawing.centres("Gusset")[2..7],
            [
                ("1", [24.6, 69.2]),
                ("25 mm", [30., 110.]),
                ("2", [40., 80.7]),
                ("25 mm", [50., 110.]),
                ("3", [55.4, 92.3])
            ]
        );
    }

    #[test]
    fn an_open_strip_tapers_continuously_across_a_split_one_fifth_of_the_way_along() {
        let drawing = draw(&[
            panel("M20 20 L60 20 L120 20 L220 20"),
            run(
                "gusset",
                json!({"width":60,"taper":40,"split":2,"allowance":10}),
            ),
        ])
        .unwrap();
        assert_eq!(
            drawing.straight_lengths("Gusset seam"),
            [40., 56., 40., 60.]
        );
        assert_eq!(
            drawing.straight_lengths("Gusset seam 2"),
            [160., 40., 160., 56.]
        );
        assert_eq!(
            drawing.points("Gusset cut"),
            [[10., 49.5], [69.9, 52.5], [69.9, 127.5], [10., 130.5]]
        );
        assert_eq!(
            drawing.points("Gusset cut 2"),
            [[10., 169.5], [189.8, 178.5], [189.8, 237.5], [10., 246.5]]
        );
        assert_eq!(numbers(&drawing), ["1", "2"]);
        assert_eq!(
            drawing.contents("Gusset 2"),
            [
                "Gusset seam 2",
                "Gusset cut 2",
                "2",
                "60 mm",
                "3",
                "100 mm",
                "4",
                "Gusset notches 2"
            ]
        );
        assert_eq!(
            drawing.points("Gusset notches 2"),
            [[80.4, 173.], [79.9, 183.], [79.9, 233.], [80.4, 243.]]
        );
        assert_eq!(drawing.straight_lengths("Gusset notches 2"), [10., 10.]);
    }

    #[test]
    fn a_closed_strip_returns_to_its_original_width_at_point_one() {
        let drawing = draw(&[
            panel("M0 0 L50 0 L50 50 L0 50 Z"),
            run(
                "gusset",
                json!({"width":60,"taper":40,"split":3,"allowance":5}),
            ),
        ])
        .unwrap();
        assert_eq!(
            drawing.straight_lengths("Gusset seam"),
            [100., 40., 100., 60.]
        );
        assert_eq!(
            drawing.straight_lengths("Gusset seam 2"),
            [100., 60., 100., 40.]
        );
        assert_eq!(
            drawing.points("Gusset seam 2"),
            [[0., 210.], [99.5, 200.], [99.5, 260.], [0., 250.]]
        );
        assert_eq!(
            drawing.points("Gusset cut 2"),
            [[-5., 205.5], [104.5, 194.5], [104.5, 265.5], [-5., 254.5]]
        );
        assert_eq!(numbers(&drawing), ["1", "2", "3"]);
        assert_eq!(
            drawing.contents("Gusset 2"),
            [
                "Gusset seam 2",
                "Gusset cut 2",
                "3",
                "50 mm",
                "4",
                "50 mm",
                "1",
                "Gusset notches 2"
            ]
        );
    }

    #[test]
    fn a_constant_strip_can_split_at_the_last_corner_without_allowances() {
        let drawing = draw(&[
            panel(OPEN_TOP_SIDE_PANEL),
            run("gusset", json!({"split":3,"allowance":0})),
        ])
        .unwrap();
        assert_eq!(drawing.size("Gusset seam"), [500., 60.]);
        assert_eq!(drawing.size("Gusset seam 2"), [300., 60.]);
        assert_eq!(
            drawing.contents("Gusset 2"),
            ["Gusset seam 2", "3", "300 mm", "4"]
        );
    }

    #[test]
    fn the_first_and_last_points_are_already_ends_of_the_strip() {
        for split in [1, 4] {
            let error = draw(&[
                panel(OPEN_TOP_SIDE_PANEL),
                run("gusset", json!({"split":split})),
            ])
            .err()
            .unwrap();
            assert!(error.contains("between the start and end"), "{error}");
        }
    }

    #[test]
    fn a_closed_taper_needs_a_point_to_turn_back_at() {
        let error = draw(&[panel(POCKET), run("gusset", json!({"taper":40}))])
            .err()
            .unwrap();
        assert!(error.contains("Choose a split point"), "{error}");
    }

    #[test]
    fn a_ten_mm_seam_cannot_accommodate_a_twenty_mm_width_change() {
        let error = draw(&[
            panel("M0 0 L10 0"),
            run("gusset", json!({"width":40,"taper":60})),
        ])
        .err()
        .unwrap();
        assert!(error.contains("too short"), "{error}");
    }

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
            drawing
                .centres("Gusset")
                .into_iter()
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
            drawing
                .centres("Panel numbers")
                .into_iter()
                .map(|(_, centre)| centre.map(f64::round))
                .collect()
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
    fn numbers_are_white_in_the_middle_of_black_circles() {
        let drawing = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(80, 10)]).unwrap();

        for group in ["Panel numbers", "Gusset"] {
            let markers: Vec<_> = drawing.find(group)["children"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|object| object["children"].as_array())
                .collect();
            assert_eq!(markers.len(), 4);
            for marker in markers {
                let [number, circle] = marker.as_slice() else {
                    panic!("{marker:?}");
                };
                assert_eq!(number["fill"], "#ffffff");
                assert_eq!(circle["fill"], "#000000");
                assert_eq!(circle["stroke"], "None");
                let [[x, y], [circle_x, circle_y]] = [number, circle].map(centre);
                assert!((x - circle_x).abs() < 0.2 && (y - circle_y).abs() < 0.2);
                let [height, circle_height] =
                    [number, circle].map(|it| it["bounds"]["height"].as_f64().unwrap());
                assert!(height < circle_height, "{height} in {circle_height}");
            }
        }
    }

    #[test]
    fn circles_are_7_mm_wide_and_shrink_on_a_narrow_strip() {
        let circle = |drawing: &Drawing, group| {
            let marker = &drawing.find(group)["children"].as_array().unwrap()[0];
            rounded_millimetres(marker["bounds"]["width"].as_f64().unwrap())
        };

        let wide = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(60, 0)]).unwrap();
        let narrow = draw(&[panel(OPEN_TOP_SIDE_PANEL), gusset(12, 0)]).unwrap();

        assert_eq!(circle(&wide, "Panel numbers"), 7.1);
        assert_eq!(circle(&wide, "Gusset"), 7.1);
        assert_eq!(circle(&narrow, "Gusset"), 4.0);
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

        let numbers: Vec<_> = drawing
            .centres("Gusset")
            .into_iter()
            .filter(|(name, _)| name.parse::<u32>().is_ok())
            .map(|(_, centre)| centre.map(f64::round))
            .collect();
        assert_eq!(
            numbers,
            [
                [25.0, 365.0],
                [320.0, 365.0],
                [520.0, 365.0],
                [815.0, 365.0]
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
        assert_eq!(
            drawing.contents("Piece"),
            ["Seam line", "Alignment marks", "Cutting line"]
        );
    }

    #[test]
    fn marks_inside_the_panel_are_left_alone() {
        let drawing = draw(&[
            panel(POCKET),
            panel(DRILL_HOLE),
            name(3, "Mark"),
            select_all(),
            gusset(60, 10),
        ])
        .unwrap();

        assert_eq!(numbers(&drawing), ["1", "2", "3", "4", "1"]);
        assert_eq!(drawing.lines("Mark").len(), 1);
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

fn name(id: u32, name: &str) -> Value {
    json!({"command": "object.setProps", "params": {"id": id, "name": name}})
}

fn select_all() -> Value {
    json!({"command": "select.all"})
}

fn draw_together(panels: &[&str]) -> Drawing {
    let mut steps: Vec<_> = panels.iter().map(|path| panel(path)).collect();
    steps.extend([select_all(), seam_allowance(10)]);
    draw(&steps).unwrap()
}

fn marks(drawing: &Drawing) -> Vec<[Point; 2]> {
    drawing
        .lines("Alignment marks")
        .into_iter()
        .map(|line| line.try_into().unwrap())
        .collect()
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
