//! The pointer over Patchcord's panels (spec/integration/desktop.md «CURSOR»).

mod common;

use patchcord::config::State;
use patchcord::model::{Graph, Objects};
use patchcord::render::picture::Picture;
use patchcord::ui::inspector::Inspector;

#[test]
fn integration_desktop_cursor_02() {
    let window = [1280.0, 800.0];
    let mut panel = State::default().inspector;
    panel.on = true;
    let mut inspector = Inspector::new(panel);
    let objects = Objects::default();
    let graph = Graph::default();
    let place = inspector.place(window, 0.0, window[1]);
    let mut pic = Picture::default();
    inspector.draw(
        &mut pic,
        &mut |_: &str, _: f32| 1,
        place,
        &objects,
        &graph,
        None,
    );

    let edge = window[0] - 460.0;
    assert!(inspector.frame.resizes([edge, 400.0]), "over the left edge");
    assert!(
        inspector.frame.resizes([edge + 3.0, 400.0]),
        "within its reach"
    );
    assert!(
        !inspector.frame.resizes([edge - 40.0, 400.0]),
        "over the graph: the default pointer"
    );
    assert!(
        !inspector.frame.resizes([edge + 100.0, 400.0]),
        "inside the panel: the default pointer"
    );

    // while dragged, wherever the pointer is
    inspector.press([edge, 400.0]);
    assert!(inspector.frame.resizes([edge - 300.0, 100.0]));
    inspector.frame.release();
    assert!(!inspector.frame.resizes([edge - 300.0, 100.0]));

    // the inspector off: no edge at all
    inspector.toggle();
    let mut pic = Picture::default();
    inspector.draw(
        &mut pic,
        &mut |_: &str, _: f32| 1,
        place,
        &objects,
        &graph,
        None,
    );
    assert!(!inspector.frame.resizes([edge, 400.0]));

    // as Patchcord shows it: over Under the hood's top edge the up-and-down resize cursor, over
    // the inspector's left edge the left-and-right one, elsewhere the default pointer
    use winit::window::CursorIcon;
    let mut r = common::Running::new(common::Dump::new());
    r.key("i", false, false);
    r.key("u", false, false);
    r.draw();
    let top = window[1] - 330.0;
    r.app.pointer_moved([300.0, top]);
    assert_eq!(r.app.pointer_shape(), CursorIcon::NsResize);
    r.app.pointer_moved([window[0] - 460.0, 200.0]);
    assert_eq!(r.app.pointer_shape(), CursorIcon::EwResize);
    r.app.pointer_moved([300.0, 200.0]);
    assert_eq!(r.app.pointer_shape(), CursorIcon::Default);
}
