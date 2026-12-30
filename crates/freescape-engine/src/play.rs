//! The game in play. [`freescape_data::rules`] decides everything that happens; this module is
//! the only place that acts on it. Whoever plays (keyboard and mouse, a headset, a script or a
//! bot) fills in a [`PlayerInput`] and calls [`Play::advance`].
//!
//! Time runs in steps of one tick of the original clock whatever the frame rate, so the same
//! input gives the same game at 30 and at 120 frames a second. The eyes are drawn between two
//! ticks. [`crate::GameState`] and [`crate::Player`] are a picture of the game for the renderer,
//! made by [`Play::show`].
//!
//! Coordinates: the rules use world units (32 to a mesh unit) with z the other way round, and
//! degrees with 0 along x; the engine has yaw 0 along -z.

use crate::{GameData, GameState, Player};
use bevy::prelude::*;
use freescape_data::cell_movement::{self, SMOOTH_STEPS};
use freescape_data::ObjState;
use freescape_data::rules::{self, Game, GameEvent, Gait, TICKS_PER_SECOND};
use std::collections::VecDeque;

const TICK: f64 = 1.0 / TICKS_PER_SECOND as f64;
/// A longer frame than this, in seconds, stops the clock for the rest of it.
const MAX_FRAME: f32 = 0.25;
/// How long each picture of a scripted flight stays (JS CINEMATIC_STEP_MS), in seconds.
const CUT_SECONDS: f32 = 0.15;
/// Ticks without a real step before a step on foot counts as finished.
const STEP_REST: u32 = 10;

/// What the player does in one frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerInput {
    /// Where the player looks: yaw and pitch in the engine's radians. None leaves it to the game.
    pub view: Option<[f32; 2]>,
    /// Walking, relative to the view: x to the right, y forward. Length 1 is the full speed of
    /// the gait.
    pub walk: Vec2,
    /// A step of the real player in mesh units. The part that was not possible stays here.
    pub step: Option<Vec3>,
    pub gait: Option<Gait>,
    pub activate: bool,
    /// Throw a rock. Turns false when none could be thrown.
    pub shoot: bool,
    /// The point a hand points at, for `activate` and `shoot`. None is the middle of the view.
    pub target: Option<Vec3>,
}

/// One picture of a scripted flight through the castle: several GOTOs with REDRAWs between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    area: u8,
    eyes: Vec3,
    /// Yaw and pitch in the engine's radians.
    view: [f32; 2],
    seconds: f32,
}

#[derive(Resource)]
pub struct Play {
    pub world: rules::World,
    pub game: Game,
    /// Seconds of the next tick that have passed.
    clock: f64,
    /// The eyes one tick ago.
    from: [f32; 3],
    /// A step was begun that the rules have not been told the end of, and the ticks it may rest.
    walking: Option<u32>,
    events: Vec<GameEvent>,
    cuts: VecDeque<Cut>,
    /// `put` has turned the player, which has not been shown yet.
    pub turned: bool,
}

/// World units to mesh units.
pub fn to_mesh([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, -z) / 32.0
}

pub fn to_world(p: Vec3) -> [f32; 3] {
    [p.x * 32.0, p.y * 32.0, -p.z * 32.0]
}

/// Yaw and pitch of the rules, in degrees, as the engine's radians.
pub fn to_view([yaw, pitch]: [f32; 2]) -> [f32; 2] {
    [crate::norm180(yaw - 90.0).to_radians(), pitch.to_radians()]
}

pub fn to_angles([yaw, pitch]: [f32; 2]) -> [f32; 2] {
    [(yaw.to_degrees() + 90.0).rem_euclid(360.0), pitch.to_degrees()]
}

/// Full speed of a gait in mesh units per second.
pub fn speed(gait: Gait) -> f32 {
    SMOOTH_STEPS[gait as usize] as f32 * 5.0 / 32.0
}

impl Play {
    pub fn new(gd: &GameData) -> Play {
        let world = rules::World::from_decrypted(&gd.dec).expect("rules: CMEDF");
        let game = Game::new(&world, false);
        let mut play = Play {
            from: game.position(),
            events: game.events().to_vec(),
            world,
            game,
            clock: 0.0,
            walking: None,
            cuts: VecDeque::new(),
            turned: false,
        };
        play.find_cuts(gd);
        play
    }

    /// A new game.
    pub fn restart(&mut self, gd: &GameData) {
        self.game = Game::new(&self.world, false);
        self.events = self.game.events().to_vec();
        self.from = self.game.position();
        self.clock = 0.0;
        self.walking = None;
        self.cuts.clear();
        self.find_cuts(gd);
    }

    /// The game waits for a scripted flight.
    pub fn in_cut(&self) -> bool {
        !self.cuts.is_empty()
    }

    /// What happened since the last call, in order.
    pub fn take_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    /// The eyes now, in mesh units: between the last two ticks.
    pub fn eyes(&self) -> Vec3 {
        if let Some(cut) = self.cuts.front() {
            return cut.eyes;
        }
        to_mesh(self.from).lerp(to_mesh(self.game.position()), (self.clock / TICK).clamp(0.0, 1.0) as f32)
    }

    fn area(&self) -> u8 {
        self.cuts.front().map_or_else(|| self.game.area(&self.world), |c| c.area)
    }

    /// Do something at once. The eyes follow without waiting for the next tick.
    fn act(&mut self, action: impl FnOnce(&mut Game, &rules::World)) {
        let (area, before) = (self.game.area(&self.world), self.game.position());
        action(&mut self.game, &self.world);
        let events = self.game.events();
        let moved = area != self.game.area(&self.world) || goes(events);
        self.events.extend_from_slice(events);
        let now = self.game.position();
        self.from = if moved {
            now
        } else {
            std::array::from_fn(|i| self.from[i] + now[i] - before[i])
        };
    }

    /// One frame: what the player does, then the time that passed. What cannot be done now (the
    /// game is over, a flight is shown) is ignored. Returns true when the rules turned the view.
    pub fn advance(&mut self, input: &mut PlayerInput, seconds: f32) -> bool {
        if let Some(cut) = self.cuts.front_mut() {
            cut.seconds -= seconds.min(MAX_FRAME);
            if cut.seconds <= 0.0 {
                self.cuts.pop_front();
            }
            input.shoot = false;
            return !self.in_cut();
        }
        if self.game.ending().is_some() {
            input.shoot = false;
            return false;
        }
        let put = self.turned;
        let begun = self.events.len();
        if let Some(view) = input.view.filter(|_| !put) {
            let [yaw, pitch] = to_angles(view);
            self.game.look(yaw, pitch);
        }
        let mut seen = self.game.view_angles();
        if let Some(gait) = input.gait {
            self.act(|g, w| {
                g.set_gait(w, gait);
            });
        }
        if input.activate {
            self.point(input.target, |g, w| {
                g.activate(w, [0.0; 2]);
            });
        }
        input.shoot &= self.game.ready_to_shoot();
        if input.shoot {
            self.point(input.target, |g, w| {
                g.shoot(w, [0.0; 2]);
            });
        }
        if let Some(step) = input.step {
            input.step = self.real_step(step);
        }
        let mut turned = put || self.game.view_angles() != seen;
        if is_flight(&self.events[begun..]) {
            return turned;
        }
        self.clock += seconds.clamp(0.0, MAX_FRAME) as f64;
        while self.clock >= TICK - 1e-6 {
            self.clock = (self.clock - TICK).max(0.0);
            seen = self.game.view_angles();
            let begun = self.events.len();
            self.tick(input.walk);
            turned |= self.game.view_angles() != seen;
            if is_flight(&self.events[begun..]) {
                // It is shown before the game goes on, whatever the frame rate
                self.clock = 0.0;
                break;
            }
        }
        turned
    }

    /// Use or shoot what is at `target` as seen from the eyes, which is where the rules aim from.
    fn point(&mut self, target: Option<Vec3>, action: impl FnOnce(&mut Game, &rules::World)) {
        let before = self.game.view_angles();
        let to = target.map(|t| t - to_mesh(self.game.position())).filter(|d| d.length() > 1e-3);
        if let Some(d) = to {
            let d = d.normalize();
            let [yaw, pitch] = to_angles([(-d.x).atan2(-d.z), d.y.asin()]);
            self.game.look(yaw, pitch);
        }
        let aimed = self.game.view_angles();
        self.act(action);
        if to.is_some() {
            // The head did not turn with the hand; only what the rules turned stays turned
            let now = self.game.view_angles();
            let back = |i: usize| if now[i] == aimed[i] { before[i] } else { now[i] };
            self.game.look(back(0), back(1));
        }
    }

    fn walk(&mut self, direction: [f32; 2], seconds: f32) {
        let events = self.game.smooth_move(&self.world, direction, seconds);
        self.events.extend_from_slice(events);
    }

    fn tick(&mut self, walk: Vec2) {
        let before = self.events.len();
        self.from = self.game.position();
        let area = self.game.area(&self.world);
        let share = walk.length().min(1.0);
        if share > 1e-3 {
            let (sin, cos) = self.game.view_angles()[0].to_radians().sin_cos();
            let (right, ahead) = (walk.x / walk.length(), walk.y / walk.length());
            self.walk([cos * ahead + sin * right, sin * ahead - cos * right], TICK as f32 * share);
            self.walking = Some(0);
        } else {
            match &mut self.walking {
                Some(0) => {
                    self.walk([0.0; 2], TICK as f32);
                    self.walking = None;
                }
                Some(rest) => *rest -= 1,
                None => {}
            }
        }
        let events = self.game.pass_ticks(&self.world, 1);
        self.events.extend_from_slice(events);
        if area != self.game.area(&self.world) || goes(&self.events[before..]) {
            self.from = self.game.position();
        }
    }

    /// End a step before the next tick does it, as a recorded route has it.
    #[cfg(test)]
    pub fn let_go(&mut self) {
        if self.walking.take() == Some(0) {
            self.walk([0.0; 2], TICK as f32);
        }
    }

    /// Move with the real player as far as the rules allow. Returns the rest.
    fn real_step(&mut self, step: Vec3) -> Option<Vec3> {
        let mut rest = step.with_y(0.0);
        let d = rest.normalize_or_zero();
        let mut seconds = rest.length() / speed(self.game.gait());
        while seconds > 1e-6 && self.game.ending().is_none() {
            let part = seconds.min(0.1);
            seconds -= part;
            let (area, before) = (self.game.area(&self.world), self.game.position());
            self.act(|g, w| {
                g.smooth_move(w, [d.x, -d.z], part);
            });
            self.walking = Some(STEP_REST);
            if area != self.game.area(&self.world) || goes(self.game.events()) {
                return None;
            }
            rest -= (to_mesh(self.game.position()) - to_mesh(before)).with_y(0.0);
        }
        (rest.length() > 1e-3).then_some(rest)
    }

    /// The pictures of a flight: the places of all GOTOs but the last, when the script draws
    /// between them. They are only shown, the rules are past them already.
    pub fn find_cuts(&mut self, gd: &GameData) {
        if !is_flight(&self.events) || self.in_cut() {
            return;
        }
        let gotos = self.events.iter().filter(|e| matches!(e, GameEvent::Goto { .. })).count();
        let mut place: Option<Cut> = None;
        let mut eyes = self.from;
        let mut left = gotos;
        for event in &self.events {
            match *event {
                GameEvent::Goto { area, entrance } => {
                    left -= 1;
                    let scale = self.world.scale(area).unwrap_or(1);
                    let (origin, turn) = crate::entrance_of(gd, area, entrance)
                        .map_or(([255; 3], [255; 3]), |o| (o.pos_units, o.size_units));
                    let at = cell_movement::enter_area(origin, eyes, 1, scale, false);
                    eyes = cell_movement::to_world(at.position, scale);
                    let view = match crate::entrance_heading(turn) {
                        Some(angles) => to_view(angles),
                        None => place.as_ref().map_or_else(|| to_view(self.game.view_angles()), |c| c.view),
                    };
                    place = Some(Cut { area, eyes: to_mesh(eyes), view, seconds: 0.0 });
                }
                GameEvent::Redraw | GameEvent::Delay(_) if left > 0 => {
                    if let Some(mut cut) = place.clone() {
                        cut.seconds = match *event {
                            GameEvent::Delay(ticks) => ticks as f32 * TICK as f32,
                            _ => CUT_SECONDS,
                        };
                        self.cuts.push_back(cut);
                    }
                }
                _ => {}
            }
        }
    }

    /// Put the player somewhere, past all rules. For checks and pictures.
    pub fn put(&mut self, area: u8, entrance: u8, eyes: Option<Vec3>) {
        self.cuts.clear();
        self.act(|g, w| {
            g.goto(w, area, entrance);
        });
        if let Some(eyes) = eyes {
            self.game.place(to_world(eyes));
        }
        self.turned = true;
        self.from = self.game.position();
    }

    /// Make the renderer's picture of the game. `all`: also of the areas the player is not in.
    pub fn show(&self, gs: &mut GameState, player: &mut Player, turned: bool, all: bool) {
        let here = self.area();
        let g = &self.game;
        gs.needs_rebuild |= gs.current_area != here;
        gs.current_area = here;
        gs.crawling = g.crawling();
        gs.gait = g.gait();
        gs.under_fire = g.ending().is_none() && g.ghost_in_area(&self.world);
        gs.ending = g.ending();
        gs.strength = (g.strength().max(0), g.state.max_shield);
        gs.keys = g.keys().len();
        gs.score = g.score();
        gs.spirits = g.spirits_killed();
        player.pos = self.eyes();
        if let Some(cut) = self.cuts.front() {
            [player.yaw, player.pitch] = cut.view;
        } else if turned {
            [player.yaw, player.pitch] = to_view(g.view_angles());
        }
        let GameState { areas, obj_states, moved, needs_rebuild, .. } = gs;
        for ad in areas.values().filter(|ad| all || ad.area_id == here) {
            for o in ad.render_objects.iter() {
                let key = (ad.area_id, o.id);
                let Some(now) = g.object_state(&self.world, key.0, key.1) else { continue };
                let as_before = |old: ObjState| {
                    (old.invisible, old.destroyed) == (now.invisible, now.destroyed)
                };
                if !obj_states.insert(key, now).is_some_and(as_before) {
                    *needs_rebuild = true;
                }
            }
            for id in &ad.movable {
                let Some(o) = ad.render_objects.iter().find(|o| o.id == *id) else { continue };
                let Some(origin) = g.origin(&self.world, ad.area_id, *id) else { continue };
                let scale = self.world.scale(ad.area_id).unwrap_or(1) as f32;
                let d: [f32; 3] =
                    std::array::from_fn(|i| (origin[i] as f32 - o.pos_units[i] as f32) / scale);
                moved.insert((ad.area_id, *id), [d[0], d[1], -d[2]]);
            }
        }
    }
}

fn goes(events: &[GameEvent]) -> bool {
    events.iter().any(|e| matches!(e, GameEvent::Goto { .. }))
}

/// Several GOTOs with a picture between them.
fn is_flight(events: &[GameEvent]) -> bool {
    let shown = |e: &GameEvent| matches!(e, GameEvent::Redraw | GameEvent::Delay(_));
    let mut rest = events.iter().skip_while(|e| !matches!(e, GameEvent::Goto { .. }));
    rest.any(shown) && rest.any(|e| matches!(e, GameEvent::Goto { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The head keeps its yaw when the hand's action turns only the pitch, as a fall does.
    #[test]
    fn a_hand_does_not_turn_the_head() {
        let mut play = Play::new(&crate::load_game_data());
        play.game.look(40.0, 20.0);
        let side = play.eyes() + Vec3::new(3.0, 1.0, 2.0);
        play.point(Some(side), |_, _| {});
        assert_eq!(play.game.view_angles(), [40.0, 20.0]);
        play.point(Some(side), |g, _| g.look(g.view_angles()[0], 0.0));
        assert_eq!(play.game.view_angles(), [40.0, 0.0]);
        play.point(Some(side), |g, _| g.look(200.0, 5.0));
        assert_eq!(play.game.view_angles(), [200.0, 5.0], "an entrance turns the player");
    }
}
