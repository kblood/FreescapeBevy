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
//! The process ends with 0 when the game is won, 2 for inputs it does not understand, 3 when they
//! ran out before the end of the game, and 4 when the game is lost.

use super::*;
use bevy::ecs::schedule::SingleThreadedExecutor;
use freescape_data::rules::SHOT_TICKS;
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
}

/// How fast the mouse turns, degrees per second.
const TURN_SPEED: f32 = 360.0;

/// The inputs still to come.
#[derive(Resource, Default)]
pub struct Script {
    pub steps: VecDeque<Step>,
    /// Seconds of the current `Hold` that have passed.
    held: f32,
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

/// Presses the keys and moves the mouse of this frame.
pub fn feed(
    mut script: ResMut<Script>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut motion: ResMut<AccumulatedMouseMotion>,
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
    if play.in_cut() {
        return;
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
        Some(Step::Turn(_)) => false,
    };
    if done {
        script.steps.pop_front();
        script.held = 0.0;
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
    .insert_resource(Script { steps, held: 0.0 })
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
    let steps = match parse(&text) {
        Ok(steps) => steps,
        Err(e) => {
            eprintln!("--headless: {e}");
            return 2;
        }
    };
    let fps = after("--fps").and_then(|v| v.parse().ok()).filter(|f| (1.0..=1000.0).contains(f)).unwrap_or(60.0);
    let mut app = app(steps, fps);
    tell(&app);
    let mut begun = usize::MAX;
    let mut rest = (SHOT_TICKS as f64 / 50.0 * fps) as usize + 2;
    loop {
        let script = app.world().resource::<Script>();
        let left = script.steps.len();
        if left != begun {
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
