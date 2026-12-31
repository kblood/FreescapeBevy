//! `--headless <inputs>`: plays a list of a player's inputs without a window and tells what
//! happens. The inputs become key presses and mouse movement, so they go the same way as a real
//! player's and can do nothing a player cannot. A bot can push [`Step`]s while the game runs.
//!
//! `<inputs>` is a file or the text itself, with one input per line or between semicolons:
//!
//! ```text
//! walk w 1.5     hold keys (any of w a s d) for some seconds
//! face 90        turn to a heading: 0 is north (-z), 90 is west (-x)
//! turn 30        turn left by degrees; negative is right
//! pitch 10       look up
//! use            F
//! shoot          left mouse button
//! crawl          C: crawl, or stand up again
//! gait           Shift: walk or run
//! wait 2         let time pass
//! # text         a remark
//! ```
//!
//! Or `<inputs>` is a route the solver saved ([`freescape_data::route::Route`], it begins with
//! `hero`). Its walking goes in as the stick of a controller, because a key cannot be let go and
//! another one pressed without a turn of the view; the rest is keys and mouse too. A frame is a
//! tick of the game then, which is also the fastest way to play: about 19000 frames to the end.
//!
//! The process ends with 0 when the game is won, 2 for inputs it does not understand, 3 when they
//! ran out before the end of the game, and 4 when the game is lost.

use super::*;
use bevy::ecs::schedule::SingleThreadedExecutor;
use bevy::ecs::system::RunSystemOnce;
use freescape_data::route::{Input, Route};
use freescape_data::rules::{SHOT_TICKS, TICKS_PER_SECOND};
use std::collections::VecDeque;
use std::time::Duration;

/// One input of the player.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// Keep keys pressed for some seconds; none is to wait.
    Hold(Vec<KeyCode>, f32),
    /// Press a key for one frame.
    Press(KeyCode),
    Shoot,
    /// Turn the mouse until the player looks this way, degrees.
    Face(f32),
    Pitch(f32),
    /// Like `Face`, from where the player looks when it begins.
    Turn(f32),
    /// Turn the mouse at once to yaw and pitch, engine radians. Takes no frame of its own.
    Look([f32; 2]),
    /// Hold the stick in a direction of the room for some frames, or until the area changes.
    Stick { to: Vec3, frames: u32 },
    Gait(Gait),
    /// Frames without input. After `Stick` this is what lets go of it.
    Rest(u32),
    /// What the inputs from here on are for. Only told, takes no frame.
    Goal(String),
}

/// How fast the mouse turns, degrees per second.
const TURN_SPEED: f32 = 360.0;

/// The inputs still to come.
#[derive(Resource, Default)]
pub struct Script {
    pub steps: VecDeque<Step>,
    /// Seconds of the current `Hold` that have passed.
    held: f32,
    /// Frames of the current `Stick` or `Rest` that have passed, and the area it began in.
    frames: u32,
    area: u8,
}

impl Script {
    pub fn is_done(&self) -> bool {
        self.steps.is_empty()
    }
}

/// Reads the text form of the inputs.
pub fn parse(text: &str) -> Result<VecDeque<Step>, String> {
    let mut steps = VecDeque::new();
    for line in text.split(['\n', ';']) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let bad = || format!("not an input: {}", line.trim());
        let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).filter(|n| n.is_finite());
        steps.push_back(match (words.first().copied(), words.len()) {
            (None, _) => continue,
            (Some(w), _) if w.starts_with('#') => continue,
            (Some("walk"), 3) => {
                let keys: Option<Vec<KeyCode>> = words[1]
                    .chars()
                    .map(|c| match c {
                        'w' => Some(KeyCode::KeyW),
                        'a' => Some(KeyCode::KeyA),
                        's' => Some(KeyCode::KeyS),
                        'd' => Some(KeyCode::KeyD),
                        _ => None,
                    })
                    .collect();
                Step::Hold(keys.ok_or_else(bad)?, number(2).ok_or_else(bad)?)
            }
            (Some("wait"), 2) => Step::Hold(Vec::new(), number(1).ok_or_else(bad)?),
            (Some("face"), 2) => Step::Face(number(1).ok_or_else(bad)?),
            (Some("turn"), 2) => Step::Turn(number(1).ok_or_else(bad)?),
            (Some("pitch"), 2) => Step::Pitch(number(1).ok_or_else(bad)?),
            (Some("use"), 1) => Step::Press(KeyCode::KeyF),
            (Some("crawl"), 1) => Step::Press(KeyCode::KeyC),
            (Some("gait"), 1) => Step::Press(KeyCode::ShiftLeft),
            (Some("shoot"), 1) => Step::Shoot,
            _ => return Err(bad()),
        });
    }
    Ok(steps)
}

/// The inputs of a saved route, for frames of one tick.
pub fn steps_of(route: &Route) -> VecDeque<Step> {
    let mut steps = VecDeque::new();
    for ((area, id, how), inputs) in &route.stages {
        steps.push_back(Step::Goal(format!("{how:?} {id} in area {area}")));
        for input in inputs {
            match *input {
                Input::Gait(gait) => steps.push_back(Step::Gait(gait)),
                Input::Move { x, z, frames } => {
                    // z of the rules is the other way round
                    let to = Vec3::new(x as f32, 0.0, -z as f32) / 1000.0;
                    steps.extend([Step::Stick { to, frames: frames as u32 }, Step::Rest(1)]);
                }
                Input::Look { yaw, pitch } => {
                    steps.push_back(Step::Look(play::to_view([yaw as f32 / 100.0, pitch as f32 / 100.0])));
                }
                Input::Activate => steps.push_back(Step::Press(KeyCode::KeyF)),
                Input::Shoot => steps.extend([Step::Shoot, Step::Rest(SHOT_TICKS - 1)]),
                Input::Wait { ticks } => steps.push_back(Step::Rest(ticks as u32)),
            }
        }
    }
    steps
}

/// Presses the keys and moves the mouse of this frame.
pub fn feed(
    mut script: ResMut<Script>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
    mut intent: ResMut<control::ControlIntent>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    play: Res<Play>,
    player: Res<Player>,
    time: Res<Time>,
) {
    cursor.grab_mode = CursorGrabMode::Locked;
    keys.release_all();
    keys.clear();
    mouse.release_all();
    mouse.clear();
    motion.delta = Vec2::ZERO;
    *intent = default();
    if play.in_cut() || time.delta_secs() == 0.0 {
        return;
    }
    let area = play.game.area(&play.world);
    // What takes no frame: the next input goes into this one
    loop {
        match script.steps.front() {
            Some(Step::Look([yaw, pitch])) => {
                motion.delta = Vec2::new(-norm180((yaw - player.yaw).to_degrees()).to_radians(), player.pitch - pitch) / SENS;
            }
            Some(Step::Goal(_)) => {}
            // Through a door: the rest of the way was meant for the other room
            Some(Step::Stick { .. }) if script.frames > 0 && script.area != area => script.frames = 0,
            _ => break,
        }
        script.steps.pop_front();
    }
    if let Some(Step::Turn(by)) = script.steps.front().cloned() {
        script.steps[0] = Step::Face(player.yaw.to_degrees() + by);
    }
    let most = TURN_SPEED * time.delta_secs();
    let done = match script.steps.front() {
        None => return,
        Some(Step::Hold(pressed, seconds)) => {
            pressed.iter().for_each(|k| keys.press(*k));
            let (held, seconds) = (script.held + time.delta_secs(), *seconds);
            script.held = held;
            held >= seconds - 1e-4
        }
        Some(Step::Press(key)) => {
            keys.press(*key);
            true
        }
        Some(Step::Shoot) => {
            mouse.press(MouseButton::Left);
            true
        }
        Some(Step::Face(to)) => {
            let left = norm180(to - player.yaw.to_degrees());
            motion.delta.x = -left.clamp(-most, most).to_radians() / SENS;
            left.abs() <= most
        }
        Some(Step::Pitch(to)) => {
            let left = to.clamp(-85.0, 85.0) - player.pitch.to_degrees();
            motion.delta.y = -left.clamp(-most, most).to_radians() / SENS;
            left.abs() <= most
        }
        Some(Step::Stick { to, frames }) => {
            intent.active = true;
            intent.move_dir = to.normalize_or_zero();
            intent.move_speed = play::speed(play.game.gait());
            let frames = *frames;
            script.area = area;
            script.frames += 1;
            script.frames >= frames
        }
        Some(Step::Rest(frames)) => {
            let frames = *frames;
            script.frames += 1;
            script.frames >= frames
        }
        Some(Step::Gait(gait)) => {
            intent.gait = Some(*gait);
            true
        }
        Some(Step::Turn(_) | Step::Look(_) | Step::Goal(_)) => false,
    };
    if done {
        script.steps.pop_front();
        script.held = 0.0;
        script.frames = 0;
    }
}

/// The game without window, GPU and sound. Every [`frame`] is one step of `fps`.
pub fn app(steps: VecDeque<Step>, fps: f64) -> App {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::winit::WinitPlugin>()
            // One thread: no hand-overs, which are slow on a busy machine, and always the same
            // order, so two runs of the same build are identical.
            .set(TaskPoolPlugin { task_pool_options: TaskPoolOptions::with_num_threads(1) })
            .set(bevy::render::RenderPlugin {
                render_creation: bevy::render::settings::WgpuSettings { backends: None, ..default() }.into(),
                ..default()
            }),
    )
    .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / fps)))
    .insert_resource(Script { steps, ..default() })
    .edit_schedule(First, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    })
    .edit_schedule(Update, |s| {
        s.set_executor(SingleThreadedExecutor::new());
    });
    add_game(&mut app);
    app.add_systems(Update, feed.before(debug_poses));
    app.finish();
    app.cleanup();
    app.update();
    app
}

/// Only the clock and the game: layout, transforms and the like draw nothing here.
pub fn frame(app: &mut App) {
    let world = app.world_mut();
    world.run_schedule(First);
    world.run_schedule(Update);
    world.clear_trackers();
}

fn play_as_princess(
    gd: Res<GameData>,
    mut play: ResMut<Play>,
    mut gs: ResMut<GameState>,
    mut player: ResMut<Player>,
    mut sfx: ResMut<Sfx>,
) {
    restart_game(&mut play, &gd, &mut gs, &mut player, &mut sfx, true);
}

fn tell(app: &App) {
    let (play, gs) = (app.world().resource::<Play>(), app.world().resource::<GameState>());
    let player = app.world().resource::<Player>();
    let g = &play.game;
    println!(
        "at {:.1} s: area {} ({}), eyes {:.2} {:.2} {:.2}, heading {:.0}, {:?}, strength {}, keys {:?}, score {}, spirits {}, bits {:?}",
        g.ticks() as f32 / 50.0,
        gs.current_area,
        gs.areas.get(&gs.current_area).map_or("", |a| a.name.trim()),
        player.pos.x,
        player.pos.y,
        player.pos.z,
        norm180(player.yaw.to_degrees()),
        g.gait(),
        g.strength(),
        g.keys(),
        g.score(),
        g.spirits_killed(),
        (1..=32).filter(|b| g.bit(*b)).collect::<Vec<u8>>(),
    );
}

/// Runs `--headless <inputs> [--fps n]` and returns the exit code.
pub fn headless() -> i32 {
    let after = |flag: &str| std::env::args().skip_while(|a| a != flag).nth(1);
    let Some(inputs) = after("--headless") else {
        eprintln!("--headless needs a list of inputs, or a file with one");
        return 2;
    };
    let text = std::fs::read_to_string(&inputs).unwrap_or(inputs);
    let is_route = text.starts_with("hero ");
    let steps = if is_route {
        Route::parse(&text).map(|r| (steps_of(&r), r.princess))
    } else {
        parse(&text).map(|steps| (steps, false))
    };
    let (steps, princess) = match steps {
        Ok(steps) => steps,
        Err(e) => {
            eprintln!("--headless: {e}");
            return 2;
        }
    };
    let fps = after("--fps").and_then(|v| v.parse().ok()).filter(|f| (1.0..=1000.0).contains(f)).unwrap_or(60.0);
    let fps = if is_route { TICKS_PER_SECOND as f64 } else { fps };
    let mut app = app(steps, fps);
    if princess {
        app.world_mut().run_system_once(play_as_princess).expect("the game is set up");
    }
    tell(&app);
    let mut begun = usize::MAX;
    let mut rest = (SHOT_TICKS as f64 / 50.0 * fps) as usize + 2;
    loop {
        let script = app.world().resource::<Script>();
        let left = script.steps.len();
        if is_route && left != begun {
            begun = left;
            if let Some(Step::Goal(goal)) = script.steps.front() {
                tell(&app);
                println!("> {goal}");
            }
        } else if left != begun {
            if begun != usize::MAX {
                tell(&app);
            }
            begun = left;
            if let Some(step) = app.world().resource::<Script>().steps.front() {
                println!("> {step:?}");
            }
        }
        // What was thrown last may still fly
        if app.world().resource::<Script>().is_done() && !app.world().resource::<Play>().in_cut() {
            if rest == 0 {
                break;
            }
            rest -= 1;
        }
        frame(&mut app);
        if app.world().resource::<GameState>().ending.is_some() {
            break;
        }
    }
    tell(&app);
    let (ending, code) = match app.world().resource::<GameState>().ending {
        Some(Ending::Won) => ("won".to_string(), 0),
        Some(e) => (format!("lost: {e:?}"), 4),
        None => ("not over".to_string(), 3),
    };
    println!("headless: the game is {ending}");
    code
}
