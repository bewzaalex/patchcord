//! INTEGRATION-DESKTOP-FONTS-01, a font for `font-mono` whose letters are each as wide as they
//! are: what is laid out by a text's width measured in it. A test binary of its own, so the
//! fonts it chooses are the only ones chosen while it runs.

mod common;

use patchcord::engine::geometry::pill_width;
use patchcord::render::fonts::choose;
use patchcord::render::picture::{Owner, Part};
use patchcord::render::text::measure_text;
use patchcord::tokens::{SIZE_PORT, SIZE_TITLE};

#[test]
fn integration_desktop_fonts_01_measured() {
    let inter = choose(Some(&common::fonts_conf()), None, Some("Inter")).expect("the tests' fonts");
    measure_text(&inter);
    // a port's pill as wide as its name in that font: narrow letters, a narrow pill
    let (narrow, wide) = (pill_width("iiii", false), pill_width("MMMM", false));
    assert!(narrow < wide, "{narrow} against {wide}");
    let jetbrains = 4.0 * SIZE_PORT * 0.6;
    assert!(
        narrow < 10.0 + jetbrains + 12.0 - 1.0,
        "not 0.6 of the size a letter, as JetBrains Mono's: {narrow}"
    );
    // Under the hood's columns: as many letters as fit at its 0's width in that font
    let zero = patchcord::render::text::mono_width("0", patchcord::ui::sheet::SIZE);
    assert_eq!(
        patchcord::ui::sheet::columns(zero * 100.0 + 0.1),
        100,
        "a hundred of its 0s in a column a hundred 0s wide"
    );
    assert!(
        (zero - patchcord::ui::sheet::SIZE * 0.6).abs() > 0.1,
        "its own 0: {zero}"
    );
    // a group's title: its frame's line open as wide as the title in that font, 6 past each end
    let g = common::test_graph("typical");
    let (_, pic) = common::picture(&g);
    let titles: Vec<_> = pic
        .labels
        .iter()
        .filter(|l| matches!(l.owner, Owner::GroupFrame(_)) && l.size == SIZE_TITLE)
        .collect();
    assert!(!titles.is_empty(), "a group in the typical graph");
    for title in titles {
        let wide = patchcord::render::text::mono_width(&title.text, SIZE_TITLE).min(title.width);
        let end = title.x + wide + 6.0;
        let line = pic
            .drawn()
            .into_iter()
            .find(|d| *d.owner == title.owner && d.part == Part::Line)
            .expect("its frame's line");
        assert!(
            line.points.iter().any(|p| (p[0] - end).abs() < 1.0),
            "{}: the line from {end}",
            title.text
        );
    }
}
