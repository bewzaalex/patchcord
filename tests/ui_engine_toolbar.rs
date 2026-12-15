//! Engine's toolbar as drawn (spec/ui/engine.md «The toolbar»): the strip, its icons and words,
//! what each button says, and a narrow window.

mod common;

use common::{Dump, Measure, Running, WINDOW, request};
use patchcord::pipewire::Update;
use patchcord::render::picture::{Face, Label, Look, Picture, Rect};
use patchcord::tokens::*;
use patchcord::ui::Wheel;
use patchcord::ui::toolbar::Button;
use serde_json::json;
use winit::keyboard::NamedKey;

/// Firefox playing into Speakers, both channels.
fn running() -> Running {
    let d = Dump::new()
        .client(8, json!({ "application.name": "Firefox" }))
        .node(
            10,
            json!({ "media.class": "Stream/Output/Audio", "client.id": 8 }),
        )
        .audio(11, 10, "output", "output_FL", "FL")
        .audio(12, 10, "output", "output_FR", "FR")
        .node(
            20,
            json!({ "device.id": 1, "media.class": "Audio/Sink", "node.description": "Speakers" }),
        )
        .audio(21, 20, "input", "playback_FL", "FL")
        .audio(22, 20, "input", "playback_FR", "FR")
        .link(50, (10, 11), (20, 21), "active")
        .link(51, (10, 12), (20, 22), "active");
    let mut r = Running::new(d);
    r.draw();
    r
}

/// The window drawn `width` wide.
fn draw_at(r: &mut Running, width: f32) -> Picture {
    let window = [width, WINDOW[1]];
    r.app.resized(window, 1.0);
    r.app.window_picture(&mut Measure, window)
}

fn place(r: &Running, button: Button) -> Rect {
    r.app.toolbar().button(button).expect("drawn")
}

fn middle(r: &[f32; 4]) -> [f32; 2] {
    [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]
}

/// A text in the strip, not in a panel under it.
fn label<'a>(pic: &'a Picture, text: &str) -> Option<&'a Label> {
    pic.labels
        .iter()
        .find(|l| l.text == text && l.baseline < TOOLBAR_HEIGHT)
}

fn within(p: [f32; 2], r: Rect) -> bool {
    p[0] >= r[0] - 0.01
        && p[0] <= r[0] + r[2] + 0.01
        && p[1] >= r[1] - 0.01
        && p[1] <= r[1] + r[3] + 0.01
}

/// The looks of what is drawn wholly inside a rectangle.
fn looks_in(pic: &Picture, r: Rect) -> Vec<Look> {
    pic.drawn()
        .into_iter()
        .filter(|d| !d.points.is_empty() && d.points.iter().all(|p| within(*p, r)))
        .map(|d| d.look)
        .collect()
}

/// A button's icon is drawn in one colour, all of it.
fn icon_in(pic: &Picture, r: &Running, button: Button, colour: Colour) -> bool {
    let looks = looks_in(pic, place(r, button));
    !looks.is_empty() && looks.iter().all(|l| *l == Look::solid(colour))
}

#[test]
fn ui_engine_toolbar_01() {
    let mut r = running();
    let pic = r.draw();
    // a strip at the top, the window's whole width, its ground and the line under it
    let drawn = pic.drawn();
    let strip = drawn
        .iter()
        .find(|d| d.look == Look::solid(PANEL_GROUND))
        .unwrap();
    assert!(strip.points.iter().all(|p| p[1] <= TOOLBAR_HEIGHT));
    let xs = strip.points.iter().map(|p| p[0]);
    assert_eq!(xs.clone().fold(f32::MAX, f32::min), 0.0);
    assert_eq!(xs.fold(0.0, f32::max), WINDOW[0]);
    assert!(drawn.iter().any(|d| {
        d.look == Look::solid(AREA_LINE)
            && d.points
                .iter()
                .all(|p| (p[1] - TOOLBAR_HEIGHT).abs() <= 1.0)
            && d.points.iter().any(|p| p[0] >= WINDOW[0] - 1.0)
    }));
    // the view, Engine alone
    assert!(label(&pic, "ENGINE").is_some());
    assert!(label(&pic, "MIXER").is_none() && label(&pic, "RACK").is_none());
    // from the left, in the order the spec gives; the inspector rightmost
    let order = [
        Button::View,
        Button::Undo,
        Button::Redo,
        Button::Arrange,
        Button::Fit,
        Button::ActualSize,
        Button::ZoomOut,
        Button::ZoomIn,
        Button::Find,
        Button::UnderTheHood,
        Button::Inspector,
    ];
    let starts: Vec<f32> = order.iter().map(|b| place(&r, *b)[0]).collect();
    assert!(starts.windows(2).all(|w| w[0] < w[1]), "{starts:?}");
    let view = place(&r, Button::View);
    let engine = label(&pic, "ENGINE").unwrap();
    assert!(
        engine.x > view[0] && engine.x < view[0] + view[2],
        "the view's word in its button"
    );
    let inspector = place(&r, Button::Inspector);
    assert!(
        inspector[0] + inspector[2] <= WINDOW[0] && inspector[0] + inspector[2] > WINDOW[0] - 16.0
    );
    // a line in area-line parting each group from the next: the view; undo and redo; arrange,
    // fit and 1:1; the zoom; the find field; Devices and the panels
    let parts: Vec<f32> = drawn
        .iter()
        .filter(|d| {
            d.look == Look::solid(AREA_LINE)
                && d.points.iter().all(|p| p[1] > 0.0 && p[1] < TOOLBAR_HEIGHT)
                && d.points
                    .iter()
                    .all(|p| (p[0] - d.points[0][0]).abs() <= LINE_WIDTH)
        })
        .map(|d| d.points.iter().map(|p| p[0]).sum::<f32>() / d.points.len() as f32)
        .collect();
    let end = |b: Button| place(&r, b)[0] + place(&r, b)[2];
    let between = [
        (end(Button::View), place(&r, Button::Undo)[0]),
        (end(Button::Redo), place(&r, Button::Arrange)[0]),
        (end(Button::ActualSize), place(&r, Button::ZoomOut)[0]),
        (end(Button::ZoomIn), place(&r, Button::Find)[0]),
        (end(Button::Find), place(&r, Button::Devices)[0]),
    ];
    assert_eq!(
        parts.len(),
        between.len(),
        "a line between each two groups: {parts:?}"
    );
    for (from, to) in between {
        assert!(
            parts.iter().any(|x| *x > from && *x < to),
            "a line between {from} and {to}: {parts:?}"
        );
    }
    // the graph, the inspector and Under the hood under it
    assert_eq!(r.app.graph_room()[1], TOOLBAR_HEIGHT);
    r.key("i", false, false);
    r.key("u", false, false);
    let pic = r.draw();
    let [_, y, _, h] = r.app.graph_room();
    assert_eq!(y, TOOLBAR_HEIGHT, "the graph's room starts under the strip");
    assert!(
        h < WINDOW[1] - TOOLBAR_HEIGHT - 100.0,
        "less Under the hood"
    );
    let inspector_ground = pic
        .drawn()
        .into_iter()
        .filter(|d| d.look == Look::solid(PANEL_GROUND))
        .map(|d| d.points.iter().map(|p| p[1]).fold(f32::MAX, f32::min))
        .filter(|top| *top > 0.0)
        .fold(f32::MAX, f32::min);
    assert!(
        inspector_ground >= TOOLBAR_HEIGHT,
        "no panel over the strip"
    );
}

#[test]
fn ui_engine_toolbar_02() {
    let mut r = running();
    let pic = r.draw();
    // words in font-mono, size-toolbar: the view on in `selected`, a panel off in `text-dim`,
    // arrange, fit and 1:1 in `text`
    for (word, colour) in [
        ("ENGINE", SELECTED),
        ("ARRANGE", TEXT),
        ("FIT", TEXT),
        ("1:1", TEXT),
        ("UNDER THE HOOD", TEXT_DIM),
        ("INSPECTOR", TEXT_DIM),
    ] {
        let l = label(&pic, word).unwrap_or_else(|| panic!("{word}"));
        assert_eq!(
            (l.face, l.size, l.colour),
            (Face::MonoTracked, SIZE_TOOLBAR, colour),
            "{word}"
        );
    }
    let find = label(&pic, "Find a node").unwrap();
    assert_eq!((find.face, find.colour), (Face::Sans, TEXT_DIM));
    // the zoom, a whole percent, in `text-dim`, ending at one place
    let zoom = |pic: &Picture| {
        pic.labels
            .iter()
            .find(|l| l.text.ends_with('%'))
            .cloned()
            .unwrap()
    };
    let z = zoom(&pic);
    assert_eq!(
        z.text,
        format!("{}%", (r.app.view().zoom * 100.0).round() as i32)
    );
    assert!(z.to_left && z.colour == TEXT_DIM);
    // nothing to undo or redo: their icons in `area-line`; + in `text`
    assert!(icon_in(&pic, &r, Button::Undo, AREA_LINE));
    assert!(icon_in(&pic, &r, Button::Redo, AREA_LINE));
    assert!(icon_in(&pic, &r, Button::ZoomIn, TEXT));
    // a panel on: icon and word in `selected`
    r.key("i", false, false);
    let pic = r.draw();
    assert_eq!(label(&pic, "INSPECTOR").unwrap().colour, SELECTED);
    assert!(icon_in(&pic, &r, Button::Inspector, SELECTED));
    // rounded, not cut: 37.6 % is said 38 %
    assert_eq!(patchcord::ui::toolbar::percent(0.376), "38%");
    assert_eq!(patchcord::ui::toolbar::percent(0.374), "37%");
    // − at zoom-min in `area-line`; the number ends where it did, − and + where they were
    let (minus, plus) = (place(&r, Button::ZoomOut), place(&r, Button::ZoomIn));
    r.app.pointer_moved([400.0, 400.0]);
    for _ in 0..60 {
        r.app.wheel(Wheel::Lines(-1.0));
    }
    assert_eq!(r.app.view().zoom, ZOOM_MIN);
    let pic = r.draw();
    assert!(icon_in(&pic, &r, Button::ZoomOut, AREA_LINE));
    assert_eq!(zoom(&pic).x, z.x);
    assert_ne!(zoom(&pic).text, z.text);
    assert_eq!(
        (place(&r, Button::ZoomOut), place(&r, Button::ZoomIn)),
        (minus, plus)
    );
    // + at zoom-max
    for _ in 0..120 {
        r.app.wheel(Wheel::Lines(1.0));
    }
    assert_eq!(r.app.view().zoom, ZOOM_MAX);
    let pic = r.draw();
    assert!(icon_in(&pic, &r, Button::ZoomIn, AREA_LINE));
    assert_eq!(zoom(&pic).text, "300%");
    assert_eq!(zoom(&pic).x, z.x);
}

#[test]
fn ui_engine_toolbar_03() {
    let mut r = running();
    let over = |r: &mut Running, b: Button| {
        let at = middle(&place(r, b));
        r.app.pointer_moved(at);
        r.app.tip().unwrap_or_default().to_string()
    };
    for (button, said) in [
        (
            Button::View,
            "Engine: every node, port and link as a block diagram",
        ),
        (Button::Arrange, "Arrange the graph afresh · A"),
        (Button::Fit, "Fit the whole graph in the window · F"),
        (Button::ActualSize, "Zoom 100% · Ctrl+0"),
        (Button::ZoomOut, "Zoom out · Ctrl+-"),
        (Button::ZoomIn, "Zoom in · Ctrl+="),
        (Button::Find, "Find a node · Ctrl+F"),
        (Button::UnderTheHood, "Under the hood · U"),
        (Button::Inspector, "Inspector · I"),
        (Button::Undo, "Nothing to undo · Ctrl+Z"),
        (Button::Redo, "Nothing to redo · Ctrl+Shift+Z"),
    ] {
        assert_eq!(over(&mut r, button), said);
    }
    // the ground under the button turns `sheet`, the view's too
    over(&mut r, Button::View);
    let pic = r.draw();
    assert!(looks_in(&pic, place(&r, Button::View)).contains(&Look::solid(SHEET)));
    over(&mut r, Button::Fit);
    let pic = r.draw();
    assert!(looks_in(&pic, place(&r, Button::Fit)).contains(&Look::solid(SHEET)));
    over(&mut r, Button::ZoomIn);
    let pic = r.draw();
    assert!(!looks_in(&pic, place(&r, Button::Fit)).contains(&Look::solid(SHEET)));
    assert!(looks_in(&pic, place(&r, Button::ZoomIn)).contains(&Look::solid(SHEET)));
    // the pointer off the toolbar: no tooltip, no ground
    r.app.pointer_moved([400.0, 400.0]);
    assert_eq!(r.app.tip(), None);
    // a link taken away: undo says it links it again, redo has nothing yet
    r.click(r.link_middle(51));
    r.named(NamedKey::Delete);
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(None),
    });
    r.send(Update::Remove(51));
    r.draw();
    let link = "Firefox output_FR → Speakers playback_FR";
    assert_eq!(
        over(&mut r, Button::Undo),
        format!("Undo · link {link} again · Ctrl+Z")
    );
    assert_eq!(over(&mut r, Button::Redo), "Nothing to redo · Ctrl+Shift+Z");
    // a click on undo, the pointer still: it says at once what there is to undo now
    let undo = middle(&place(&r, Button::Undo));
    r.app.pointer_moved(undo);
    r.app.press();
    r.app.release();
    assert_eq!(r.app.tip(), Some("Nothing to undo · Ctrl+Z"));
    let asked = r.asked();
    r.send(Update::Done {
        request: request(&asked[0]),
        result: Ok(Some(60)),
    });
    let made = Dump::new()
        .link(60, (10, 12), (20, 22), "active")
        .0
        .remove(0);
    r.send(Update::Put(made));
    r.draw();
    assert_eq!(over(&mut r, Button::Undo), "Nothing to undo · Ctrl+Z");
    // Ctrl+Shift+Z, the pointer over redo: done again, it has nothing more to say it will do
    r.app.pointer_moved(middle(&place(&r, Button::Redo)));
    assert_eq!(
        r.app.tip().map(String::from),
        Some(format!("Redo · take the link {link} away · Ctrl+Shift+Z"))
    );
    r.key("z", true, true);
    assert_eq!(r.app.tip(), Some("Nothing to redo · Ctrl+Shift+Z"));
    let asked = r.asked();
    assert!(
        matches!(
            asked[..],
            [patchcord::pipewire::Command::Unlink { link: 60, .. }]
        ),
        "{asked:?}"
    );

    // UI-ENGINE-TOOLBAR-03's table: what undo and redo say of each step.
    {
        use patchcord::engine::link::{Ends, Step};
        use patchcord::ui::toolbar::{State, tooltip};
        let r = running();
        let g = r.app.graph();
        let (fl, fr) = (
            Ends::between(g, 11, 21).unwrap(),
            Ends::between(g, 11, 22).unwrap(),
        );
        let said = |undo: Option<&Step>, redo: Option<&Step>| {
            let state = State {
                undo,
                redo,
                lost: false,
                zoom: 1.0,
                zoom_min: false,
                zoom_max: false,
                inspector: false,
                under_the_hood: false,
                devices: false,
                find: None,
            };
            (tooltip(Button::Undo, &state), tooltip(Button::Redo, &state))
        };
        let link = "Firefox output_FL → Speakers playback_FL";
        let made = Step::Made(fl.clone());
        assert_eq!(
            said(Some(&made), Some(&made)),
            (
                format!("Undo · take the link {link} away · Ctrl+Z"),
                format!("Redo · link {link} again · Ctrl+Shift+Z")
            ),
            "a link made"
        );
        let moved = Step::Moved {
            from: fl.clone(),
            to: fr.clone(),
        };
        assert_eq!(
            said(Some(&moved), Some(&moved)),
            (
                "Undo · move the link back to Speakers playback_FL · Ctrl+Z".to_string(),
                "Redo · move the link to Speakers playback_FR · Ctrl+Shift+Z".to_string()
            ),
            "a link's end moved"
        );
    }
}

#[test]
fn ui_engine_toolbar_04() {
    let mut r = running();
    // narrowing the window: the find field gives up room first, then arrange, fit and 1:1,
    // then the panels; each only while it still doesn't fit
    let mut seen = Vec::new();
    let mut width = 1280.0;
    while width >= 300.0 {
        let pic = draw_at(&mut r, width);
        let state = (
            label(&pic, "Find a node").is_some(),
            label(&pic, "ARRANGE").is_some(),
            label(&pic, "INSPECTOR").is_some(),
        );
        if seen.last() != Some(&state) {
            seen.push(state);
        }
        width -= 10.0;
    }
    assert_eq!(
        seen,
        [
            (true, true, true),
            (false, true, true),
            (false, false, true),
            (false, false, false)
        ]
    );
    // at its narrowest, the find field closed, it still fits the least width it asks for,
    // nothing over anything
    let least = r.app.toolbar().least_width;
    assert!(least > 300.0 && least < 1280.0, "{least}");
    draw_at(&mut r, least);
    let (find, under) = (place(&r, Button::Find), place(&r, Button::UnderTheHood));
    assert!(find[0] + find[2] < under[0], "{find:?} {under:?}");
    // the window at its narrowest, the find field opened and typed on far past its room: at
    // least `find-min` wide, over the panels' buttons, what is typed cut at its start
    r.key("f", true, false);
    for c in "a long name of a node typed on and on".chars() {
        r.key(&c.to_string(), false, false);
    }
    let pic = draw_at(&mut r, least);
    assert_eq!(r.app.toolbar().least_width, least, "the same, open or not");
    assert!(
        label(&pic, "INSPECTOR").is_none(),
        "the panels their icons alone"
    );
    let drawn = pic.drawn();
    let field = drawn
        .iter()
        .find(|d| d.look == Look::solid(FIELD_GROUND))
        .unwrap();
    let xs = field.points.iter().map(|p| p[0]);
    let (left, right) = (
        xs.clone().fold(f32::MAX, f32::min),
        xs.fold(f32::MIN, f32::max),
    );
    assert!(right - left >= FIND_MIN - 0.5, "{left}..{right}");
    assert!(right <= least, "inside the window: {right} of {least}");
    // over a panel's button: a click there is the field's, the panel stays as it was
    let covered = [Button::Devices, Button::UnderTheHood, Button::Inspector]
        .into_iter()
        .map(|b| place(&r, b))
        .find(|b| middle(b)[0] < right)
        .expect("the field over a panel's button");
    let kept = r.app.kept_state();
    r.click(middle(&covered));
    let now = r.app.kept_state();
    assert_eq!(
        (now.devices, now.under_the_hood.on, now.inspector.on),
        (kept.devices, kept.under_the_hood.on, kept.inspector.on),
        "no panel turned on or off"
    );
    assert!(
        pic.labels.iter().any(|l| l.text.starts_with('…')),
        "what is typed cut at its start"
    );
    // a wide window: as wide as it needs, up to `find-max`
    let pic = draw_at(&mut r, 1280.0);
    let drawn = pic.drawn();
    let field = drawn
        .iter()
        .find(|d| d.look == Look::solid(FIELD_GROUND))
        .unwrap();
    let xs = field.points.iter().map(|p| p[0]);
    let wide = xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min);
    assert!(
        wide > right - left + 50.0 && wide <= FIND_MAX + 0.5,
        "{wide}"
    );
}
