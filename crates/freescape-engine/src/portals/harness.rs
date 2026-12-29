//! Checks of the view through doorways without a window: part of `--smoke`,
//! `--portal-stats`, and `--render-portals [dir]`, which draws on the GPU.

use bevy::app::PluginsState;
use bevy::camera::{RenderTarget, Viewport};
use bevy::diagnostic::{DiagnosticPath, DiagnosticsStore};
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::time::TimeUpdateStrategy;
use freescape_data::AreaView;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use super::*;
use crate::{BorderCam, BotState, Sfx, control::ControlIntent};

/// Every room's doorways at the start of the game.
pub struct Castle {
    pub gs: GameState,
    pub openings: HashMap<u8, Arc<Vec<Opening>>>,
}

impl Castle {
    pub fn new(gd: &GameData) -> Self {
        let mut gs = crate::stub_game_state();
        crate::load_all_areas(gd, &mut gs);
        let openings = gs
            .areas
            .iter()
            .map(|(&id, ad)| {
                let deltas = crate::group_delta_map(&gs, ad);
                (id, Arc::new(doorway::openings(gd, &gs, ad, &deltas)))
            })
            .collect();
        Castle { gs, openings }
    }

    pub fn rooms_in_view(&self, viewer: &Viewer, area: u8) -> Vec<Node> {
        view::rooms_in_view(viewer, area, |a| self.openings.get(&a).cloned().unwrap_or_default())
    }

    /// Doorways in a fixed order.
    pub fn all(&self) -> Vec<(u8, &Opening)> {
        let mut all: Vec<_> =
            self.openings.iter().flat_map(|(&a, list)| list.iter().map(move |o| (a, o))).collect();
        all.sort_by_key(|(a, o)| (*a, o.object));
        all
    }
}

/// Someone at `dist` before a doorway, looking straight through it.
pub fn before(hole: &Opening, side: usize, dist: f32) -> Transform {
    let through = hole.through(side);
    let middle = hole.shape.iter().sum::<Vec3>() / hole.shape.len() as f32;
    Transform::from_translation(middle - through * dist).looking_to(through, Vec3::Y)
}

/// What the desktop camera sees from there.
pub fn desktop_viewer(at: &Transform) -> Viewer {
    let fov = 2.0 * (37.5f32.to_radians().tan() / 1.6).atan();
    viewer(at, &Projection::Perspective(PerspectiveProjection { fov, ..default() }), false)
}

/// Part of `--smoke`: stands before every doorway on either side and looks
/// for the room behind it. Returns the number of failures.
pub fn smoke(gd: &GameData) -> i32 {
    let castle = Castle::new(gd);
    let mut failures = 0;
    let (mut most, mut deepest) = (0, 0);
    let all = castle.all();
    for &(area, hole) in &all {
        for side in 0..2 {
            let nodes = castle.rooms_in_view(&desktop_viewer(&before(hole, side, 3.0)), area);
            let seen = nodes.iter().any(|n| n.parent == 0 && n.object == hole.object);
            let sound = nodes.iter().enumerate().all(|(i, n)| n.parent <= i && n.place.is_finite());
            if !seen || !sound {
                println!("smoke-portal: FAIL area {area} object {} side {side}", hole.object);
                failures += 1;
            }
            most = most.max(nodes.len());
            deepest = deepest.max(depth(&nodes));
        }
    }
    println!(
        "smoke-portal: {} open doorways, {failures} views without their room, up to {most} rooms and {deepest} doorways deep",
        all.len(),
    );
    failures + all.is_empty() as i32
}

/// Share of a grid of view rays that lead through at least `doors` doorways,
/// walls and furniture not counted.
fn deep_share(at: &Transform, nodes: &[Node], doors: usize) -> f32 {
    let eye = at.translation;
    let mut deep = 0;
    for i in 0..41 * 25 {
        let (x, y) = ((i % 41) as f32 / 20.0 - 1.0, (i / 41) as f32 / 12.0 - 1.0);
        let dir = at.rotation * Vec3::new(x * 0.6, y * 0.35, -1.0);
        let (mut room, mut from, mut passed) = (0, 0.0, 0);
        while let Some((t, next)) = nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.parent == room && n.normal.dot(dir) > 0.0)
            .map(|(i, n)| (n.normal.dot(n.shape[0] - eye) / n.normal.dot(dir), i, n))
            .filter(|(t, _, n)| {
                let u = NodeUniform::new(n);
                let hit = eye + dir * t;
                *t > from
                    && u.edges[..u.edge_count as usize].iter().all(|e| e.truncate().dot(hit) >= e.w)
            })
            .map(|(t, i, _)| (t, i + 1))
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            (room, from) = (next, t);
            passed += 1;
        }
        deep += (passed >= doors) as usize;
    }
    deep as f32 / (41.0 * 25.0)
}

fn depth(nodes: &[Node]) -> usize {
    let mut levels: Vec<usize> = vec![0];
    for n in nodes {
        levels.push(levels[n.parent] + 1);
    }
    levels.into_iter().max().unwrap_or(0)
}

/// `--portal-stats`: lists the doorways that are open at the start.
pub fn portal_stats() -> i32 {
    let gd = crate::load_game_data();
    let castle = Castle::new(&gd);
    let all = castle.all();
    println!("area object -> area, turn from the low and high side, panel");
    for (area, hole) in &all {
        let turn = |i: usize| {
            crate::norm180(hole.place[i].rotation.to_euler(EulerRot::YXZ).0.to_degrees()).round()
        };
        println!(
            "{area:3} {:3} -> {:3} {:5} {:5} {}",
            hole.object,
            hole.to_area,
            turn(0),
            turn(1),
            hole.panel.map_or(String::new(), |p| format!("panel {p}")),
        );
    }
    let rooms: std::collections::HashSet<u8> = all.iter().map(|(a, _)| *a).collect();
    let most = castle.openings.values().map(|l| l.len()).max().unwrap_or(0);
    println!("{} open doorways in {} areas, up to {most} in one", all.len(), rooms.len());
    0
}

const DESKTOP: UVec2 = UVec2::new(1280, 800);
const EYE: UVec2 = UVec2::new(960, 1000);
/// About what a present-day headset asks for, per eye.
const HEADSET: UVec2 = UVec2::new(2064, 2208);
const HALF_IPD: f32 = 0.032;

#[derive(Resource, Default)]
struct Captured(Vec<(Entity, Image)>);

#[derive(Component)]
struct Eye(f32);

fn target(size: UVec2) -> Image {
    let mut image =
        Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image
}

/// The game on the real renderer, drawing the desktop camera and two eyes into
/// images.
struct Studio {
    app: App,
    images: [(&'static str, Handle<Image>); 3],
    out: PathBuf,
    failures: i32,
}

impl Studio {
    fn new(out: PathBuf) -> Self {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: bevy::window::WindowResolution::new(DESKTOP.x, DESKTOP.y),
                        visible: false,
                        ..default()
                    }),
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>(),
        );
        crate::add_game(&mut app);
        app.add_plugins(RenderDiagnosticsPlugin)
            .insert_resource(BotState::new(false, 0.0))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_micros(16_667)))
            .init_resource::<Captured>();
        while app.plugins_state() == PluginsState::Adding {
            bevy::tasks::tick_global_task_pools_on_main_thread();
        }
        app.finish();
        app.cleanup();
        app.update();
        app.insert_resource(Sfx(None));

        let world = app.world_mut();
        world.resource_mut::<GameState>().intro_active = false;
        // Nobody moves the player: the camera stays where it is put.
        world.resource_mut::<ControlIntent>().paused = true;
        let mut pictures = world.resource_mut::<Assets<Image>>();
        let images = [
            ("desktop", pictures.add(target(DESKTOP))),
            ("left", pictures.add(target(EYE))),
            ("right", pictures.add(target(EYE))),
        ];
        let desktop: RenderTarget = images[0].1.clone().into();
        let mut cams = world
            .query_filtered::<&mut RenderTarget, Or<(With<MainCam>, With<BorderCam>)>>();
        for mut t in cams.iter_mut(world) {
            *t = desktop.clone();
        }
        for (i, x) in [-HALF_IPD, HALF_IPD].into_iter().enumerate() {
            world.spawn((
                Camera3d::default(),
                Camera { order: 10 + i as isize, ..default() },
                RenderTarget::Image(images[1 + i].1.clone().into()),
                Projection::Perspective(PerspectiveProjection {
                    fov: 80f32.to_radians(),
                    near: 0.02,
                    ..default()
                }),
                bevy::core_pipeline::tonemapping::Tonemapping::None,
                Eye(x),
            ));
        }
        let mut me = Studio { app, images, out, failures: 0 };
        // Shaders load and pipelines compile in real time.
        for _ in 0..60 {
            me.app.update();
            std::thread::sleep(Duration::from_millis(20));
        }
        me
    }

    fn check(&mut self, ok: bool, what: &str) {
        println!("render-portals: {} {what}", if ok { "ok  " } else { "FAIL" });
        self.failures += !ok as i32;
    }

    fn goto(&mut self, area: u8) {
        let mut gs = self.app.world_mut().resource_mut::<GameState>();
        gs.current_area = area;
        gs.needs_rebuild = true;
        gs.hud_message.clear();
        gs.hud_timer = 0.0;
        gs.hud_queue.clear();
    }

    /// Shows or hides an object the way the game's own commands do.
    fn set_shown(&mut self, area: u8, object: u8, shown: bool) {
        let mut gs = self.app.world_mut().resource_mut::<GameState>();
        let mut st = gs.object(area, object).unwrap_or_default();
        st.invisible = !shown;
        gs.set_object(area, object, st);
    }

    fn look(&mut self, at: Transform, stereo: bool) {
        let world = self.app.world_mut();
        world.resource_mut::<Look>().stereo = stereo;
        let mut main = world.query_filtered::<(&mut Transform, &Camera), With<MainCam>>();
        let Ok((mut t, camera)) = main.single_mut(world) else { return };
        *t = at;
        let clear = camera.clear_color.clone();
        let mut eyes = world.query::<(&Eye, &mut Transform, &mut Camera)>();
        for (eye, mut t, mut camera) in eyes.iter_mut(world) {
            *t = at * Transform::from_xyz(eye.0, 0.0, 0.0);
            camera.clear_color = clear.clone();
        }
    }

    fn nodes(&self) -> Vec<Node> {
        self.app.world().resource::<InView>().0.clone()
    }

    /// Current pixels of some of the images, RGBA.
    fn pixels(&mut self, which: std::ops::Range<usize>) -> Vec<Vec<u8>> {
        let world = self.app.world_mut();
        world.resource_mut::<Captured>().0.clear();
        let shots: Vec<Entity> = self.images[which]
            .iter()
            .map(|(_, image)| {
                world
                    .spawn(Screenshot::image(image.clone()))
                    .observe(|ev: On<ScreenshotCaptured>, mut got: ResMut<Captured>| {
                        got.0.push((ev.entity, ev.image.clone()));
                    })
                    .id()
            })
            .collect();
        for _ in 0..300 {
            self.app.update();
            if self.app.world().resource::<Captured>().0.len() == shots.len() {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let got = std::mem::take(&mut self.app.world_mut().resource_mut::<Captured>().0);
        shots
            .iter()
            .map(|s| {
                let image = got.iter().find(|(e, _)| e == s).map(|(_, i)| i);
                image.and_then(|i| i.data.clone()).unwrap_or_default()
            })
            .collect()
    }

    fn save(&mut self, name: &str, size: UVec2, rgba: &[u8]) {
        let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        let path = self.out.join(format!("{name}.png"));
        let ok = !rgb.is_empty()
            && image::save_buffer(&path, &rgb, size.x, size.y, image::ExtendedColorType::Rgb8)
                .is_ok();
        if !ok {
            self.check(false, &format!("{} saved", path.display()));
        }
    }

    /// Takes the desktop picture and both eyes; returns them. Also saves the
    /// desktop picture with the view through doorways switched off.
    fn shoot(&mut self, name: &str, at: Transform) -> [Vec<u8>; 3] {
        self.app.world_mut().resource_mut::<Look>().portals = false;
        self.look(at, false);
        self.app.update();
        let off = self.pixels(0..1).remove(0);
        self.save(&format!("{name}-off"), DESKTOP, &off);
        self.app.world_mut().resource_mut::<Look>().portals = true;
        self.look(at, false);
        self.app.update();
        self.look(at, false);
        self.app.update();
        let desktop = self.pixels(0..1).remove(0);
        self.look(at, true);
        self.app.update();
        let mut eyes = self.pixels(1..3);
        self.save(&format!("{name}-desktop"), DESKTOP, &desktop);
        self.save(&format!("{name}-left"), EYE, &eyes[0]);
        self.save(&format!("{name}-right"), EYE, &eyes[1]);
        self.check(eyes[0] != eyes[1], &format!("{name}: the eyes see different pictures"));
        let list: Vec<String> =
            self.nodes().iter().map(|n| format!("{}<-{}/o{}", n.area, n.parent, n.object)).collect();
        println!("render-portals:      {name}: rooms {}", list.join(" "));
        let right = eyes.pop().unwrap_or_default();
        [desktop, eyes.pop().unwrap_or_default(), right]
    }

    /// Median GPU time of the opaque pass of one eye, and wall time of the
    /// whole frame, in ms.
    fn cost(&mut self, at: Transform, portals: bool) -> (Option<f64>, f64) {
        self.app.world_mut().resource_mut::<Look>().portals = portals;
        self.look(at, true);
        for _ in 0..30 {
            self.app.update();
        }
        let path = DiagnosticPath::new("render/main_opaque_pass_3d/elapsed_gpu");
        let (mut gpu, mut wall) = (Vec::new(), Vec::new());
        for _ in 0..150 {
            let start = Instant::now();
            self.app.update();
            wall.push(start.elapsed().as_secs_f64() * 1000.0);
            let store = self.app.world().resource::<DiagnosticsStore>();
            gpu.extend(store.get(&path).and_then(|d| d.value()));
        }
        let median = |mut v: Vec<f64>| {
            v.sort_by(f64::total_cmp);
            v.get(v.len() / 2).copied()
        };
        (median(gpu), median(wall).unwrap_or(0.0))
    }
}

/// One thing to photograph: a doorway, from which side, how far back, how far
/// to the right, and turned how far to the left (degrees).
struct Subject(&'static str, u8, u8, usize, f32, f32, f32);

fn black(rgba: &[u8]) -> f32 {
    let n = rgba.chunks_exact(4).filter(|p| p[..3] == [0, 0, 0]).count();
    n as f32 * 4.0 / rgba.len().max(1) as f32
}

/// `--render-portals [dir]`. Returns the number of failures.
pub fn render_portals() -> i32 {
    let args: Vec<String> =
        std::env::args().skip_while(|a| a != "--render-portals").skip(1).collect();
    let out = args.first().map_or_else(|| PathBuf::from("target/portal-shots"), PathBuf::from);
    if let Err(e) = std::fs::create_dir_all(&out) {
        eprintln!("render-portals: {}: {e}", out.display());
        return 1;
    }
    let castle = Castle::new(&crate::load_game_data());
    let all = castle.all();
    let place = |area: u8, object: u8, side: usize, back: f32, right: f32, left: f32| {
        let (_, hole) = all.iter().find(|(a, o)| (*a, o.object) == (area, object))?;
        let mut at = before(hole, side, back);
        at.translation += at.right() * right;
        at.rotate_y(left.to_radians());
        Some(at)
    };
    let mut s = Studio::new(out);

    for Subject(name, area, object, side, back, right, left) in [
        Subject("01-door-a20-o15", 20, 15, 0, 4.0, 0.0, 0.0),
        Subject("02-door-a20-o15-aside", 20, 15, 0, 4.0, 2.0, 25.0),
        Subject("03-outdoors-a7-o3", 7, 3, 0, 3.0, 0.0, 0.0),
        Subject("04-courtyard-a3-o2", 3, 2, 0, 3.0, 0.0, 0.0),
        Subject("05-into-the-castle-a2-o21", 2, 21, 1, 6.0, 0.0, 0.0),
        Subject("06-lent-panel-a30-o6", 30, 6, 1, 3.0, 0.0, 0.0),
        Subject("07-lent-panel-a8-o11", 8, 11, 0, 3.0, 0.0, 0.0),
        Subject("08-gatehouse-a1-o2", 1, 2, 0, 8.0, 0.0, 0.0),
    ] {
        let Some(at) = place(area, object, side, back, right, left) else {
            s.check(false, &format!("{name}: doorway is open"));
            continue;
        };
        s.goto(area);
        s.shoot(name, at);
        let seen = s.nodes().iter().any(|n| n.parent == 0 && n.object == object);
        s.check(seen, &format!("{name}: the room behind is shown"));
    }

    // Rooms behind rooms: the views that show most through three doorways.
    let views: Vec<(u8, Transform, Vec<Node>)> = all
        .iter()
        .flat_map(|&(area, hole)| {
            [0, 1].into_iter().flat_map(move |side| {
                [1.5, 3.0, 6.0].map(move |back| (area, before(hole, side, back)))
            })
        })
        .map(|(area, at)| {
            let nodes = castle.rooms_in_view(&viewer(&at, &Projection::default(), true), area);
            (area, at, nodes)
        })
        .collect();
    let mut deepest: Vec<_> = views.iter().map(|v| (deep_share(&v.1, &v.2, 3), v)).collect();
    deepest.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut areas = std::collections::HashSet::new();
    deepest.retain(|v| areas.insert(v.1.0));
    for (i, (share, (area, at, nodes))) in deepest.into_iter().take(6).enumerate() {
        s.goto(*area);
        let name = format!("09-nested-{}-a{area}", i + 1);
        s.shoot(&name, *at);
        println!("render-portals:      {name}: up to {:.0}% three doorways deep", share * 100.0);
        s.check(s.nodes() == *nodes, &format!("{name}: rooms as computed"));
    }

    // The well leads back into the same area and shows no other room.
    if let Some(at) = well(&castle.gs) {
        s.goto(2);
        s.shoot("10-well-a2-o11", at);
        let none = !s.nodes().iter().any(|n| n.object == 11 && n.parent == 0);
        s.check(none, "10-well-a2-o11: no view through the well");
    }

    // A door that opens and shuts while the player looks.
    let closed = {
        let mut gs = crate::stub_game_state();
        let gd = crate::load_game_data();
        crate::load_all_areas(&gd, &mut gs);
        gs.set_object(13, 32, freescape_data::ObjState { invisible: true, destroyed: false });
        let ad = &gs.areas[&13];
        let list = doorway::openings(&gd, &gs, ad, &HashMap::new());
        list.iter().find(|o| o.object == 9).map(|o| before(o, 0, 1.0))
    };
    match closed {
        None => s.check(false, "a13/o9 opens"),
        Some(at) => {
            s.goto(13);
            let shut = s.shoot("11-door-shut-a13-o9", at);
            let none = !s.nodes().iter().any(|n| n.parent == 0 && n.object == 9);
            s.check(none, "a closed door shows no room");
            s.set_shown(13, 32, false);
            let open = s.shoot("12-door-open-a13-o9", at);
            let seen = s.nodes().iter().any(|n| n.parent == 0 && n.object == 9);
            s.check(seen && open != shut, "opening the door shows the room behind it");
            s.set_shown(13, 32, true);
            let again = s.shoot("13-door-shut-again", at);
            s.check(again == shut, "closing it again restores the picture exactly");
        }
    }

    // A change in the far room shows through the doorway.
    if let Some(at) = place(20, 15, 0, 4.0, 0.0, 0.0) {
        s.goto(20);
        let old = s.shoot("14-far-room-before", at);
        let ids: Vec<u8> = castle.gs.areas[&25].render_objects.iter().map(|o| o.id).collect();
        for id in &ids {
            s.set_shown(25, *id, false);
        }
        let new = s.shoot("14-far-room-emptied", at);
        s.check(old != new, "changes in the far room are seen at once");
        for id in ids {
            let st = castle.gs.object(25, id).unwrap_or_default();
            s.set_shown(25, id, !st.invisible);
        }
        let back = s.shoot("14-far-room-restored", at);
        s.check(old == back, "undoing them restores the picture exactly");
    }

    // Black where a room should be: before every doorway to a room, with and
    // without the view.
    let (mut worse, mut checked) = (Vec::new(), 0);
    for &(area, hole) in &all {
        // The night sky is black.
        if matches!(hole.to_area, 1 | 2) {
            continue;
        }
        let Some(side) = inside(&castle.gs, area, hole) else { continue };
        checked += 1;
        s.goto(area);
        s.look(before(hole, side, 3.0), false);
        let mut share = [0.0; 2];
        for (i, on) in [false, true].into_iter().enumerate() {
            s.app.world_mut().resource_mut::<Look>().portals = on;
            s.app.update();
            s.app.update();
            share[i] = black(&s.pixels(0..1)[0]);
        }
        if share[1] > share[0] + 0.02 {
            worse.push(format!("a{area}/o{} {:.2}->{:.2}", hole.object, share[0], share[1]));
        }
    }
    s.check(
        worse.is_empty(),
        &format!("of {checked} doorways {} are blacker with the room shown: {worse:?}", worse.len()),
    );

    measure(&mut s, &views);
    println!("render-portals: {} failures, pictures in {}", s.failures, s.out.display());
    s.failures
}

/// The side of a doorway its own room is on.
fn inside(gs: &GameState, area: u8, hole: &Opening) -> Option<usize> {
    let ad = gs.areas.get(&area)?;
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for (_, mn, mx) in &ad.shot_targets {
        lo = lo.min(Vec3::from(*mn));
        hi = hi.max(Vec3::from(*mx));
    }
    Some(hole.side((lo + hi) / 2.0))
}

/// Before the courtyard well, looking down into it.
fn well(gs: &GameState) -> Option<Transform> {
    let ad = gs.areas.get(&2)?;
    let (_, mn, mx) = ad.shot_targets.iter().find(|t| t.0 == 11)?;
    let middle = (Vec3::from(*mn) + Vec3::from(*mx)) / 2.0;
    Some(
        Transform::from_translation(middle + Vec3::new(0.0, 2.5, 3.0))
            .looking_at(middle, Vec3::Y),
    )
}

/// Cost of the view with the most rooms, at a headset's resolution.
fn measure(s: &mut Studio, views: &[(u8, Transform, Vec<Node>)]) {
    let big = s.app.world_mut().resource_mut::<Assets<Image>>().add(target(HEADSET));
    let world = s.app.world_mut();
    // One eye alone, so that the time is that of one view.
    let mut cams = world.query::<(&mut Camera, &mut RenderTarget, Option<&Eye>)>();
    for (mut camera, mut target, eye) in cams.iter_mut(world) {
        camera.is_active = eye.is_some_and(|e| e.0 < 0.0);
        if camera.is_active {
            *target = big.clone().into();
            camera.viewport = None::<Viewport>;
        }
    }
    let most = views.iter().map(|v| v.2.len()).max().unwrap_or(0);
    // Close to the doorway its room fills most of the picture.
    let mut worst: Vec<_> = views.iter().filter(|v| v.2.len() == most).collect();
    worst.dedup_by_key(|v| v.0);
    println!("render-portals: cost of one {}x{} eye, median of 150 frames", HEADSET.x, HEADSET.y);
    for (area, at, _) in worst.into_iter().take(6) {
        s.goto(*area);
        let (gpu0, wall0) = s.cost(*at, false);
        let (gpu1, wall1) = s.cost(*at, true);
        let ms = |t: Option<f64>| t.map_or("no timer".into(), |t| format!("{t:.3} ms"));
        println!(
            "render-portals:      a{area}, {} rooms: GPU opaque pass {} -> {}, whole frame {wall0:.2} -> {wall1:.2} ms",
            s.nodes().len(),
            ms(gpu0),
            ms(gpu1),
        );
    }
}
