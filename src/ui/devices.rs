//! Devices: every audio device's profile, its nodes' routes, and the default input and output,
//! in a panel in the graph's upper left corner, or a band across the top where it doesn't fit
//! (spec/ui/engine.md «Devices»,
//! spec/behavior/engine.md «Devices»; design/ui/engine/devices.png).

use crate::model::{Choice, Device, DeviceNode, Way};
use crate::render::picture::{
    Face, Label, Look, Picture, Rect, circle, closed, inside, rounded_corners, rounded_rect,
};
use crate::tokens::{
    AREA_LINE, DEVICES_BAND_MAX, DEVICES_NAME_MIN, DEVICES_PROFILE_MIN, DEVICES_ROUTE_MIN,
    DEVICES_ROW, FIELD_HEIGHT, LINE_WIDTH, PANEL_GROUND, PANEL_RADIUS, SELECTED, SHADOW_DROP,
    SHEET, SIZE_FIELD, TEXT, TEXT_DIM,
};

/// The card's sizes as the approved mockup has them: the room at its sides and between its
/// columns, a radio button's place before its route, the titles' line and the room under the
/// last line; a field's words from its left, ▾ from its right, the room ▾ takes; the radio
/// button's ring and dot; the corners of the card and of a field or a list; where a word's
/// baseline stands in a line, and a list's room above and below its lines.
const SIDE: f32 = 12.0;
const GAP: f32 = 12.0;
const BEFORE_ROUTE: f32 = 30.0;
const RADIO_FROM_ROUTE: f32 = 13.0;
const TITLES: f32 = 30.0;
const TITLE_BASELINE: f32 = 19.0;
const UNDER: f32 = 8.0;
const FIELD_WORDS: f32 = 7.0;
const FIELD_ARROW: f32 = 11.0;
const FIELD_PAD: f32 = 30.0;
const RING: f32 = 5.0;
const DOT: f32 = 2.4;
const RING_LINE: f32 = 1.3;
const FIELD_RADIUS: f32 = 3.0;
const LIST_RADIUS: f32 = 4.0;
const BASELINE: f32 = 16.0;
const LIST_PAD: f32 = 4.0;
/// A field's top in its line, and a list's room from its field.
const FIELD_TOP: f32 = 2.0;
const LIST_GAP: f32 = 2.0;
/// What a profile or a route PipeWire says is not available says, and its room in a list.
const NOT_AVAILABLE: &str = "not available";
const NOT_AVAILABLE_PAD: f32 = 24.0;

/// A field to choose from: a device's profile, or a node's route (UI-ENGINE-DEVICES-04), by
/// their ids: as the devices change, it stays on the same one (BEHAVIOR-ENGINE-DEVICES-05).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Profile { device: u32 },
    Route { device: u32, node: u32 },
}

/// What is asked of PipeWire, as the user chose it (BEHAVIOR-ENGINE-DEVICES-02..04).
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Profile {
        device: u32,
        index: u32,
        device_name: String,
        profile: String,
    },
    Route {
        device: u32,
        index: u32,
        place: u32,
        /// The node, as its block names it (UI-MESSAGES-TEXT-16).
        node: String,
        route: String,
    },
    Default {
        sink: bool,
        node_name: String,
        /// The node, as its block names it (UI-MESSAGES-TEXT-17).
        node: String,
    },
}

/// What a press did.
pub enum Press {
    /// Not on the card nor a list.
    Missed,
    Taken,
    Ask(Ask),
}

/// Each column as wide as the longest it may ever show (UI-ENGINE-DEVICES-03).
struct Columns {
    name: f32,
    profile: f32,
    route: f32,
}

impl Columns {
    /// From every device's name, every profile any offers, every route either direction offers;
    /// in a room too narrow, each giving up its share of what it has over its least.
    fn of(
        devices: &[Device],
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        room: f32,
    ) -> Columns {
        let longest = |texts: &mut dyn Iterator<Item = String>,
                       m: &mut dyn FnMut(&str, Face, f32) -> f32| {
            texts
                .map(|t| m(&t, Face::Sans, SIZE_FIELD))
                .fold(0.0_f32, f32::max)
        };
        let name = devices
            .iter()
            .map(|d| {
                let told = d
                    .told
                    .as_ref()
                    .map_or(0.0, |t| measure(&told_words(t), Face::Sans, SIZE_FIELD));
                measure(&d.name, Face::SansBold, SIZE_FIELD) + told
            })
            .fold(0.0_f32, f32::max);
        let profile = longest(
            &mut devices
                .iter()
                .flat_map(|d| d.profiles.iter().chain(&d.profile))
                .map(|p| p.description.clone()),
            measure,
        ) + FIELD_PAD;
        let route = longest(
            &mut devices.iter().flat_map(|d| {
                // every route the device offers in any of its profiles, so that a profile
                // chosen never moves the column; the routes its nodes have now
                let offered = d
                    .offered
                    .iter()
                    .chain(d.nodes.iter().filter_map(|n| n.route.as_ref()));
                // a node with no route: its name in its route's place
                let names = d
                    .nodes
                    .iter()
                    .filter(|n| n.route.is_none())
                    .map(|n| n.block.clone());
                offered.map(|r| r.description.clone()).chain(names)
            }),
            measure,
        ) + FIELD_PAD;
        let mut widths = [name.max(DEVICES_NAME_MIN.min(name)), profile, route];
        let least = [DEVICES_NAME_MIN, DEVICES_PROFILE_MIN, DEVICES_ROUTE_MIN];
        let fixed = 2.0 * SIDE + GAP + 2.0 * BEFORE_ROUTE;
        let room = room - fixed;
        let need = widths[0] + widths[1] + 2.0 * widths[2];
        if need > room {
            let spare = [0, 1, 2].map(|i| (widths[i] - least[i]).max(0.0));
            let all = spare[0] + spare[1] + 2.0 * spare[2];
            let by = if all > 0.0 {
                ((need - room) / all).min(1.0)
            } else {
                0.0
            };
            widths = [0, 1, 2].map(|i| widths[i] - spare[i] * by);
        }
        // a band in a window too narrow even for the least: each below it by its share of its
        // width (UI-ENGINE-DEVICES-03)
        let need = widths[0] + widths[1] + 2.0 * widths[2];
        if need > room {
            let by = room.max(0.0) / need;
            widths = widths.map(|w| w * by);
        }
        let [name, profile, route] = widths;
        Columns {
            name,
            profile,
            route,
        }
    }

    fn x_profile(&self) -> f32 {
        SIDE + self.name + GAP
    }
    fn x_in(&self) -> f32 {
        self.x_profile() + self.profile + BEFORE_ROUTE
    }
    fn x_out(&self) -> f32 {
        self.x_in() + self.route + BEFORE_ROUTE
    }
    fn width(&self) -> f32 {
        self.x_out() + self.route + SIDE
    }
}

/// What tells a device from another of its name, after its name (UI-ENGINE-DEVICES-02).
fn told_words(told: &str) -> String {
    format!(" · {told}")
}

/// The card with each column at its least (UI-ENGINE-DEVICES-01, 03).
fn least_width() -> f32 {
    2.0 * SIDE
        + GAP
        + 2.0 * BEFORE_ROUTE
        + DEVICES_NAME_MIN
        + DEVICES_PROFILE_MIN
        + 2.0 * DEVICES_ROUTE_MIN
}

/// A device's lines: as many as it has nodes of one direction, one at least.
fn lines(d: &Device) -> usize {
    let count = |w: Way| d.nodes.iter().filter(|n| n.way == w).count();
    count(Way::In).max(count(Way::Out)).max(1)
}

/// The card as last drawn: where each thing stands, for the pointer.
#[derive(Default)]
struct Drawn {
    card: Option<Rect>,
    fields: Vec<(Field, Rect)>,
    /// Each radio button: its device's and its node's ids, and where it stands.
    radios: Vec<(u32, u32, Rect)>,
    /// What is cut, whole, by where it stands (UI-ENGINE-DEVICES-03).
    cut: Vec<(Rect, String)>,
    /// The list open: its rectangle, and its lines.
    list: Option<(Rect, Vec<ListLine>)>,
}

/// A line of a list: where it stands, and what it chooses; none for one PipeWire says is not
/// available, which can't be chosen (BEHAVIOR-ENGINE-DEVICES-02, 03).
type ListLine = (Rect, Option<u32>);

pub struct Devices {
    pub on: bool,
    /// `render.shadows`: whether its lists cast a shadow; the panel's is the panels'
    /// (UI-ENGINE-LINE-02).
    shadows: bool,
    open: Option<Field>,
    /// The devices as last drawn, for what a press chooses.
    shown: Vec<Device>,
    drawn: Drawn,
    /// The list's line under the pointer, on `sheet`.
    hover: Option<usize>,
    /// Its lines scrolled under its titles, where they don't fit (BEHAVIOR-ENGINE-DEVICES-06).
    scroll: super::sheet::Scroll,
}

impl Devices {
    pub fn new(on: bool, shadows: bool) -> Devices {
        Devices {
            on,
            shadows,
            open: None,
            shown: Vec::new(),
            drawn: Drawn::default(),
            hover: None,
            scroll: super::sheet::Scroll::default(),
        }
    }

    /// The devices as PipeWire has them now, after a change of the graph
    /// (BEHAVIOR-ENGINE-DEVICES-05).
    pub fn refresh(&mut self, objects: &crate::model::Objects, graph: &crate::model::Graph) {
        self.shown = crate::model::devices(objects, graph);
        // a list whose device or node went closes, nothing chosen (BEHAVIOR-ENGINE-DEVICES-05)
        let still = match self.open {
            Some(Field::Profile { device }) => self.device(device).is_some(),
            Some(Field::Route { device, node }) => self.node(device, node).is_some(),
            None => true,
        };
        if !still {
            self.close();
        }
    }

    /// A device shown, by its id.
    fn device(&self, id: u32) -> Option<&Device> {
        self.shown.iter().find(|d| d.id == id)
    }

    /// A node shown, by its device's id and its own, with its device.
    fn node(&self, device: u32, node: u32) -> Option<(&Device, &DeviceNode)> {
        let d = self.device(device)?;
        Some((d, d.nodes.iter().find(|n| n.id == node)?))
    }

    /// How high the panel is: its titles, its lines, the room under them.
    fn height(&self) -> f32 {
        let rows: usize = self.shown.iter().map(lines).sum();
        TITLES + rows as f32 * DEVICES_ROW + UNDER
    }

    /// Whether it is a band across the top: on, and its least wider than the graph's room
    /// `graph_width` wide (UI-ENGINE-DEVICES-01).
    fn banded(&self, graph_width: f32) -> bool {
        self.on && graph_width < least_width()
    }

    /// How much of the window's top it takes under the toolbar: the band's height, no more
    /// than half the window `window_height` high; or nothing as a panel in the corner
    /// (UI-ENGINE-DEVICES-01, UI-ENGINE-TOOLBAR-01).
    pub fn band(&self, graph_width: f32, window_height: f32) -> f32 {
        if self.banded(graph_width) {
            self.height().min(window_height * DEVICES_BAND_MAX)
        } else {
            0.0
        }
    }

    /// Where the panel covers the graph's room, `room` high, as last drawn: its rectangle;
    /// none where Devices is off or a band (BEHAVIOR-ENGINE-NAV-03). Before it is first drawn,
    /// as high as its lines, as wide as nothing is known yet.
    pub fn card_cover(&self, graph_width: f32, room: f32) -> Option<Rect> {
        if !self.on || self.banded(graph_width) {
            return None;
        }
        Some(
            self.drawn
                .card
                .unwrap_or([0.0, 0.0, 0.0, self.height().min(room)]),
        )
    }

    /// Where it stands, under the toolbar whose bottom is `top`, in a window `window` large
    /// whose graph's room is `graph_width` wide and ends at `room_bottom`: a panel against the
    /// room's left and top, or a band across the window where its least doesn't fit; and its
    /// free corner's radius, none for a band or where it reaches another panel
    /// (UI-ENGINE-DEVICES-01).
    fn placed(
        &self,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        top: f32,
        window: [f32; 2],
        graph_width: f32,
        room_bottom: f32,
    ) -> (Rect, f32, Columns) {
        if self.banded(graph_width) {
            // its columns from its left, as wide as they need, in the window's width; its
            // height the band's, under the toolbar to where the graph's room begins
            let col = Columns::of(&self.shown, measure, window[0]);
            let height = self.band(graph_width, window[1]);
            return ([0.0, top, window[0], height], 0.0, col);
        }
        // no lower than the room's bottom: its lines scroll there (UI-ENGINE-DEVICES-01)
        let height = self.height().min(room_bottom - top);
        let col = Columns::of(&self.shown, measure, graph_width);
        let rect = [0.0, top, col.width(), height];
        let meets = rect[2] >= graph_width - 0.5 || top + height >= room_bottom - 0.5;
        (rect, if meets { 0.0 } else { PANEL_RADIUS }, col)
    }

    /// Its shape as it casts the panels' shadow, where it is on: its place and its corner's
    /// radius (UI-ENGINE-LINE-02).
    pub fn shape(
        &self,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        top: f32,
        window: [f32; 2],
        graph_width: f32,
        room_bottom: f32,
    ) -> Option<(Rect, f32)> {
        self.on.then(|| {
            let (rect, radius, _) = self.placed(measure, top, window, graph_width, room_bottom);
            (rect, radius)
        })
    }

    /// D, or its button (BEHAVIOR-ENGINE-DEVICES-01).
    pub fn toggle(&mut self) {
        self.set_on(!self.on);
    }

    /// Turned on or off (BEHAVIOR-ENGINE-PANELS-01).
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
        self.open = None;
    }

    /// Whether a list is open: Esc closes it (spec/behavior/keys.md).
    pub fn list_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn close(&mut self) {
        self.open = None;
        self.hover = None;
    }

    /// Whether a point of the window is on the card or its list.
    pub fn over(&self, at: [f32; 2]) -> bool {
        self.on
            && (self.drawn.card.is_some_and(|r| inside(at, r))
                || self
                    .drawn
                    .list
                    .as_ref()
                    .is_some_and(|(r, _)| inside(at, *r)))
    }

    /// Drawn under the toolbar, whose bottom is `top`, in a window `window` large whose
    /// graph's room is `graph_width` wide and ends at `room_bottom`: a panel against the room's
    /// left and top, or where its least doesn't fit, a band across the window
    /// (UI-ENGINE-DEVICES-01..05). Its shadow is drawn with the other panels' (`shape`).
    pub fn draw(
        &mut self,
        pic: &mut Picture,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        top: f32,
        window: [f32; 2],
        graph_width: f32,
        room_bottom: f32,
    ) {
        self.drawn = Drawn::default();
        if !self.on {
            return;
        }
        let (card, radius, col) = self.placed(measure, top, window, graph_width, room_bottom);
        let [x, y, w, h] = card;
        // square against the room's edges; its free corner, the lower right, rounded, square
        // where it reaches another panel (radius 0)
        let shape = rounded_corners(x, y, w, h, [0.0, radius, 0.0, 0.0]);
        let ground = pic.plain(Look::solid(PANEL_GROUND));
        pic.fan(&shape, ground);
        // one line at its right and bottom, none at the window's edges nor where another
        // panel's line stands (UI-ENGINE-LINE-01): a band's under it alone
        let meets_right = self.banded(graph_width) || w >= graph_width - 0.5;
        let meets_bottom = y + h >= room_bottom - 0.5;
        let edge = pic.plain(Look::solid(AREA_LINE));
        // the shape from its top right round to its bottom left: its right, its corner, its bottom
        let right_and_bottom = &shape[..shape.len() - 1];
        let line: Vec<[f32; 2]> = match (meets_right, meets_bottom) {
            (false, false) => right_and_bottom.to_vec(),
            (true, false) => vec![[x + w, y + h], [x, y + h]],
            (false, true) => vec![[x + w, y], [x + w, y + h]],
            (true, true) => Vec::new(),
        };
        if !line.is_empty() {
            pic.line(&line, LINE_WIDTH, edge);
        }
        self.drawn.card = Some(card);
        // each title cut, as words are, where its column is narrower than it
        let titles = [
            ("DEVICE", SIDE),
            ("PROFILE", col.x_profile()),
            ("DEFAULT INPUT", col.x_in() - BEFORE_ROUTE + GAP),
            ("DEFAULT OUTPUT", col.x_out() - BEFORE_ROUTE + GAP),
        ];
        for (k, (title, dx)) in titles.iter().enumerate() {
            let next = titles.get(k + 1).map_or(col.width() - SIDE + GAP, |t| t.1);
            let room = next - dx - GAP;
            pic.labels.push(Label::new(
                *title,
                Face::MonoTracked,
                crate::tokens::SIZE_HEADING,
                TEXT_DIM,
                [x + dx, y + TITLE_BASELINE],
                room,
            ));
            if measure(title, Face::MonoTracked, crate::tokens::SIZE_HEADING) > room {
                self.drawn
                    .cut
                    .push(([x + dx, y, room, TITLES], title.to_string()));
            }
        }
        // its lines under its titles, scrolled where they don't fit, held to where they are
        // seen: a line out of sight drawn nowhere, taking no press (BEHAVIOR-ENGINE-DEVICES-06)
        let rows = [x, y + TITLES, w, h - TITLES];
        self.scroll.fit(
            super::sheet::Sheet {
                sheet: card,
                content: rows,
                text_x: x,
                first_baseline: y + TITLES,
            },
            self.height() - TITLES,
        );
        let (labels, fields, radios, cut) = (
            pic.labels.len(),
            self.drawn.fields.len(),
            self.drawn.radios.len(),
            self.drawn.cut.len(),
        );
        pic.clip(Some(rows));
        let mut top = y + TITLES - self.scroll.offset;
        let shown = std::mem::take(&mut self.shown);
        for d in shown.iter() {
            self.device_line(pic, measure, &col, [x, top], d);
            top += lines(d) as f32 * DEVICES_ROW;
        }
        self.shown = shown;
        pic.clip(None);
        for label in &mut pic.labels[labels..] {
            label.clip = Some(rows);
        }
        let seen = |r: Rect| within(r, rows);
        let fields: Vec<_> = self.drawn.fields.drain(fields..).collect();
        self.drawn
            .fields
            .extend(fields.into_iter().filter_map(|(f, r)| Some((f, seen(r)?))));
        let radios: Vec<_> = self.drawn.radios.drain(radios..).collect();
        self.drawn.radios.extend(
            radios
                .into_iter()
                .filter_map(|(d, n, r)| Some((d, n, seen(r)?))),
        );
        let cut: Vec<_> = self.drawn.cut.drain(cut..).collect();
        self.drawn
            .cut
            .extend(cut.into_iter().filter_map(|(r, t)| Some((seen(r)?, t))));
        self.scroll.draw(pic);
    }

    /// The wheel over it scrolls its lines, where they don't fit (BEHAVIOR-ENGINE-DEVICES-06).
    pub fn wheel(&mut self, lines: f32, pixels: f32) {
        self.scroll.wheel(lines, pixels);
    }

    /// The pointer moved, its scrollbar's thumb taken: its lines follow. True when they did.
    pub fn drag(&mut self, at: [f32; 2]) -> bool {
        self.scroll.drag(at)
    }

    /// Let go: its thumb, if taken. True when it was.
    pub fn release(&mut self) -> bool {
        self.scroll.release()
    }

    /// A device's lines: its name, its profile, and for each node its radio button and route.
    fn device_line(
        &mut self,
        pic: &mut Picture,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        col: &Columns,
        [x, top]: [f32; 2],
        d: &Device,
    ) {
        let off = d.off();
        let ink = if off { TEXT_DIM } else { TEXT };
        // its name, bold; what tells it from another of its name after it, dim
        let name_w = measure(&d.name, Face::SansBold, SIZE_FIELD);
        let whole = d.shown();
        let at = [x + SIDE, top + BASELINE];
        pic.labels.push(Label::new(
            d.name.clone(),
            Face::SansBold,
            SIZE_FIELD,
            ink,
            at,
            col.name,
        ));
        if let Some(t) = &d.told {
            let room = col.name - name_w;
            if room > 0.0 {
                pic.labels.push(Label::new(
                    told_words(t),
                    Face::Sans,
                    SIZE_FIELD,
                    TEXT_DIM,
                    [at[0] + name_w, at[1]],
                    room,
                ));
            }
        }
        let told_w = d
            .told
            .as_ref()
            .map_or(0.0, |t| measure(&told_words(t), Face::Sans, SIZE_FIELD));
        if name_w + told_w > col.name {
            self.drawn
                .cut
                .push(([x + SIDE, top, col.name, DEVICES_ROW], whole));
        }
        let profile = d.profile.as_ref().map_or("", |p| p.description.as_str());
        self.field(
            pic,
            measure,
            Field::Profile { device: d.id },
            [x + col.x_profile(), top],
            col.profile,
            profile,
            ink,
        );
        if off {
            return;
        }
        for way in [Way::In, Way::Out] {
            let dx = if way == Way::In {
                col.x_in()
            } else {
                col.x_out()
            };
            for (k, node) in d.nodes.iter().filter(|n| n.way == way).enumerate() {
                let line = top + k as f32 * DEVICES_ROW;
                radio(
                    pic,
                    [x + dx - RADIO_FROM_ROUTE, line + DEVICES_ROW / 2.0 + 1.0],
                    node.default,
                );
                self.drawn.radios.push((
                    d.id,
                    node.id,
                    [x + dx - BEFORE_ROUTE, line, BEFORE_ROUTE, DEVICES_ROW],
                ));
                // its route; with none, its name as its block says it, dim: it still takes
                // and gives sound
                let (route, ink) = match &node.route {
                    Some(p) => (p.description.as_str(), TEXT),
                    None => (node.block.as_str(), TEXT_DIM),
                };
                let to_choose = match node.route {
                    Some(_) => node.routes.len() > 1,
                    None => !node.routes.is_empty(),
                };
                if to_choose {
                    self.field(
                        pic,
                        measure,
                        Field::Route {
                            device: d.id,
                            node: node.id,
                        },
                        [x + dx, line],
                        col.route,
                        route,
                        ink,
                    );
                } else {
                    // nothing to choose: said, where a chosen one's words stand
                    let w = col.route - FIELD_WORDS;
                    pic.labels.push(Label::new(
                        route,
                        Face::Sans,
                        SIZE_FIELD,
                        ink,
                        [x + dx + FIELD_WORDS, line + BASELINE],
                        w,
                    ));
                    if measure(route, Face::Sans, SIZE_FIELD) > w {
                        self.drawn
                            .cut
                            .push(([x + dx, line, col.route, DEVICES_ROW], route.to_string()));
                    }
                }
            }
        }
    }

    /// A field to choose from: its value, then ▾, on `sheet` (UI-ENGINE-DEVICES-04).
    #[allow(clippy::too_many_arguments)]
    fn field(
        &mut self,
        pic: &mut Picture,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        field: Field,
        [x, line]: [f32; 2],
        w: f32,
        value: &str,
        ink: crate::tokens::Colour,
    ) {
        let rect = [x, line + FIELD_TOP, w, FIELD_HEIGHT];
        let ground = pic.plain(Look::solid(SHEET));
        pic.fan(
            &rounded_rect(rect[0], rect[1], w, FIELD_HEIGHT, FIELD_RADIUS),
            ground,
        );
        let edge = pic.plain(Look::solid(AREA_LINE));
        pic.line(
            &closed(rounded_rect(
                rect[0],
                rect[1],
                w,
                FIELD_HEIGHT,
                FIELD_RADIUS,
            )),
            1.0,
            edge,
        );
        let room = w - FIELD_PAD + FIELD_WORDS - 1.0;
        pic.labels.push(Label::new(
            value,
            Face::Sans,
            SIZE_FIELD,
            ink,
            [x + FIELD_WORDS, line + BASELINE],
            room,
        ));
        pic.labels.push(Label::new(
            "▾",
            Face::Sans,
            SIZE_FIELD - 1.0,
            TEXT_DIM,
            [x + w - FIELD_ARROW, line + BASELINE],
            FIELD_ARROW,
        ));
        if measure(value, Face::Sans, SIZE_FIELD) > room {
            self.drawn.cut.push((rect, value.to_string()));
        }
        self.drawn.fields.push((field, rect));
    }

    /// The open list, over all else (`Picture::float`): every choice, the one chosen now in
    /// `selected`, the one under the pointer on `sheet`; a profile or a route not available dim,
    /// said so
    /// (UI-ENGINE-DEVICES-04). Under its field, or over it where `bottom` comes first; from
    /// the field's left edge, moved left where it would cross `right`.
    pub fn draw_list(
        &mut self,
        pic: &mut Picture,
        measure: &mut dyn FnMut(&str, Face, f32) -> f32,
        [right, bottom]: [f32; 2],
    ) {
        let Some(field) = self.open else { return };
        let Some((_, at)) = self.drawn.fields.iter().find(|(f, _)| *f == field).copied() else {
            self.open = None;
            return;
        };
        let shown = match field {
            Field::Profile { device } => self
                .device(device)
                .map(|d| (d.profiles.clone(), d.profile.as_ref().map(|p| p.index))),
            Field::Route { device, node } => self
                .node(device, node)
                .map(|(_, n)| (n.routes.clone(), n.route.as_ref().map(|p| p.index))),
        };
        let Some((choices, now)) = shown else {
            self.close();
            return;
        };
        // as wide as its field, wider only where a choice, and «not available» beside one that
        // is, wouldn't fit
        let said =
            measure(NOT_AVAILABLE, Face::Mono, crate::tokens::SIZE_HEADING) + NOT_AVAILABLE_PAD;
        let needs = |c: &Choice, m: &mut dyn FnMut(&str, Face, f32) -> f32| {
            m(&c.description, Face::Sans, SIZE_FIELD)
                + if c.not_available { said } else { 0.0 }
                + 2.0 * FIELD_WORDS
                + LIST_PAD
        };
        let width = choices
            .iter()
            .map(|c| needs(c, measure))
            .fold(at[2], f32::max);
        let height = choices.len() as f32 * DEVICES_ROW + 2.0 * LIST_PAD;
        let mut y = at[1] + at[3] + LIST_GAP;
        if y + height > bottom {
            y = at[1] - LIST_GAP - height;
        }
        let x = (at[0].min(right - width)).max(0.0);
        let rect = [x, y, width, height];
        pic.float();
        if self.shadows {
            super::sheet::shadow(pic, rect, LIST_RADIUS, SHADOW_DROP);
        }
        let ground = pic.plain(Look::solid(PANEL_GROUND));
        pic.fan(
            &rounded_rect(rect[0], y, width, height, LIST_RADIUS),
            ground,
        );
        let edge = pic.plain(Look::solid(AREA_LINE));
        pic.line(
            &closed(rounded_rect(rect[0], y, width, height, LIST_RADIUS)),
            1.0,
            edge,
        );
        let mut lines = Vec::new();
        for (k, c) in choices.iter().enumerate() {
            let line = [
                rect[0] + 2.0,
                y + LIST_PAD + k as f32 * DEVICES_ROW,
                width - 4.0,
                DEVICES_ROW,
            ];
            if self.hover == Some(k) {
                let under = pic.plain(Look::solid(SHEET));
                pic.fan(
                    &rounded_rect(line[0], line[1], line[2], line[3], FIELD_RADIUS),
                    under,
                );
            }
            let ink = if Some(c.index) == now {
                SELECTED
            } else if c.not_available {
                TEXT_DIM
            } else {
                TEXT
            };
            pic.labels.push(Label::new(
                c.description.clone(),
                Face::Sans,
                SIZE_FIELD,
                ink,
                [rect[0] + FIELD_WORDS + 3.0, line[1] + BASELINE],
                width,
            ));
            if c.not_available {
                pic.labels.push(
                    Label::new(
                        NOT_AVAILABLE,
                        Face::Mono,
                        crate::tokens::SIZE_HEADING,
                        TEXT_DIM,
                        [rect[0] + width - FIELD_WORDS - 1.0, line[1] + BASELINE],
                        width,
                    )
                    .to_left(true),
                );
            }
            lines.push((line, (!c.not_available).then_some(c.index)));
        }
        self.drawn.list = Some((rect, lines));
    }

    /// The pointer moved: the list's line under it on `sheet`. True when that changed.
    pub fn hover(&mut self, at: [f32; 2]) -> bool {
        let hover = self.drawn.list.as_ref().and_then(|(_, lines)| {
            // one not available is not on `sheet`: it can't be chosen (UI-ENGINE-DEVICES-04)
            lines
                .iter()
                .position(|(r, can)| can.is_some() && inside(at, *r))
        });
        let changed = hover != self.hover;
        self.hover = hover;
        changed
    }

    /// The whole of what is cut, under the pointer (UI-ENGINE-DEVICES-03).
    pub fn tip_at(&self, at: [f32; 2]) -> Option<String> {
        if self
            .drawn
            .list
            .as_ref()
            .is_some_and(|(r, _)| inside(at, *r))
        {
            return None;
        }
        self.drawn
            .cut
            .iter()
            .find(|(r, _)| inside(at, *r))
            .map(|(_, t)| t.clone())
    }

    /// A press: on an open list's line, that choice asked, unless PipeWire says it is not
    /// available; elsewhere with a list open, it closes;
    /// on a field, its list opens or closes; on a radio button that is off, its node asked to be
    /// the default (BEHAVIOR-ENGINE-DEVICES-02..04).
    pub fn press(&mut self, at: [f32; 2]) -> Press {
        if !self.on {
            return Press::Missed;
        }
        if let Some(field) = self.open {
            let line =
                self.drawn.list.as_ref().and_then(|(_, lines)| {
                    lines.iter().find(|(r, _)| inside(at, *r)).map(|(_, i)| *i)
                });
            return match line {
                // one not available: nothing asked, the list stays open
                Some(None) => Press::Taken,
                Some(Some(index)) => {
                    self.close();
                    self.ask_choice(field, index)
                        .map_or(Press::Taken, Press::Ask)
                }
                // a click anywhere else closes it, nothing chosen
                None => {
                    self.close();
                    Press::Taken
                }
            };
        }
        // its scrollbar's thumb taken, to drag (BEHAVIOR-ENGINE-DEVICES-06)
        if self.scroll.press(at) {
            return Press::Taken;
        }
        if let Some((field, _)) = self.drawn.fields.iter().find(|(_, r)| inside(at, *r)) {
            self.open = Some(*field);
            return Press::Taken;
        }
        if let Some((d, n, _)) = self
            .drawn
            .radios
            .iter()
            .find(|(_, _, r)| inside(at, *r))
            .copied()
        {
            // the node shown there; gone since it was drawn, nothing asked
            let Some((_, node)) = self.node(d, n) else {
                return Press::Taken;
            };
            if node.default {
                return Press::Taken;
            }
            return Press::Ask(Ask::Default {
                sink: node.way == Way::Out,
                node_name: node.name.clone(),
                node: node.block.clone(),
            });
        }
        if self.drawn.card.is_some_and(|r| inside(at, r)) {
            return Press::Taken;
        }
        Press::Missed
    }

    /// What a choice in a list asks; nothing for what is chosen already, nor where its device
    /// or node, or the choice, is gone (BEHAVIOR-ENGINE-DEVICES-02, 05).
    fn ask_choice(&self, field: Field, index: u32) -> Option<Ask> {
        match field {
            Field::Profile { device } => {
                let d = self.device(device)?;
                if d.profile.as_ref().map(|p| p.index) == Some(index) {
                    return None;
                }
                let profile = d
                    .profiles
                    .iter()
                    .find(|p| p.index == index)?
                    .description
                    .clone();
                Some(Ask::Profile {
                    device: d.id,
                    index,
                    device_name: d.shown(),
                    profile,
                })
            }
            Field::Route { device, node } => {
                let (d, n) = self.node(device, node)?;
                if n.route.as_ref().map(|p| p.index) == Some(index) {
                    return None;
                }
                let route = n
                    .routes
                    .iter()
                    .find(|p| p.index == index)?
                    .description
                    .clone();
                Some(Ask::Route {
                    device: d.id,
                    index,
                    place: n.device_index?,
                    node: n.block.clone(),
                    route,
                })
            }
        }
    }
}

/// A radio button: the default a ring with its dot in `selected`, another a ring in `text-dim`
/// (UI-ENGINE-DEVICES-05).
fn radio(pic: &mut Picture, mid: [f32; 2], on: bool) {
    let ink = pic.plain(Look::solid(if on { SELECTED } else { TEXT_DIM }));
    pic.line(&closed(circle(mid, RING)), RING_LINE, ink);
    if on {
        pic.fan(&circle(mid, DOT), ink);
    }
}

/// The part of `r` within `room`; none where nothing of it is.
fn within([x, y, w, h]: Rect, [rx, ry, rw, rh]: Rect) -> Option<Rect> {
    let (left, top) = (x.max(rx), y.max(ry));
    let (right, bottom) = ((x + w).min(rx + rw), (y + h).min(ry + rh));
    (right > left && bottom > top).then_some([left, top, right - left, bottom - top])
}
