// Plain colours, without light: the panel around the view, its lettering and the tracer of a shot.

import bevy_pbr::render::forward_io::VertexOutput;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> color: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var out = color;
    @if(VERTEX_COLORS) {
        out *= in.color;
    }
    return out;
}
