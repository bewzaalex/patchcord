//! Where a tooltip stands (spec/ui/engine.md «Tooltips»).

mod common;

use common::{Running, WINDOW};
use patchcord::render::picture::Look;
use patchcord::tokens::{TIP_GROUND, TIP_OFFSET, TOOLBAR_HEIGHT};
use patchcord::ui::tip_place;
use patchcord::ui::toolbar::Button;

#[test]
fn ui_engine_tip_01() {
    let size = [120.0, 22.0];
    // room enough: `tip-offset` right of and below the pointer
    assert_eq!(
        tip_place([300.0, 300.0], size, WINDOW),
        [300.0 + TIP_OFFSET[0], 300.0 + TIP_OFFSET[1]]
    );
    // at the right edge: moved left as far as it must, still below
    assert_eq!(
        tip_place([1250.0, 300.0], size, WINDOW),
        [WINDOW[0] - size[0], 300.0 + TIP_OFFSET[1]]
    );
    // at the bottom edge: above the pointer
    assert_eq!(
        tip_place([300.0, 790.0], size, WINDOW),
        [300.0 + TIP_OFFSET[0], 790.0 - size[1]]
    );
    // wider than the window: from its left edge
    assert_eq!(tip_place([300.0, 300.0], [2000.0, 22.0], WINDOW)[0], 0.0);

    // the inspector's button, at the window's right: its tooltip drawn whole in the window
    let mut r = Running::new(common::Dump::new());
    r.draw();
    let [x, y, w, h] = r.app.toolbar().button(Button::Inspector).unwrap();
    r.app.pointer_moved([x + w / 2.0, y + h / 2.0]);
    let tip = r.app.tip().unwrap().to_string();
    let pic = r.draw();
    let label = pic.labels.iter().find(|l| l.text == tip).unwrap();
    assert!(label.baseline > TOOLBAR_HEIGHT, "below the pointer");
    let drawn = pic.drawn();
    let ground = drawn
        .iter()
        .find(|d| d.look == Look::solid(TIP_GROUND))
        .unwrap();
    let right = ground.points.iter().map(|p| p[0]).fold(0.0, f32::max);
    assert!(right <= WINDOW[0] + 0.01, "{right}");
    assert!(label.x > 0.0 && label.x + label.width <= right);
}
