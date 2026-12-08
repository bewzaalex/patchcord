//! The lines parting Engine's parts, and a panel's edge that drags (spec/ui/engine.md «Lines»).

mod common;

use common::{Dump, Running, WINDOW};
use patchcord::render::picture::{Look, Picture};
use patchcord::tokens::*;

/// The looks of what is drawn wholly within `reach` of a point: the three dots are one element,
/// so a reach takes them all.
fn looks_near(pic: &Picture, at: [f32; 2], reach: f32) -> Vec<Look> {
    pic.drawn()
        .into_iter()
        .filter(|d| {
            !d.points.is_empty()
                && d.points
                    .iter()
                    .all(|p| (p[0] - at[0]).abs() <= reach && (p[1] - at[1]).abs() <= reach)
        })
        .map(|d| d.look)
        .collect()
}

#[test]
fn ui_engine_line_01() {
    let mut r = Running::new(Dump::new());
    r.key("i", false, false);
    r.key("u", false, false);
    let [_, top, room_w, room_h] = r.app.graph_room();
    // the inspector's edge: its left line, the dots `grip-inset` inside it in its middle
    let (x, middle) = (room_w, top + room_h / 2.0);
    let dot = [x + GRIP_INSET, middle];
    let pic = r.draw();
    assert!(
        looks_near(&pic, dot, 8.0).contains(&Look::solid(TEXT_DIM)),
        "a dot in text-dim, grip-inset inside the edge"
    );
    // no strip over the edge: nothing in `sheet` drawn across it
    assert!(
        !pic.drawn().iter().any(|d| d.look == Look::solid(SHEET)
            && d.points.iter().any(|p| p[0] < x - 1.0)
            && d.points.iter().any(|p| p[0] > x + 1.0)
            && d.points.iter().all(|p| (p[0] - x).abs() <= 4.0)),
        "the edge a thin line, no strip"
    );
    // Under the hood's: its top line, the dots `grip-inset` under it
    let uth_dot = [WINDOW[0] / 2.0, top + room_h + GRIP_INSET];
    assert!(looks_near(&pic, uth_dot, 8.0).contains(&Look::solid(TEXT_DIM)));
    // the pointer over the inspector's edge: its dots in `text`
    r.app.pointer_moved([x, middle]);
    let pic = r.draw();
    assert!(
        looks_near(&pic, dot, 8.0).contains(&Look::solid(TEXT)),
        "lighter under the pointer"
    );
    // dragged: the edge in `selected`, the whole of it
    r.app.press();
    r.app.pointer_moved([x - 20.0, middle]);
    let pic = r.draw();
    let x = r.app.graph_room()[2];
    let dragged: Vec<_> = pic
        .drawn()
        .into_iter()
        .filter(|d| d.look == Look::solid(SELECTED))
        .collect();
    assert!(
        dragged
            .iter()
            .any(|d| d.points.iter().all(|p| (p[0] - x).abs() <= 1.0)
                && d.points.iter().any(|p| p[1] <= top + 1.0)
                && d.points.iter().any(|p| p[1] >= top + room_h - 1.0)),
        "the edge in selected while dragged"
    );
    r.app.release();
    // Under the hood's edge dragged: in `selected` across the window's whole width, the
    // inspector standing on it included
    let uth_top = top + room_h;
    r.app.pointer_moved([200.0, uth_top]);
    r.app.press();
    r.app.pointer_moved([200.0, uth_top - 20.0]);
    let pic = r.draw();
    let y = r.app.graph_room()[1] + r.app.graph_room()[3];
    assert!(
        pic.drawn().iter().any(|d| d.look == Look::solid(SELECTED)
            && d.points.iter().all(|p| (p[1] - y).abs() <= 1.0)
            && d.points.iter().any(|p| p[0] <= 1.0)
            && d.points.iter().any(|p| p[0] >= WINDOW[0] - 1.0)),
        "Under the hood's edge in selected, whole"
    );
    let drawn = pic.drawn();
    let selected = drawn
        .iter()
        .rposition(|d| {
            d.look == Look::solid(SELECTED) && d.points.iter().all(|p| (p[1] - y).abs() <= 1.0)
        })
        .unwrap();
    assert!(
        !drawn[selected + 1..]
            .iter()
            .any(|d| d.look == Look::solid(AREA_LINE)
                && d.points
                    .iter()
                    .any(|p| (p[1] - y).abs() <= 1.0 && p[0] > x + 1.0)),
        "nothing drawn over it after"
    );
    // let go: as at rest again, the pointer away
    r.app.release();
    r.app.pointer_moved([200.0, 300.0]);
    let pic = r.draw();
    assert!(!pic.drawn().iter().any(|d| d.look == Look::solid(SELECTED)
        && !d.points.is_empty()
        && d.points.iter().all(|p| (p[0] - x).abs() <= 1.0)));
}
