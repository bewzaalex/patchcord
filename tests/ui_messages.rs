//! How Patchcord's messages look (spec/ui/messages.md).

mod common;

use patchcord::engine::select::Focus;
use patchcord::render::picture::{Look, Picture};
use patchcord::tokens::{
    AREA_LINE, ERROR, FIELD_GROUND, TEXT_DIM, TOAST_MAX, TOAST_MIN, TOAST_SHARE, TOAST_SPINE,
};
use patchcord::ui::messages::{Messages, connected_text, lost_text};
use std::time::Instant;

fn draw(m: &mut Messages, window: [f32; 2]) -> Picture {
    let mut pic = Picture::default();
    m.draw(&mut pic, &mut |_: &str, _: f32| 2, window, Instant::now());
    pic
}

fn has(pic: &Picture, colour: patchcord::tokens::Colour) -> bool {
    let look = Look::solid(colour);
    pic.looks(&Focus::default())
        .iter()
        .any(|l| l.colour == look.colour)
}

#[test]
fn ui_messages_toast_01() {
    for (window, width) in [
        ([1280.0, 800.0], 1280.0 * TOAST_SHARE),
        ([600.0, 800.0], TOAST_MIN),
        ([2400.0, 800.0], TOAST_MAX),
    ] {
        let mut m = Messages::default();
        m.notice("a notice that is long enough to go on to a second line".into());
        let pic = draw(&mut m, window);
        let text = &pic.labels[0];
        // the text starts after the spine and the padding, left-aligned, wrapped
        let left = (window[0] - width) / 2.0;
        assert_eq!(
            text.x,
            left + TOAST_SPINE + 14.0,
            "{window:?}: the bottom middle"
        );
        assert!(text.wrap && !text.centred && !text.to_left);
        assert!(
            text.baseline < window[1] && text.baseline > window[1] - 100.0,
            "at the bottom"
        );
    }
    // above Under the hood: drawn in the room above it
    let mut m = Messages::default();
    m.notice("a notice".into());
    let pic = draw(&mut m, [1280.0, 470.0]);
    assert!(pic.labels[0].baseline < 470.0);

    // its spine in its severity's colour
    let mut notice = Messages::default();
    notice.notice("a notice".into());
    let mut error = Messages::default();
    error.error("an error".into());
    let (n, e) = (
        draw(&mut notice, [1280.0, 800.0]),
        draw(&mut error, [1280.0, 800.0]),
    );
    assert!(has(&n, TEXT_DIM) && !has(&n, ERROR), "a notice: text-dim");
    assert!(has(&e, ERROR), "an error: error");
    // the spine `toast-spine` wide, down its whole left edge: its ground starts that far in,
    // as tall as the spine
    let span = |pic: &Picture, colour| {
        let d = pic.drawn();
        let pts: Vec<[f32; 2]> = d
            .iter()
            .filter(|d| d.look == Look::solid(colour))
            .flat_map(|d| d.points.clone())
            .collect();
        let xs = pts.iter().map(|p| p[0]);
        let ys = pts.iter().map(|p| p[1]);
        [
            xs.clone().fold(f32::MAX, f32::min),
            xs.fold(f32::MIN, f32::max),
            ys.clone().fold(f32::MAX, f32::min),
            ys.fold(f32::MIN, f32::max),
        ]
    };
    let (spine, ground) = (span(&e, ERROR), span(&e, FIELD_GROUND));
    assert!(
        (ground[0] - spine[0] - TOAST_SPINE).abs() < 0.01,
        "{spine:?} {ground:?}"
    );
    assert!((ground[2] - spine[2]).abs() < 0.01 && (ground[3] - spine[3]).abs() < 0.01);
    // every toast one width; a long one taller
    let mut m = Messages::default();
    m.error("short".into());
    m.error("long".into());
    let mut pic = Picture::default();
    m.draw(
        &mut pic,
        &mut |t: &str, _: f32| if t == "long" { 3 } else { 1 },
        [1280.0, 800.0],
        Instant::now(),
    );
    let grounds: Vec<[f32; 2]> = pic
        .drawn()
        .iter()
        .filter(|d| d.look == Look::solid(FIELD_GROUND))
        .map(|d| {
            let xs = d.points.iter().map(|p| p[0]);
            let ys = d.points.iter().map(|p| p[1]);
            [
                xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min),
                ys.clone().fold(f32::MIN, f32::max) - ys.fold(f32::MAX, f32::min),
            ]
        })
        .collect();
    assert_eq!(grounds.len(), 2);
    assert!((grounds[0][0] - grounds[1][0]).abs() < 0.01, "one width");
    // drawn from the bottom up: the newest, the long one, first
    assert!(
        grounds[0][1] > grounds[1][1],
        "the long one taller: {grounds:?}"
    );

    // a close cross on every one but the lost connection's, whose text takes its room
    assert!(has(&e, TEXT_DIM), "an error's cross");
    let mut lost = Messages::default();
    lost.lasting_error(lost_text("connection error"));
    let l = draw(&mut lost, [1280.0, 800.0]);
    assert!(has(&l, ERROR) && !has(&l, TEXT_DIM), "no cross");
    assert!(
        l.labels[0].width > e.labels[0].width,
        "its text wider by the cross's room"
    );
}

#[test]
fn ui_messages_toast_02() {
    let mut notice = Messages::default();
    notice.notice("a notice".into());
    let mut error = Messages::default();
    error.error("an error".into());
    // the ring round the cross is drawn in area-line, under the arc of the time left
    assert!(
        has(&draw(&mut notice, [1280.0, 800.0]), AREA_LINE),
        "a notice: the ring"
    );
    assert!(
        !has(&draw(&mut error, [1280.0, 800.0]), AREA_LINE),
        "an error: none"
    );
    // its arc shrinks as the time does
    let arc = |m: &mut Messages, now: Instant| {
        let mut pic = Picture::default();
        m.draw(&mut pic, &mut |_: &str, _: f32| 1, [1280.0, 800.0], now);
        // the arc: the line in text-dim beside the cross, the longest such
        pic.drawn()
            .iter()
            .filter(|d| d.look == Look::solid(TEXT_DIM))
            .map(|d| d.points.len())
            .max()
            .unwrap_or(0)
    };
    let t0 = Instant::now();
    let mut m = Messages::default();
    m.notice("a notice".into());
    let whole = arc(&mut m, t0);
    let half = arc(&mut m, t0 + patchcord::tokens::MESSAGE_TIME / 2);
    assert!(half < whole && half > 0, "{whole} then {half}");
}

#[test]
fn ui_messages_text_11() {
    let mut m = Messages::default();
    m.error(lost_text("connection error"));
    m.notice("a notice before".into());
    // connected again: the loss's message goes, the new one is said
    m.withdraw(&lost_text("connection error"));
    m.notice(connected_text());
    let mut texts: Vec<String> = draw(&mut m, [1280.0, 800.0])
        .labels
        .iter()
        .map(|l| l.text.clone())
        .collect();
    texts.sort();
    assert_eq!(
        texts,
        [
            "Patchcord is connected to PipeWire again. The graph is read afresh, and changes can be made.",
            "a notice before",
        ],
        "the loss's message gone, the rest kept"
    );

    // as Patchcord goes through it: lost, said; connected again, the loss's message gone and
    // the new one said
    use patchcord::pipewire::Update;
    let mut r = common::Running::new(common::Dump::new());
    r.send(Update::Gone("connection error".into()));
    assert!(
        r.app
            .said()
            .contains(&lost_text("connection error").as_str())
    );
    r.send(Update::Connected);
    assert!(
        !r.app
            .said()
            .contains(&lost_text("connection error").as_str())
    );
    assert!(r.app.said().contains(&connected_text().as_str()));
}
