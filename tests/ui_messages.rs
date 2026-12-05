//! How Patchcord's messages look (spec/ui/messages.md).

use patchcord::engine::select::Focus;
use patchcord::render::picture::{Look, Picture};
use patchcord::tokens::{
    AREA_LINE, ERROR, TEXT_DIM, TOAST_MAX, TOAST_MIN, TOAST_SHARE, TOAST_SPINE,
};
use patchcord::ui::messages::Messages;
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
}
