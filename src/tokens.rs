//! The numbers and colours of spec/tokens.md, by their names there; a part of a row's value the
//! code needs alone is named after its row (`SHADOW_ALPHA`: `shadow`'s 80 %).

/// An sRGB colour, 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour(pub [f32; 3]);

const fn hex(v: u32) -> Colour {
    Colour([
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ])
}

impl Colour {
    /// This colour laid over `under` at `alpha`, as one solid colour.
    pub fn over(self, under: Colour, alpha: f32) -> Colour {
        let (a, b) = (under.0, self.0);
        Colour([
            a[0] + (b[0] - a[0]) * alpha,
            a[1] + (b[1] - a[1]) * alpha,
            a[2] + (b[2] - a[2]) * alpha,
        ])
    }
}

pub const BACKGROUND: Colour = hex(0x1d1f23);
pub const BLOCK: Colour = hex(0x2b2e34);
pub const TEXT: Colour = hex(0xe3e5e8);
pub const TEXT_DIM: Colour = hex(0x8b9098);
pub const SELECTED: Colour = hex(0xf5bf5b);
pub const ERROR: Colour = hex(0xff3b3b);
pub const PILL: Colour = hex(0x363a41);
/// `tip-ground`, `field-ground`, `panel-ground`, `sheet`, `tab-behind`, `scrollbar`, `own-note`
pub const TIP_GROUND: Colour = hex(0x0f1013);
pub const FIELD_GROUND: Colour = hex(0x16181b);
pub const PANEL_GROUND: Colour = hex(0x202226);
pub const SHEET: Colour = hex(0x2a2d33);
pub const TAB_BEHIND: Colour = hex(0x1c1e22);
pub const SCROLLBAR: Colour = hex(0x4a4e56);
pub const OWN_NOTE: Colour = hex(0x2a2618);
pub const PORT_DOT_RING: Colour = hex(0x111215);
pub const GROUP_LINE: Colour = hex(0x8b9098);
/// `area-title`, `area-line`
pub const AREA_TITLE: Colour = hex(0xd99a3c);
pub const AREA_LINE: Colour = hex(0x3a3e46);

pub const ORIGIN_HARDWARE: Colour = hex(0x6ab1f3);
pub const ORIGIN_PROGRAM: Colour = hex(0xbe95ec);
pub const ORIGIN_VIRTUAL: Colour = hex(0x4dcbc4);
pub const ORIGIN_NETWORK: Colour = hex(0xf19e6a);
pub const ORIGIN_INTERNAL: Colour = hex(0xa4a4a4);
pub const ORIGIN_PATCHCORD: Colour = hex(0x79c77c);
pub const ORIGIN_UNKNOWN: Colour = hex(0xef7d88);

pub const PORT_FRONT: Colour = hex(0xf6aca0);
pub const PORT_CENTER: Colour = hex(0xdb8916);
pub const PORT_LFE: Colour = hex(0xd9d85a);
pub const PORT_REAR: Colour = hex(0x54edb7);
pub const PORT_SIDE: Colour = hex(0x63b092);
pub const PORT_MONO: Colour = hex(0x75e6fa);
pub const PORT_OTHER: Colour = hex(0xa8b5f9);
pub const PORT_MIDI: Colour = hex(0xf8b8f3);
pub const PORT_VIDEO: Colour = hex(0xd979b5);

/// `link-paused`
pub const LINK_PAUSED: f32 = 0.38;
/// `dim`
pub const DIM: f32 = 0.25;

/// `size-name`, `size-detail`, `size-carries`, `size-port`, `size-title`
pub const SIZE_NAME: f32 = 12.5;
pub const SIZE_DETAIL: f32 = 9.0;
pub const SIZE_CARRIES: f32 = 10.0;
pub const SIZE_PORT: f32 = 9.5;
pub const SIZE_TITLE: f32 = 9.0;
/// `size-area`, `size-toolbar`
pub const SIZE_AREA: f32 = 10.0;
pub const SIZE_TOOLBAR: f32 = 9.5;

/// `frame-line`, `frame-radius`, `port-dot`, `pill-pad`, `pill-gap`, `pill-far`
pub const FRAME_LINE: f32 = 1.6;
pub const FRAME_RADIUS: f32 = 6.0;
pub const PORT_DOT: f32 = 9.2;
pub const PILL_PAD: f32 = 12.0;
pub const PILL_GAP: f32 = 16.0;
pub const PILL_FAR: f32 = 48.0;
/// `link-width`, `link-dash`
pub const LINK_WIDTH: f32 = 1.8;
pub const LINK_DASH: [f32; 2] = [6.0, 4.0];
/// `group-dash`: a group's frame and its arrows
pub const GROUP_DASH: [f32; 2] = [5.0, 4.0];

/// `error-mark-link`, `error-mark-node`: an error mark's disc across, its cross's arms across, its
/// cross's lines; a node's ring (UI-ENGINE-AREA-04)
pub const ERROR_MARK_LINK: [f32; 3] = [14.0, 6.0, 1.8];
pub const ERROR_MARK_NODE: [f32; 3] = [22.0, 9.0, 2.4];
/// `error-mark-node`'s ring, 2 px
pub const ERROR_MARK_RING: f32 = 2.0;
/// `size-error-link`, `size-error-node`: the reason under a link's mark (`font-mono`), a node's
/// (`font-sans`)
pub const SIZE_ERROR_LINK: f32 = 8.5;
pub const SIZE_ERROR_NODE: f32 = 10.0;
/// `error-box`: the box a node's reason stands on: its height, its corners, its room each side
pub const ERROR_BOX: [f32; 3] = [17.0, 4.0, 8.0];
/// `link-hit`, `link-width-selected`, `frame-line-selected`
pub const LINK_HIT: f32 = 6.0;
pub const LINK_WIDTH_SELECTED: f32 = 2.6;
pub const FRAME_LINE_SELECTED: f32 = 2.6;
/// `selected-ink`
pub const SELECTED_INK: Colour = hex(0x2a1d05);
/// `dim-dash`
pub const DIM_DASH: [f32; 2] = [2.0, 3.0];

/// `zoom-min`, `zoom-max`
pub const ZOOM_MIN: f32 = 0.25;
pub const ZOOM_MAX: f32 = 3.0;

/// `column-pitch`, `block-gap`, `chain-gap`, `group-top`, `group-margin`,
/// `group-bottom`, `loop-gap`, `slot`, `slot-up`, `frame-clear`
pub const COLUMN_PITCH: f32 = 290.0;
pub const BLOCK_GAP: f32 = 26.0;
pub const CHAIN_GAP: f32 = 52.0;
pub const GROUP_TOP: f32 = 12.0;
pub const GROUP_MARGIN: f32 = 8.0;
pub const GROUP_BOTTOM: f32 = 8.0;
pub const LOOP_GAP: f32 = 13.0;
pub const LOOP_REACH: f32 = 40.0;
/// `not-linked-columns`: how many columns wide the nodes with no link stand, with no chain to
/// take the width from (UI-ENGINE-AREA-01).
pub const NOT_LINKED_COLUMNS: usize = 4;
pub const SLOT: f32 = 112.0;
pub const SLOT_UP: f32 = 0.35;
pub const FRAME_CLEAR: f32 = 12.0;

/// `toolbar-height`, `toolbar-icon`, `find-min`, `find-max`
pub const TOOLBAR_HEIGHT: f32 = 24.0;
pub const TOOLBAR_ICON: f32 = 14.0;
pub const FIND_MIN: f32 = 140.0;
pub const FIND_MAX: f32 = 360.0;

/// `inspector-width`, `uth-height`: the panels, the first time they open
pub const INSPECTOR_WIDTH: f32 = 460.0;
pub const UTH_HEIGHT: f32 = 330.0;
/// `inspector-min`, `uth-min`: the panels at their least; at their most, half the window's
/// width and height (`inspector-max`, `uth-max`)
pub const INSPECTOR_MIN: f32 = 320.0;
pub const UTH_MIN: f32 = 160.0;
/// `small-width`, `small-height`: a window narrower or lower is small, one panel at a time
/// (BEHAVIOR-ENGINE-PANELS-01).
pub const SMALL_WIDTH: f32 = 700.0;
pub const SMALL_HEIGHT: f32 = 450.0;

/// `block-width`; `block-head`: the name, the id and class, what it carries; `port-row`
pub const BLOCK_WIDTH: f32 = 230.0;
pub const BLOCK_HEAD: f32 = 46.0;
pub const PORT_ROW: f32 = 17.0;

/// `carry-pull`: the most a carried link held to no port reaches out of its port's side
pub const CARRY_PULL: f32 = 80.0;

/// `reread-after`: how long the graph is still before nodes are read again
pub const REREAD_AFTER: std::time::Duration = std::time::Duration::from_secs(1);
/// `codec-switch-wait`: the longest a Bluetooth device's codec switch is waited for
/// (BEHAVIOR-ENGINE-DEVICES-02).
pub const CODEC_SWITCH_WAIT: std::time::Duration = std::time::Duration::from_secs(90);
/// `read-depth`: how deep a param or a metadata value is read (INTEGRATION-PIPEWIRE-READ-01)
pub const READ_DEPTH: usize = 128;
/// `layout-stop`: past it a layout's search stops where it is, so a graph too big for it never
/// holds the window up (UI-ENGINE-LAYOUT-03)
pub const LAYOUT_STOP: std::time::Duration = std::time::Duration::from_secs(1);

/// `events-kept`: the most events Under the hood keeps
pub const EVENTS_KEPT: usize = 1000;
/// `messages-kept`: the most messages Under the hood keeps (UI-ENGINE-UTH-07)
pub const MESSAGES_KEPT: usize = 1000;

/// `message-time`, `toast-count`, `toast-share`, `toast-min`, `toast-max`, `toast-spine`
pub const MESSAGE_TIME: std::time::Duration = std::time::Duration::from_secs(6);
pub const TOAST_COUNT: usize = 3;
pub const TOAST_SHARE: f32 = 0.4;
pub const TOAST_MIN: f32 = 360.0;
pub const TOAST_MAX: f32 = 640.0;
pub const TOAST_SPINE: f32 = 9.0;
/// `link-snap`, `edge-zone`
pub const LINK_SNAP: f32 = 14.0;
pub const EDGE_ZONE: f32 = 40.0;
/// `edge-speed`: how far the graph moves each 16 ms with a link carried at the very edge
pub const EDGE_SPEED: f32 = 12.0;
/// `zoom-step`: one step of the wheel, or Ctrl+= or Ctrl+-
pub const ZOOM_STEP: f32 = 1.197;
/// `drag-from`: a press that moves less is a click, not a drag
pub const DRAG_FROM: f32 = 4.0;
/// `grip-inset`: how far inside a panel from its edge the three dots that say it drags stand
/// (UI-ENGINE-LINE-01).
pub const GRIP_INSET: f32 = 5.0;
/// `tip-offset`: a tooltip right of and below the pointer (UI-ENGINE-TIP-01).
pub const TIP_OFFSET: [f32; 2] = [14.0, 18.0];
/// `reconnect-time`: between tries to connect to PipeWire again (INTEGRATION-PIPEWIRE-LOST-01)
pub const RECONNECT_TIME: std::time::Duration = std::time::Duration::from_secs(3);
/// `graph-update`: the longest a change in the graph may take to appear (UI-ENGINE-SHOWN-05)
pub const GRAPH_UPDATE: std::time::Duration = std::time::Duration::from_millis(100);
/// `smooth-samples`: samples a pixel when edges are smoothed (INTEGRATION-DESKTOP-RENDER-02)
pub const SMOOTH_SAMPLES: u32 = 4;
/// `undo-steps`: how many steps of undo are kept, when the configuration doesn't say
pub const UNDO_STEPS: usize = 100;

/// `shadow`: black at `SHADOW_ALPHA`, blurred `shadow-blur`, `shadow-drop` below what casts it
pub const SHADOW: Colour = hex(0x000000);
/// `shadow`'s 80 %
pub const SHADOW_ALPHA: f32 = 0.8;
pub const SHADOW_BLUR: f32 = 10.0;
pub const SHADOW_DROP: f32 = 6.0;
/// `scene-light`: its colours from its middle out, each where it stands, a share of its reach
/// (UI-ENGINE-LIGHT-01)
pub const SCENE_LIGHT: [(f32, Colour); 3] = [
    (0.0, hex(0x302f31)),
    (0.55, hex(0x1e1f22)),
    (1.0, hex(0x111214)),
];
/// `scene-light-middle`: across the graph's room's width, down its height
pub const SCENE_LIGHT_MIDDLE: [f32; 2] = [0.5, 0.45];
/// `scene-light-reach`: of the room's width across, of its height up and down
pub const SCENE_LIGHT_REACH: f32 = 0.7;

/// `size-field`, `field-height`: a field's words, and its height
pub const SIZE_FIELD: f32 = 11.0;
/// `font-size-base`, `font-size` with nothing set: the size the window's parts' tokens are
/// given for; at `font-size` they are drawn at its share of this (INTEGRATION-DESKTOP-FONTS-03)
pub const FONT_SIZE_BASE: f32 = 11.0;
/// `font-size-least`, `font-size-most`: `font.size`'s least and most (spec/behavior/config.md)
pub const FONT_SIZE_LEAST: f32 = 6.0;
pub const FONT_SIZE_MOST: f32 = 32.0;
/// `size-heading`: a table's column titles, `font-mono`, letters spread a tenth of the size
pub const SIZE_HEADING: f32 = 9.0;
/// `line-width`: a line parting Engine's parts (UI-ENGINE-LINE-01)
pub const LINE_WIDTH: f32 = 1.0;
/// `find-edge`: the open find field's edge (BEHAVIOR-ENGINE-FIND-01)
pub const FIND_EDGE: f32 = 1.2;
/// `window-size`, `window-least-height` (INTEGRATION-DESKTOP-WINDOW-03)
pub const WINDOW_SIZE: [f32; 2] = [1280.0, 800.0];
pub const WINDOW_LEAST_HEIGHT: f32 = 200.0;
pub const FIELD_HEIGHT: f32 = 20.0;

/// `panel-radius`: Devices' free corner (UI-ENGINE-DEVICES-01)
pub const PANEL_RADIUS: f32 = 6.0;
/// `devices-row`, `devices-name-min`, `devices-profile-min`, `devices-route-min`
pub const DEVICES_ROW: f32 = 24.0;
pub const DEVICES_NAME_MIN: f32 = 90.0;
pub const DEVICES_PROFILE_MIN: f32 = 130.0;
pub const DEVICES_ROUTE_MIN: f32 = 100.0;
/// `devices-band-max`: Devices as a band at its highest, of the window's height
/// (UI-ENGINE-DEVICES-01)
pub const DEVICES_BAND_MAX: f32 = 0.5;
