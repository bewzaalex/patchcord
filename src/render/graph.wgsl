// Engine's graph. A vertex says where it is (in the scene), how far along its line, and
// whose it is; the element's colour and dashes come from a table of looks (render/picture.rs).
// Dashes are cut here.

struct View {
    scale: vec2<f32>,   // scene → clip space
    offset: vec2<f32>,
};
struct Style {
    colour: vec4<f32>,  // premultiplied
    dash: vec2<f32>,    // on, off (on 0: solid)
    _pad: vec2<f32>,
};
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> styles: array<Style>;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) along: f32,
    @location(1) @interpolate(flat) element: u32,
};

@vertex
fn vs_main(@location(0) p: vec2<f32>, @location(1) along: f32, @location(2) element: u32) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(p * view.scale + view.offset, 0.0, 1.0);
    out.along = along;
    out.element = element;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let s = styles[in.element];
    if (s.dash.x > 0.0 && (in.along % (s.dash.x + s.dash.y)) > s.dash.x) { discard; }
    return s.colour;
}
