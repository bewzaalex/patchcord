// Engine's graph and the window over it. A vertex says where it is, how far along its line,
// and whose it is; the element's colour and dashes come from a table of looks
// (render/picture.rs). Dashes are cut here, and a shadow's soft edge is worked out here.

struct View {
    scale: vec2<f32>,   // scene → clip space
    offset: vec2<f32>,
};
struct Style {
    colour: vec4<f32>,  // premultiplied
    dash: vec2<f32>,    // on, off (on 0: solid)
    soft: vec2<f32>,    // a shadow's sigma (0: not a shadow), its box's corner radius
    caster: vec4<f32>,  // the box that casts it: x, y, width, height
};
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> styles: array<Style>;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) along: f32,
    @location(1) @interpolate(flat) element: u32,
    @location(2) at: vec2<f32>,
};

@vertex
fn vs_main(@location(0) p: vec2<f32>, @location(1) along: f32, @location(2) element: u32) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(p * view.scale + view.offset, 0.0, 1.0);
    out.along = along;
    out.element = element;
    out.at = p;
    return out;
}

// erf, to within 0.0002 (Abramowitz and Stegun 7.1.26): WGSL has none.
fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.3275911 * abs(x));
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
        + 0.254829592) * t * exp(-x * x);
    return sign(x) * y;
}

// How much of a shadow falls at a point: its box blurred by a Gaussian, worked out from how far
// the point is from the rounded box's edge, as a straight edge blurred is.
fn shadow(s: Style, at: vec2<f32>) -> f32 {
    let half = s.caster.zw * 0.5;
    let r = min(s.soft.y, min(half.x, half.y));
    let q = abs(at - (s.caster.xy + half)) - half + vec2<f32>(r);
    let d = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
    return 0.5 * (1.0 - erf(d / (s.soft.x * 1.41421356)));
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let s = styles[in.element];
    if (s.soft.x > 0.0) { return s.colour * shadow(s, in.at); }
    if (s.dash.x > 0.0 && (in.along % (s.dash.x + s.dash.y)) > s.dash.x) { discard; }
    return s.colour;
}
