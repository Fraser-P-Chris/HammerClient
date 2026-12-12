//! HammerClient: the Bevy program.
//!
//! Loads a map and its tileset and draws every picture as a sprite, with
//! scrolling and zoom (CLIENT.md §5 step 2), the viewed level, cut-away
//! floors and the square under the mouse (step 3). Options are in
//! `options.rs`; loading, the drawing list and the view rules are in the
//! library.

use bevy::app::AppExit;
use bevy::asset::UnapprovedPathMode;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::sprite::Anchor;
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};

use hammer_client::bank::{Bank, Frame};
use hammer_client::draw::{self, Placement};
use hammer_client::map::Map;
use hammer_client::options::{self, Options};
use hammer_client::tileset::Tileset;
use hammer_client::view;

// Same window size as the map editor (refcode/main.rs).
const WINDOW_W: u32 = 1280;
const WINDOW_H: u32 = 800;

/// Smooth zoom (user, 2026-12-12): the art stays at scale 1 and the
/// camera moves nearer or further. Limits as camera scale: 0.5 = 200 %
/// (nearer), 4 = 25 % (further). Each wheel notch changes it by 15 %.
const MIN_SCALE: f32 = 0.5;
const MAX_SCALE: f32 = 4.0;
const ZOOM_PER_NOTCH: f32 = 0.85;
/// Edge scrolling: how close to the window edge (pixels) and how fast
/// (screen pixels per second, at any zoom).
const EDGE: f32 = 8.0;
const EDGE_SPEED: f32 = 900.0;
/// Sprites get depths between 0 and this, in drawing order.
const DEPTH_RANGE: f32 = 900.0;

#[derive(Resource)]
struct Settings(Options);

/// The loaded map with its drawing list and cut-away values.
struct Scene {
    map: Map,
    ts: Tileset,
    placements: Vec<Placement>,
    /// Cut-away value per square (same index as `Map::slots`).
    cut: Vec<u8>,
    /// The `shared/specials` bank: the 3D cursor and other markers.
    specials: Bank,
}

/// The 3D cursor on the square under the mouse: frame 0 of
/// `shared/specials` (green brackets around the square's box). Which
/// frame the original uses when is **unverified**; the other coloured
/// cursors (frames 20–34, 48–51) look like the action cursors.
const CURSOR_FRAME: usize = 0;

/// Marks the 3D cursor sprite.
#[derive(Component)]
struct Cursor3d;

/// The loaded map, or why it could not be loaded. Problems are shown on
/// our own screen instead of a message box (CLIENT.md §1).
#[derive(Resource)]
struct Loaded(Result<Scene, String>);

/// Levels 0 up to this one are shown (0–6; the player sees 1–7).
#[derive(Resource)]
struct ViewedLevel(i32);

/// The square under the mouse, if any (CLIENT.md §4.4).
#[derive(Resource, Default)]
struct Hover(Option<[i32; 3]>);

/// A map sprite: its index in `Scene::placements`.
#[derive(Component)]
struct MapPicture(usize);

/// The status line (viewed level, square under the mouse).
#[derive(Component)]
struct StatusText;

/// The camera may only show the play area (DATA.md §3): its centre stays
/// inside this box (world units: x right, y up).
#[derive(Resource)]
struct ViewBounds(Rect);

fn main() -> AppExit {
    let options = match options::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("hammer_client: {e}");
            eprintln!("{}", options::USAGE);
            return AppExit::error();
        }
    };
    let loaded = load(&options);

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "HammerClient".into(),
                        resolution: WindowResolution::new(WINDOW_W, WINDOW_H).with_scale_factor_override(1.0),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                // The game's art is pixel art: no smoothing when zoomed.
                .set(ImagePlugin::default_nearest())
                // Sheets are loaded by absolute path from the data folder,
                // which lies outside Bevy's asset folder.
                .set(AssetPlugin { unapproved_path_mode: UnapprovedPathMode::Allow, ..default() }),
        )
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(ViewedLevel(options.level))
        .insert_resource(Settings(options))
        .insert_resource(Loaded(loaded))
        .insert_resource(ViewBounds(Rect::default()))
        .init_resource::<Hover>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                camera_controls,
                level_keys,
                show_level.after(level_keys),
                hover_square.after(camera_controls).after(level_keys),
                move_cursor.after(hover_square),
                status_text.after(hover_square),
                quit_after_frames,
            ),
        )
        .run()
}

/// Checks the data folder, then reads the map and its tileset and works
/// out the drawing list and cut-away values.
fn load(options: &Options) -> Result<Scene, String> {
    options::check_data_dir(&options.data_dir)?;
    let info = hammer_client::text::Document::read(&options.data_dir.join("maps").join(&options.map).join("map.txt"))
        .map_err(|e| e.to_string())?;
    let tileset = info.need("tileset").map_err(|e| e.to_string())?;
    let ts = Tileset::load(&options.data_dir, tileset).map_err(|e| e.to_string())?;
    let map = Map::load(&options.data_dir, &options.map, &ts).map_err(|e| e.to_string())?;
    let placements = draw::placements(&map, &ts);
    let cut = view::cut_away(&map, &ts);
    let specials = Bank::load(&options.data_dir.join("shared").join("specials.txt")).map_err(|e| e.to_string())?;
    if specials.frame(CURSOR_FRAME).is_none() {
        return Err(format!("{}: no frame {CURSOR_FRAME} (3D cursor)", specials.image.display()));
    }
    Ok(Scene { map, ts, placements, cut, specials })
}

/// Screen position (y down, zoom 1) to Bevy world position (y up).
fn world(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, -y)
}

fn setup(
    mut commands: Commands,
    settings: Res<Settings>,
    loaded: Res<Loaded>,
    assets: Res<AssetServer>,
    mut bounds: ResMut<ViewBounds>,
) {
    // Logged here, not in main(): Bevy's logger starts with the app.
    let scene = match &loaded.0 {
        Ok(v) => v,
        Err(e) => {
            error!("{e}");
            commands.spawn(Camera2d);
            commands.spawn((
                Text2d::new(format!("HammerClient\n\n{e}")),
                TextColor(Color::srgb(1.0, 0.4, 0.4)),
                TextLayout::justify(Justify::Center),
            ));
            return;
        }
    };
    info!("data folder: {}", settings.0.data_dir.display());
    let (map, ts) = (&scene.map, &scene.ts);

    let sheets: Vec<Handle<Image>> = (0..ts.sheets.len())
        .map(|i| {
            let p = ts.sheet_path(i);
            assets.load(std::path::absolute(&p).unwrap_or(p))
        })
        .collect();
    let step = DEPTH_RANGE / scene.placements.len().max(1) as f32;
    let sprites: Vec<_> = scene
        .placements
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let [rx, ry, w, h] = ts.tile(p.tile).rect.map(|v| v as f32);
            let at = world(p.left as f32, p.top as f32);
            (
                Sprite { image: sheets[p.sheet].clone(), rect: Some(Rect::new(rx, ry, rx + w, ry + h)), ..default() },
                Anchor::TOP_LEFT,
                Transform::from_xyz(at.x, at.y, i as f32 * step),
                MapPicture(i),
            )
        })
        .collect();
    info!("{}: {} pictures from {} sheets", map.info.name, sprites.len(), sheets.len());
    commands.spawn_batch(sprites);

    let [l, t, r, b] = draw::play_area_box(map).map(|v| v as f32);
    bounds.0 = Rect::from_corners(world(l, t), world(r, b));
    let centre = bounds.0.center();
    commands.spawn((Camera2d, Transform::from_xyz(centre.x, centre.y, DEPTH_RANGE + 100.0)));
    spawn_debug_text(&mut commands);

    // The 3D cursor, above every map picture; hidden until the mouse is
    // on a square.
    let Frame { rect: [rx, ry, w, h], .. } = scene.specials.frame(CURSOR_FRAME).expect("checked at load");
    let [rx, ry, w, h] = [rx, ry, w, h].map(|v| v as f32);
    let image = std::path::absolute(&scene.specials.image).unwrap_or(scene.specials.image.clone());
    commands.spawn((
        Sprite { image: assets.load(image), rect: Some(Rect::new(rx, ry, rx + w, ry + h)), ..default() },
        Anchor::TOP_LEFT,
        Transform::from_xyz(0.0, 0.0, DEPTH_RANGE + 1.0),
        Visibility::Hidden,
        Cursor3d,
    ));
}

/// A small debug text, top left: viewed level and the square under the
/// mouse. Text only; no buttons or other UI of our own (AGENTS rule 11).
fn spawn_debug_text(commands: &mut Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.0),
            top: Val::Px(12.0),
            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        children![(Text::new(""), StatusText)],
    ));
}

/// Level keys (user, 2026-12-12): Page Up / Page Down one level up /
/// down, 0–6 jump to level 1–7 (FEATURES B5).
fn level_keys(keys: Res<ButtonInput<KeyCode>>, mut level: ResMut<ViewedLevel>) {
    const DIGITS: [KeyCode; 7] = [
        KeyCode::Digit0,
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
    ];
    let mut new = level.0;
    if keys.just_pressed(KeyCode::PageUp) {
        new = view::level_step(new, 1);
    }
    if keys.just_pressed(KeyCode::PageDown) {
        new = view::level_step(new, -1);
    }
    if let Some(n) = DIGITS.iter().position(|k| keys.just_pressed(*k)) {
        new = n as i32;
    }
    if new != level.0 {
        level.0 = new;
    }
}

/// Shows levels 0 up to the viewed one and hides floors cut away at it
/// (CLIENT.md §4.3, §4.4). Runs when the viewed level changes.
fn show_level(level: Res<ViewedLevel>, loaded: Res<Loaded>, pictures: Query<(&MapPicture, &mut Visibility)>) {
    if !level.is_changed() {
        return;
    }
    let Ok(scene) = &loaded.0 else { return };
    for (pic, mut vis) in pictures {
        let p = &scene.placements[pic.0];
        let want = if view::shown(p, level.0, &scene.cut, &scene.map) { Visibility::Inherited } else { Visibility::Hidden };
        vis.set_if_neq(want);
    }
}

/// Finds the square under the mouse: the front shown floor in the play
/// area (CLIENT.md §4.4). `--cursor` pins it to one square instead.
fn hover_square(
    settings: Res<Settings>,
    loaded: Res<Loaded>,
    level: Res<ViewedLevel>,
    mut hover: ResMut<Hover>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera2d>>,
) {
    let Ok(scene) = &loaded.0 else { return };
    if let Some(pinned) = settings.0.cursor {
        if hover.0 != Some(pinned) {
            hover.0 = Some(pinned);
        }
        return;
    }
    let (cam, global) = *camera;
    let at = window.cursor_position().and_then(|c| cam.viewport_to_world_2d(global, c).ok());
    let found = at.and_then(|w| view::floor_at(w.x, -w.y, level.0, &scene.map, &scene.ts, &scene.cut));
    if hover.0 != found {
        hover.0 = found;
    }
}

/// Puts the 3D cursor on the square under the mouse: the square's
/// anchor plus the frame's offset, as map pictures (CLIENT.md §4.2).
fn move_cursor(
    hover: Res<Hover>,
    loaded: Res<Loaded>,
    cursor: Single<(&mut Transform, &mut Visibility), With<Cursor3d>>,
) {
    if !hover.is_changed() {
        return;
    }
    let Ok(scene) = &loaded.0 else { return };
    let (mut tf, mut vis) = cursor.into_inner();
    let Some([x, y, l]) = hover.0 else {
        *vis = Visibility::Hidden;
        return;
    };
    let f = scene.specials.frame(CURSOR_FRAME).expect("checked at load");
    let a = draw::anchor(x, y, l);
    let at = world((a[0] + f.offset[0]) as f32, (a[1] + f.offset[1]) as f32);
    tf.translation.x = at.x;
    tf.translation.y = at.y;
    *vis = Visibility::Inherited;
}

/// "Level n / 7   square x y level" (levels as the player counts them, 1–7).
fn status_text(level: Res<ViewedLevel>, hover: Res<Hover>, mut text: Single<&mut Text, With<StatusText>>) {
    if !level.is_changed() && !hover.is_changed() {
        return;
    }
    let square = match hover.0 {
        Some([x, y, l]) => format!("square {x} {y}, level {}", l + 1),
        None => String::new(),
    };
    text.0 = format!("Level {} / 7    {square}", level.0 + 1);
}

/// Drag with the right or middle button, or hold the mouse at a window
/// edge, to scroll; the wheel zooms smoothly, keeping the point under the
/// mouse in place (FEATURES B3, B4). No keys yet: the
/// key binding list is still open (FEATURES A9).
fn camera_controls(
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    bounds: Res<ViewBounds>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform, &mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (cam, global, mut tf, mut proj) = camera.into_inner();
    let Projection::Orthographic(ortho) = proj.as_mut() else { return };
    let mut centre = tf.translation.truncate();
    let cursor = window.cursor_position();

    if buttons.pressed(MouseButton::Right) || buttons.pressed(MouseButton::Middle) {
        centre += Vec2::new(-motion.delta.x, motion.delta.y) * ortho.scale;
    } else if let Some(c) = cursor {
        let mut dir = Vec2::ZERO;
        if c.x < EDGE {
            dir.x -= 1.0;
        }
        if c.x > window.width() - EDGE {
            dir.x += 1.0;
        }
        if c.y < EDGE {
            dir.y += 1.0;
        }
        if c.y > window.height() - EDGE {
            dir.y -= 1.0;
        }
        centre += dir * EDGE_SPEED * ortho.scale * time.delta_secs();
    }

    if scroll.delta.y != 0.0 {
        // Touchpads report pixels, wheels report notches.
        let notches = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 100.0,
        };
        let before = ortho.scale;
        let after = (before * ZOOM_PER_NOTCH.powf(notches)).clamp(MIN_SCALE, MAX_SCALE);
        if let Some(Ok(at)) = cursor.map(|c| cam.viewport_to_world_2d(global, c)) {
            centre = at + (centre - at) * (after / before);
        }
        ortho.scale = after;
    }

    let b = bounds.0;
    centre = centre.clamp(b.min, b.max);
    tf.translation.x = centre.x;
    tf.translation.y = centre.y;
}

/// `--frames n`: quit after n frames, so tests can start the window and
/// check that it runs. `--screenshot`: save the window 30 frames before.
fn quit_after_frames(
    mut commands: Commands,
    settings: Res<Settings>,
    mut frames: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(limit) = settings.0.quit_after_frames else { return };
    *frames += 1;
    if let Some(path) = &settings.0.screenshot
        && *frames == limit.saturating_sub(30).max(1)
    {
        info!("screenshot: {}", path.display());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
    }
    if *frames >= limit {
        info!("quitting after {limit} frames");
        exit.write(AppExit::Success);
    }
}
