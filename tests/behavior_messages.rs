//! How Patchcord's messages come and go (spec/behavior/messages.md).

mod common;

use common::{Dump, Running, WINDOW};
use patchcord::render::picture::Picture;
use patchcord::tokens::{MESSAGE_TIME, TOAST_COUNT};
use patchcord::ui::messages::Messages;
use std::time::{Duration, Instant};

/// The texts drawn, top to bottom, as the window would show them at `now`.
fn shown(m: &mut Messages, now: Instant) -> Vec<String> {
    let mut pic = Picture::default();
    m.draw(&mut pic, &mut |_: &str, _: f32| 1, WINDOW, now);
    pic.labels.iter().map(|l| l.text.clone()).collect()
}

/// Where a single one-line toast stands in the window: its middle, and its close cross, by the
/// mockup's sizes (40 % of 1280, 16 under it, 42 high).
const MIDDLE: [f32; 2] = [640.0, 763.0];
const CROSS: [f32; 2] = [876.0, 763.0];

#[test]
fn behavior_messages_life_01() {
    // as the program goes: a notice goes after `messages.time` as the user sets it
    for (secs, gone) in [(1, true), (6, false)] {
        let settings = patchcord::config::Settings {
            message_time: Duration::from_secs(secs),
            ..Default::default()
        };
        let mut r = common::Running::saying(
            common::Dump::new(),
            true,
            &settings,
            vec!["a notice".into()],
        );
        let said = |r: &mut common::Running| r.draw().labels.iter().any(|l| l.text == "a notice");
        assert!(said(&mut r));
        r.app.settle(Instant::now() + Duration::from_millis(1500));
        assert_eq!(
            !said(&mut r),
            gone,
            "messages.time = {secs}: gone after 1.5 s"
        );
    }

    let t0 = Instant::now();
    let mut m = Messages::default();
    m.notice("a notice".into());
    assert!(
        !m.tick([0.0, 0.0], t0 + MESSAGE_TIME * 2),
        "not on screen yet: its time waits"
    );
    shown(&mut m, t0);
    assert!(!m.tick([0.0, 0.0], t0 + MESSAGE_TIME - Duration::from_millis(1)));
    assert!(
        m.tick([0.0, 0.0], t0 + MESSAGE_TIME + Duration::from_millis(1)),
        "it went by itself"
    );
    assert!(shown(&mut m, t0 + MESSAGE_TIME * 2).is_empty());

    // the pointer on it: its time stands still, and goes on once the pointer leaves
    let mut m = Messages::default();
    m.notice("a notice".into());
    shown(&mut m, t0);
    m.tick(MIDDLE, t0 + Duration::from_secs(1));
    assert!(
        !m.tick(MIDDLE, t0 + MESSAGE_TIME * 10),
        "stands still under the pointer"
    );
    let left = t0 + MESSAGE_TIME * 10;
    m.tick([0.0, 0.0], left);
    assert!(!m.tick(
        [0.0, 0.0],
        left + MESSAGE_TIME - Duration::from_millis(1100)
    ));
    assert!(
        m.tick([0.0, 0.0], left + MESSAGE_TIME),
        "the rest of its time, then gone"
    );
    // its ring drawn again only while its time runs: none standing still
    let mut m = Messages::default();
    m.notice("a notice".into());
    shown(&mut m, t0);
    assert!(m.running());
    m.tick(MIDDLE, t0 + Duration::from_secs(1));
    assert!(!m.running(), "no frame while it stands still");
    m.tick([0.0, 0.0], t0 + Duration::from_secs(2));
    assert!(m.running());

    // in the window: the pointer on it, no frame asked; the pointer gone out of the window
    // from it, its time goes on, and frames with it
    let mut r = Running::saying(
        Dump::new(),
        true,
        &Default::default(),
        vec!["a notice".into()],
    );
    r.draw();
    r.app.pointer_moved(MIDDLE);
    assert_eq!(r.app.settle(Instant::now()), None, "standing still");
    r.app.pointer_left();
    assert!(r.app.settle(Instant::now()).is_some(), "running again");
}

#[test]
fn behavior_messages_life_02() {
    let t0 = Instant::now();
    let mut m = Messages::default();
    m.error("an error".into());
    shown(&mut m, t0);
    assert!(!m.tick([0.0, 0.0], t0 + MESSAGE_TIME * 100));
    assert_eq!(
        shown(&mut m, t0 + MESSAGE_TIME * 100),
        ["an error"],
        "it stays"
    );
}

#[test]
fn behavior_messages_life_03() {
    let t0 = Instant::now();
    for error in [true, false] {
        let mut m = Messages::default();
        m.say("a message".into(), error);
        shown(&mut m, t0);
        assert!(m.click(CROSS), "the click is on it");
        assert!(shown(&mut m, t0).is_empty(), "closed at once");
    }
    // the lost connection's has no cross: a click where it would be closes nothing; it goes
    // once connected again
    let mut m = Messages::default();
    m.lasting_error("lost".into());
    shown(&mut m, t0);
    assert!(m.click(CROSS), "the click is on it");
    assert_eq!(shown(&mut m, t0), ["lost"], "still there");
    m.withdraw("lost");
    assert!(shown(&mut m, t0).is_empty());
    // a notice under an error, its time up before the next frame: a click where its cross was
    // closes nothing else, and Patchcord goes on
    let mut m = Messages::default();
    m.error("an error".into());
    m.notice("a notice".into());
    shown(&mut m, t0);
    assert!(
        m.tick([0.0, 0.0], t0 + MESSAGE_TIME * 2),
        "the notice's time up"
    );
    m.click(CROSS);
    assert_eq!(
        shown(&mut m, t0 + MESSAGE_TIME * 2),
        ["an error"],
        "the error stays"
    );
}

#[test]
fn behavior_messages_stack_01() {
    let t0 = Instant::now();
    let mut m = Messages::default();
    m.error("an error".into());
    for k in 0..4 {
        m.notice(format!("notice {k}"));
    }
    let texts = shown(&mut m, t0);
    assert_eq!(texts.len(), TOAST_COUNT, "at most toast-count");
    assert!(
        !texts.contains(&"an error".to_string()),
        "the oldest sent away, an error too"
    );
    // drawn newest first, from the bottom up
    assert_eq!(texts[0], "notice 3", "the newest at the bottom");

    // toast-count errors shown, a notice comes: the oldest error goes, the notice shows
    let mut m = Messages::default();
    for k in 0..TOAST_COUNT {
        m.error(format!("error {k}"));
    }
    m.notice("a notice".into());
    let texts = shown(&mut m, t0);
    assert_eq!(texts.len(), TOAST_COUNT);
    assert!(texts.contains(&"a notice".to_string()), "shown");
    assert!(
        !texts.contains(&"error 0".to_string()),
        "the oldest error gone"
    );

    // twenty links put in error at once: the last toast-count shown, every one in MESSAGES
    let mut m = Messages::default();
    for k in 0..20 {
        m.error(format!("error {k}"));
    }
    let texts = shown(&mut m, t0);
    assert_eq!(texts, ["error 19", "error 18", "error 17"]);
    assert_eq!(m.said().len(), 20, "every one in MESSAGES");

    // the connection lost, then more errors: the lost connection's stays, the others turn over
    let mut m = Messages::default();
    m.lasting_error("lost".into());
    for k in 0..5 {
        m.error(format!("error {k}"));
    }
    let texts = shown(&mut m, t0);
    assert_eq!(texts.len(), TOAST_COUNT);
    assert!(
        texts.contains(&"lost".to_string()),
        "the lost connection's stays"
    );
    assert!(texts.contains(&"error 4".to_string()) && texts.contains(&"error 3".to_string()));
}
