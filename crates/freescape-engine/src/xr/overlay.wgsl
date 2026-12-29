// Unlit overlay for the VR hands, panels and vignette.

@group(3) @binding(0) var<uniform> color: vec4<f32>;
@group(3) @binding(1) var<uniform> params: vec4<f32>;
@group(3) @binding(2) var tex: texture_2d<f32>;
@group(3) @binding(3) var tex_sampler: sampler;

struct FragmentInput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@fragment fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let texel = textureSample(tex, tex_sampler, in.uv);
    if (params.x > 0.5) {
        // Quad is 5.5 m wide, 1 m away: r is the tangent of the view angle.
        let r = length(in.uv - 0.5) * 5.5;
        let edge = 0.85 * smoothstep(0.55, 0.8, r) + 0.15 * smoothstep(0.8, 1.1, r);
        return vec4<f32>(color.rgb * color.a * edge, color.a * edge);
    }
    return vec4<f32>(texel.rgb * color.rgb * color.a, texel.a * color.a);
}
