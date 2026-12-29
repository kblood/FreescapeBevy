//! What the VR panels say. Each panel is ordinary UI drawn by its own 2D
//! camera into an image; `visuals` shows the images in the headset.

use bevy::camera::RenderTarget;
use bevy::text::FontSize;

use super::visuals::screen_image;
use super::*;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    /// Area, strength, spirits, score, keys. Low in the view, like a belt.
    Hud,
    /// Game messages and riddles.
    Message,
    /// Title, end screen, menu.
    Big,
}

pub const PANELS: [Panel; 3] = [Panel::Hud, Panel::Message, Panel::Big];

/// Size of the big panel in metres; the menu laser is tested against it.
pub const BIG_SIZE: Vec2 = Vec2::new(1.6, 1.0);

impl Panel {
    /// Metres.
    pub fn size(self) -> Vec2 {
        match self {
            Panel::Hud => Vec2::new(0.8, 0.3),
            Panel::Message => Vec2::new(1.0, 0.375),
            Panel::Big => BIG_SIZE,
        }
    }

    fn pixels(self) -> UVec2 {
        match self {
            Panel::Hud => UVec2::new(1024, 384),
            Panel::Message => UVec2::new(1024, 384),
            Panel::Big => UVec2::new(1024, 640),
        }
    }

    pub(super) fn visible(self, vr: &Vr, gs: &GameState) -> bool {
        let big = gs.intro_active || gs.game_over || gs.game_won || vr.menu.is_some();
        match self {
            Panel::Hud => !big,
            Panel::Message => !big && gs.hud_timer > 0.0 && !gs.hud_message.is_empty(),
            Panel::Big => big,
        }
    }
}

/// Image of each panel.
#[derive(Resource)]
pub struct Screens(pub Vec<(Panel, Handle<Image>)>);

const ROW_TOP: f32 = 112.0;
const ROW_STEP: f32 = 72.0;
const ROW_HEIGHT: f32 = 64.0;
const ROW_SIDE: f32 = 130.0;

/// Menu row under a point of the big panel.
pub fn menu_row(uv: Vec2) -> Option<usize> {
    let p = uv * Panel::Big.pixels().as_vec2();
    let y = p.y - ROW_TOP;
    if !(ROW_SIDE..=1024.0 - ROW_SIDE).contains(&p.x) || y < 0.0 {
        return None;
    }
    let row = (y / ROW_STEP) as usize;
    (row < MENU.len() && y - row as f32 * ROW_STEP <= ROW_HEIGHT).then_some(row)
}

/// A text the game state decides.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Slot {
    Area,
    Strength,
    Stats,
    Message,
    Title,
    Body,
    Prompt,
    Row(usize),
}

#[derive(Component)]
struct StrengthBar;

#[derive(Component)]
struct RowBox(usize);

pub struct PanelsPlugin;

impl Plugin for PanelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_screens).add_systems(
            PostUpdate,
            (fill, switch_cameras).chain().in_set(VisualSet).before(super::visuals::place_parts),
        );
    }
}

const GREEN: Color = Color::srgb(82.0 / 255.0, 1.0, 82.0 / 255.0);
const YELLOW: Color = Color::srgb(1.0, 1.0, 0.333);
const CREAM: Color = Color::srgb(1.0, 0.933, 0.733);

fn text(slot: Slot, size: f32, color: Color) -> impl Bundle {
    (
        slot,
        Text::new(""),
        TextFont { font_size: FontSize::Px(size), ..default() },
        TextColor(color),
        TextLayout::new(Justify::Center, LineBreak::WordBoundary),
    )
}

fn spawn_screens(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut screens = Vec::new();
    for (i, panel) in PANELS.into_iter().enumerate() {
        let image = images.add(screen_image(panel.pixels()));
        let camera = commands
            .spawn((
                panel,
                Camera2d,
                Camera {
                    order: -20 - i as isize,
                    is_active: false,
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    ..default()
                },
                Msaa::Off,
                RenderTarget::Image(image.clone().into()),
            ))
            .id();
        screens.push((panel, image));
        let mut root = commands.spawn((
            bevy::ui::UiTargetCamera(camera),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: match panel {
                    Panel::Message => JustifyContent::FlexEnd,
                    _ => JustifyContent::Center,
                },
                ..default()
            },
        ));
        match panel {
            Panel::Hud => root.insert(BackgroundColor(Color::BLACK.with_alpha(0.65))).with_children(
                |p| {
                    p.spawn(text(Slot::Area, 72.0, GREEN));
                    p.spawn((
                        Node {
                            width: px(760),
                            height: px(36),
                            margin: UiRect::vertical(px(14)),
                            border: UiRect::all(px(4)),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.6, 0.6, 0.6)),
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            StrengthBar,
                            Node { width: percent(100), height: percent(100), ..default() },
                            BackgroundColor(GREEN),
                        ));
                    });
                    p.spawn(text(Slot::Strength, 48.0, YELLOW));
                    p.spawn(text(Slot::Stats, 48.0, Color::WHITE));
                },
            ),
            Panel::Message => root.with_children(|p| {
                p.spawn((
                    Node { padding: UiRect::axes(px(28), px(14)), max_width: percent(100), ..default() },
                    BackgroundColor(Color::BLACK.with_alpha(0.75)),
                ))
                .with_child(text(Slot::Message, 48.0, YELLOW));
            }),
            Panel::Big => root
                .insert(BackgroundColor(Color::srgba(0.05, 0.03, 0.01, 0.97)))
                .with_children(|p| {
                    p.spawn(text(Slot::Title, 92.0, YELLOW));
                    p.spawn(Node { margin: UiRect::vertical(px(28)), max_width: percent(92), ..default() })
                        .with_child(text(Slot::Body, 38.0, Color::srgb(0.75, 0.75, 0.75)));
                    p.spawn(Node { height: px(60), ..default() })
                        .with_child(text(Slot::Prompt, 46.0, CREAM));
                    for i in 0..MENU.len() {
                        p.spawn((
                            RowBox(i),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(ROW_SIDE),
                                right: px(ROW_SIDE),
                                top: px(ROW_TOP + ROW_STEP * i as f32),
                                height: px(ROW_HEIGHT),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_child(text(Slot::Row(i), 44.0, Color::WHITE));
                    }
                    p.spawn((
                        MenuTitle,
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(24),
                            display: Display::None,
                            ..default()
                        },
                        Text::new("CASTLE MASTER"),
                        TextFont { font_size: FontSize::Px(60.0), ..default() },
                        TextColor(YELLOW),
                    ));
                }),
        };
    }
    commands.insert_resource(Screens(screens));
}

#[derive(Component)]
struct MenuTitle;

fn row_label(item: MenuItem, opts: &Options) -> String {
    let on = |b: bool| if b { "on" } else { "off" };
    match item {
        MenuItem::Resume => "Resume".into(),
        MenuItem::Turn => {
            format!("Turning: {}", if opts.smooth_turn { "smooth" } else { "30 degree steps" })
        }
        MenuItem::Vignette => format!("Comfort vignette: {}", on(opts.vignette)),
        MenuItem::Hand => {
            format!("Shooting hand: {}", if opts.left_handed { "left" } else { "right" })
        }
        MenuItem::Calibrate => "Measure my height again".into(),
        MenuItem::Restart => "Restart game".into(),
        MenuItem::Quit => "Quit".into(),
    }
}

/// Text size at which a message fits its panel.
pub fn message_size(text: &str) -> f32 {
    const WIDTH: f32 = 960.0;
    const HEIGHT: f32 = 350.0;
    // Fira Mono advances 0.6 em; the line height is 1.2 em.
    for size in [56.0f32, 48.0, 42.0, 36.0, 32.0] {
        let per_line = (WIDTH / (size * 0.6)).floor().max(1.0) as usize;
        let lines: usize = text
            .lines()
            .map(|l| {
                let (mut lines, mut used) = (1, 0);
                for word in l.split_whitespace() {
                    let n = word.chars().count();
                    if used > 0 && used + 1 + n > per_line {
                        lines += 1;
                        used = n;
                    } else {
                        used += n + (used > 0) as usize;
                    }
                }
                lines
            })
            .sum();
        if lines as f32 * size * 1.2 <= HEIGHT {
            return size;
        }
    }
    28.0
}

fn slot_text(slot: Slot, vr: &Vr, gs: &GameState, gd: &GameData) -> String {
    let string = |i: usize| gd.strings.get(i).map(|s| s.trim().to_string());
    match slot {
        Slot::Area => {
            // An area with a live spirit shows its warning instead of its name.
            if gs.under_fire
                && let Some(s) = string(116).filter(|s| !s.is_empty())
            {
                return s;
            }
            gd.db
                .areas
                .iter()
                .find(|a| a.area_id == gs.current_area)
                .and_then(|a| {
                    freescape_data::resolve_area_name(&gd.strings, gs.current_area, a.name_index)
                })
                .unwrap_or_default()
                .trim()
                .to_string()
        }
        Slot::Strength => {
            let mode = match (gs.crawling, vr.run) {
                (true, _) => "crawling",
                (_, true) => "running",
                _ => "walking",
            };
            format!("Spirits {}/{}   {mode}", gs.fcl.vars[28].max(0), crate::CASTLE_SPIRITS_TO_KILL)
        }
        Slot::Stats => {
            format!("Keys {}/10   Score {:07}", gs.keys_collected.len(), gs.fcl.vars[61].max(0))
        }
        Slot::Message => gs.hud_message.clone(),
        Slot::Row(i) => row_label(MENU[i], &vr.opts),
        _ if vr.menu.is_some() => String::new(),
        Slot::Title => match (gs.intro_active, gs.game_won) {
            (true, _) => "CASTLE MASTER".into(),
            (_, true) => "YOU HAVE ESCAPED".into(),
            _ => "GAME OVER".into(),
        },
        Slot::Body if gs.intro_active => {
            "Freescape Engine - Bevy port\nOriginally by Incentive Software, 1990".into()
        }
        Slot::Body => {
            // Dying of wounds has no message in the original either.
            let why = match (gs.game_won, gs.countdown <= 0) {
                (true, _) => crate::resolve_message(&gd.strings, &gd.riddles, crate::CASTLE_MSG_WIN),
                (_, true) => {
                    crate::resolve_message(&gd.strings, &gd.riddles, crate::CASTLE_MSG_TIMEOUT)
                }
                _ => String::new(),
            };
            format!(
                "{why}\n\nKeys {}/10   Score {:07}",
                gs.keys_collected.len(),
                gs.fcl.vars[61].max(0)
            )
        }
        Slot::Prompt if gs.intro_active => {
            if gs.intro_elapsed < crate::INTRO_READY_SECS {
                "loading...".into()
            } else if (gs.intro_elapsed * 2.0) as i32 % 2 == 0 {
                "PULL THE TRIGGER TO BEGIN".into()
            } else {
                String::new()
            }
        }
        Slot::Prompt if vr.ended_for > END_READY => "Pull the trigger to play again".into(),
        Slot::Prompt => String::new(),
    }
}

fn fill(
    vr: Res<Vr>,
    gs: Res<GameState>,
    gd: Res<GameData>,
    mut texts: Query<(&Slot, &mut Text, &mut TextFont)>,
    mut bar: Query<&mut Node, (With<StrengthBar>, Without<RowBox>, Without<MenuTitle>)>,
    mut rows: Query<(&RowBox, &mut Node, &mut BackgroundColor), Without<MenuTitle>>,
    mut title: Query<&mut Node, With<MenuTitle>>,
) {
    for (slot, mut text, mut font) in &mut texts {
        let now = slot_text(*slot, &vr, &gs, &gd);
        if text.0 != now {
            if *slot == Slot::Message {
                font.font_size = FontSize::Px(message_size(&now));
            }
            text.0 = now;
        }
    }
    let strength = gs.fcl.shield.clamp(0, gs.fcl.max_shield) as f32 / gs.fcl.max_shield.max(1) as f32;
    for mut node in &mut bar {
        let width = percent(100.0 * strength);
        if node.width != width {
            node.width = width;
        }
    }
    let display = if vr.menu.is_some() { Display::Flex } else { Display::None };
    for (row, mut node, mut back) in &mut rows {
        if node.display != display {
            node.display = display;
        }
        let color = if vr.hover == Some(row.0) {
            Color::srgb(0.2, 0.35, 0.6)
        } else {
            Color::srgba(1.0, 1.0, 1.0, 0.08)
        };
        back.set_if_neq(BackgroundColor(color));
    }
    for mut node in &mut title {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Only panels somebody looks at cost a render pass.
fn switch_cameras(
    live: Res<XrLive>,
    vr: Res<Vr>,
    gs: Res<GameState>,
    mut cameras: Query<(&Panel, &mut Camera)>,
) {
    for (panel, mut camera) in &mut cameras {
        let on = live.0 && panel.visible(&vr, &gs);
        if camera.is_active != on {
            camera.is_active = on;
        }
    }
}
