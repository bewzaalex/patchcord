//! Where the graph is in the window: its zoom and where it has been moved
//! (BEHAVIOR-ENGINE-NAV-01..04). A point of the scene is at `scene × zoom + pan` in the window's
//! logical pixels.

use crate::tokens::{ZOOM_MAX, ZOOM_MIN};

/// Room left round the graph when it is fit to the window.
const FIT_MARGIN: f32 = 20.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub zoom: f32,
    pub pan: [f32; 2],
}

impl Default for View {
    fn default() -> View {
        View {
            zoom: 1.0,
            pan: [0.0, 0.0],
        }
    }
}

impl View {
    /// Zooms by `factor` about a point of the window, which stays where it is, between
    /// `zoom-min` and `zoom-max` (BEHAVIOR-ENGINE-NAV-01).
    pub fn zoom_at(&mut self, at: [f32; 2], factor: f32) {
        let zoom = (self.zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
        let scene = self.to_scene(at);
        self.zoom = zoom;
        self.pan = [at[0] - scene[0] * zoom, at[1] - scene[1] * zoom];
    }

    /// Moves the graph by a distance in the window (BEHAVIOR-ENGINE-NAV-02).
    pub fn move_by(&mut self, by: [f32; 2]) {
        self.pan = [self.pan[0] + by[0], self.pan[1] + by[1]];
    }

    /// Zooms and moves so what is drawn within `bounds` (left, top, right, bottom, in the scene)
    /// fits `room`, a part of the window: x, y, width, height (BEHAVIOR-ENGINE-NAV-03).
    pub fn fit(&mut self, bounds: [f32; 4], room: [f32; 4]) {
        let [x, y, w, h] = room;
        let size = [bounds[2] - bounds[0], bounds[3] - bounds[1]];
        let inner = [
            (w - 2.0 * FIT_MARGIN).max(1.0),
            (h - 2.0 * FIT_MARGIN).max(1.0),
        ];
        self.zoom = (inner[0] / size[0].max(1.0))
            .min(inner[1] / size[1].max(1.0))
            .clamp(ZOOM_MIN, ZOOM_MAX);
        self.pan = [
            x + (w - size[0] * self.zoom) / 2.0 - bounds[0] * self.zoom,
            y + (h - size[1] * self.zoom) / 2.0 - bounds[1] * self.zoom,
        ];
        // wider or taller than fits at the least zoom: its left, or its top, in sight, where it
        // begins as text is read
        if size[0] * self.zoom > inner[0] {
            self.pan[0] = x + FIT_MARGIN - bounds[0] * self.zoom;
        }
        if size[1] * self.zoom > inner[1] {
            self.pan[1] = y + FIT_MARGIN - bounds[1] * self.zoom;
        }
    }

    /// Zoom 100 %, about a point of the window, which stays where it is (BEHAVIOR-ENGINE-NAV-03).
    pub fn actual_size(&mut self, at: [f32; 2]) {
        // set, not multiplied by its inverse, which in f32 now and then gives 0.99999994
        let scene = self.to_scene(at);
        self.zoom = 1.0;
        self.pan = [at[0] - scene[0], at[1] - scene[1]];
    }

    /// Where a point of the scene is in the window.
    pub fn to_window(&self, scene: [f32; 2]) -> [f32; 2] {
        [
            scene[0] * self.zoom + self.pan[0],
            scene[1] * self.zoom + self.pan[1],
        ]
    }

    pub fn to_scene(&self, at: [f32; 2]) -> [f32; 2] {
        [
            (at[0] - self.pan[0]) / self.zoom,
            (at[1] - self.pan[1]) / self.zoom,
        ]
    }
}
