// The surfaces of the shown rooms: flat or dithered palette colours, without
// light. With PORTALS defined, every pixel follows its own view ray from
// doorway to doorway, so each room is cut to exactly what its doorway shows,
// for whatever camera (or eye) is drawing.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
    view_transformations::{direction_view_to_world, frag_coord_to_ndc, position_ndc_to_view},
};

// Must match portals.rs.
const MAX_NODES: u32 = 8u;
const MAX_DEPTH: u32 = 4u;
const MAX_EDGES: u32 = 6u;

// Must match portals/surface.rs.
const PANEL: u32 = 1u;
const TRIM: u32 = 2u;
const GROUND: u32 = 4u;
const SKIN: u32 = 8u;
const SKY: u32 = 16u;
const SOLID: u32 = 32u;
const DITHER: u32 = 64u;
const LENDER: u32 = 128u;
const STIPPLE: u32 = 16u;

/// One unit of the original game.
const UNIT: f32 = 0.03125;
/// Depth factor that puts everything behind a doorway behind the next room.
const BAND: f32 = 9.5367431640625e-7;

struct Node {
    /// Unit normal pointing through the doorway, and its distance.
    plane: vec4<f32>,
    parent: u32,
    edge_count: u32,
    /// Its own doorways: first node and one past the last.
    first: u32,
    end: u32,
    /// Half spaces whose intersection with the plane is the opening.
    edges: array<vec4<f32>, MAX_EDGES>,
}

struct World {
    palette: array<vec4<f32>, 48>,
    nodes: array<Node, MAX_NODES>,
    sky: vec4<f32>,
    /// The room this surface belongs to: 0 = where the player is, else node + 1.
    room: u32,
    /// One past the last doorway of the first room.
    root_end: u32,
    /// Side of a surface-fixed ground checker cell; 0 = one screen pixel.
    dither_cell: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> world: World;

struct FragmentOutput {
    @location(0) color: vec4<f32>,
    @if(PORTALS) @builtin(frag_depth) depth: f32,
}

/// Distance along the ray to doorway `i`, or 0 if the ray misses it.
@if(PORTALS)
fn reach(i: u32, eye: vec3<f32>, dir: vec3<f32>) -> f32 {
    let plane = world.nodes[i].plane;
    let speed = dot(plane.xyz, dir);
    if speed <= 0.0 {
        return 0.0;
    }
    let t = (plane.w - dot(plane.xyz, eye)) / speed;
    let hit = eye + dir * t;
    for (var e = 0u; e < world.nodes[i].edge_count; e++) {
        let edge = world.nodes[i].edges[e];
        if dot(edge.xyz, hit) < edge.w {
            return 0.0;
        }
    }
    return t;
}

/// The rooms seen through this room's doorways: first node and one past the last.
@if(PORTALS)
fn doorways(room: u32) -> vec2<u32> {
    if room == 0u {
        return vec2<u32>(0u, world.root_end);
    }
    return vec2<u32>(world.nodes[room - 1u].first, world.nodes[room - 1u].end);
}

/// Whether a point of a black panel lies on a doorway that shows its room.
/// Panels stand a little off the plane of the doorway.
@if(PORTALS)
fn is_doorway(p: vec3<f32>) -> bool {
    let own = doorways(world.room);
    for (var i = own.x; i < own.y; i++) {
        let plane = world.nodes[i].plane;
        var on = abs(dot(plane.xyz, p) - plane.w) <= UNIT;
        for (var e = 0u; e < world.nodes[i].edge_count; e++) {
            let edge = world.nodes[i].edges[e];
            on = on && dot(edge.xyz, p) >= edge.w - 0.002;
        }
        if on {
            return true;
        }
    }
    return false;
}

/// The room the ray enters next, and where; 0 = it stays in this one.
@if(PORTALS)
fn next_room(from_room: u32, eye: vec3<f32>, dir: vec3<f32>, t_from: f32) -> vec2<f32> {
    let own = doorways(from_room);
    var best = vec2<f32>(0.0, 0.0);
    for (var i = own.x; i < own.y; i++) {
        let t = reach(i, eye, dir);
        if t > t_from && (best.x == 0.0 || t < best.y) {
            best = vec2<f32>(f32(i + 1u), t);
        }
    }
    return best;
}

fn ground_checker(in: VertexOutput, width: vec2<f32>, a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {
    // VR: a checker fixed to the ground. A screen-space pattern would differ
    // between the eyes. Box-filtered, so it fades to the mean colour far away.
    if world.dither_cell > 0.0 {
        let p = in.uv / world.dither_cell;
        let w = max(width / world.dither_cell, vec2<f32>(0.0001));
        let i = 2.0 * (abs(fract((p - 0.5 * w) * 0.5) - 0.5)
            - abs(fract((p + 0.5 * w) * 0.5) - 0.5)) / w;
        return mix(a, b, 0.5 - 0.5 * i.x * i.y);
    }
    // ScummVM's tinygl picks the colour per screen pixel (gfx_tinygl.cpp:480);
    // this phase is the one measured against its captures.
    let px = i32(floor(in.position.x));
    let py = i32(floor(in.position.y));
    let sy = (py - 2) % 32;
    let sx = px % 32;
    let byte_val = select(0x55i, 0xAAi, (sy % 4) < 2);
    let bit = 1i << u32(7i - (sx % 8));
    return select(a, b, (byte_val & bit) != 0);
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let width = fwidth(in.uv);
    let code = u32(round(in.uv_b.x));
    let flags = u32(round(in.uv_b.y));
    var out: FragmentOutput;

    @if(PORTALS) {
        let eye = view.world_position;
        let ndc = frag_coord_to_ndc(vec4<f32>(in.position.xy, 1.0, 1.0));
        let dir = normalize(direction_view_to_world(position_ndc_to_view(vec3<f32>(ndc.xy, 1.0))));
        let p = in.world_position.xyz;

        if world.room > 0u {
            // Only what lies beyond the doorway, and not the wall it is cut
            // into. Window frames and bars stand out of the wall on purpose.
            let own = world.nodes[world.room - 1u].plane;
            let beyond = dot(own.xyz, p) - own.w;
            var nearest = 0.0;
            if (flags & TRIM) != 0u {
                nearest = -8.0 * UNIT;
            } else if abs(dot(in.world_normal, own.xyz)) > 0.9 {
                nearest = UNIT;
            }
            if beyond < nearest {
                discard;
            }
            // Never seen from inside the room: black outer skins and the
            // inside of solids cut open by the doorway plane.
            if (flags & SKIN) != 0u
                || ((flags & SOLID) != 0u && dot(in.world_normal, dir) > 0.0) {
                discard;
            }
            // Most of a room is out of sight: leave before the costly part.
            for (var r = world.room; r > 0u; r = world.nodes[r - 1u].parent) {
                if reach(r - 1u, eye, dir) <= 0.0 {
                    discard;
                }
            }
        }

        // The rooms this pixel's ray passes, and where this surface's room is
        // among them.
        var here = world.room == 0u;
        var room = 0u;
        var t = 0.0;
        var after = 0u;
        var next = vec4<f32>(0.0);
        for (var step = 0u; step < MAX_DEPTH; step++) {
            let found = next_room(room, eye, dir, t);
            room = u32(found.x);
            if room == 0u {
                break;
            }
            t = found.y;
            if here {
                if after == 0u {
                    next = world.nodes[room - 1u].plane;
                }
                after++;
            }
            here = here || room == world.room;
        }
        if !here {
            discard;
        }

        if (flags & PANEL) != 0u && is_doorway(p) {
            discard;
        }

        out.depth = in.position.z;
        if after > 0u {
            let beyond = dot(next.xyz, p) - next.w;
            if (flags & LENDER) != 0u && abs(beyond) <= 9.0 * UNIT {
                discard;
            }
            if beyond > -UNIT {
                out.depth *= pow(BAND, f32(after));
            }
        }
    }

    if (flags & SKY) != 0u {
        out.color = world.sky;
        return out;
    }
    let a = world.palette[code % 64u];
    let b = world.palette[code / 64u];
    out.color = a;
    if (flags & GROUND) != 0u {
        out.color = ground_checker(in, width, a, b);
    } else if (flags & DITHER) != 0u {
        // Two by two cells: first, stippled second / second, stippled first.
        let cell = vec2<u32>(fract(in.uv) * 2.0);
        let plain = select(code % 64u, code / 64u - STIPPLE, cell.y == 1u);
        let stippled = select(code / 64u, code % 64u + STIPPLE, cell.y == 1u);
        out.color = world.palette[select(plain, stippled, cell.x == 1u)];
    }
    return out;
}
