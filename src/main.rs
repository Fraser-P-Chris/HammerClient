//! HammerClient: the Bevy program.
//!
//! Step 2 (CLIENT.md §5): load a map and its tileset and draw every
//! picture as a sprite, with scrolling and zoom. Options are in
//! `options.rs`; loading and the drawing list are in the library.

use bevy::app::AppExit;
use bevy::asset::UnapprovedPathMode;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::sprite::Anchor;
use bevy::window::{PresentMode, PrimaryWindow, WindowResolution};

use hammer_client::draw;
use hammer_client::map::Map;
use hammer_client::options::{self, Options};
use hammer_client::tileset::Tileset;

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

/// The loaded map, or why it could not be loaded. Problems are shown on
/// our own screen instead of a message box (CLIENT.md §1).
#[derive(Resource)]
struct Loaded(Result<(Map, Tileset), String>);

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
        .insert_resource(Settings(options))
        .insert_resource(Loaded(loaded))
        .insert_resource(ViewBounds(Rect::default()))
        .add_systems(Startup, setup)
        .add_systems(Update, (camera_controls, quit_after_frames))
        .run()
}

/// Checks the data folder, then reads the map and its tileset.
fn load(options: &Options) -> Result<(Map, Tileset), String> {
    options::check_data_dir(&options.data_dir)?;
    let info = hammer_client::text::Document::read(&options.data_dir.join("maps").join(&options.map).join("map.txt"))
        .map_err(|e| e.to_string())?;
    let tileset = info.need("tileset").map_err(|e| e.to_string())?;
    let ts = Tileset::load(&options.data_dir, tileset).map_err(|e| e.to_string())?;
    let map = Map::load(&options.data_dir, &options.map, &ts).map_err(|e| e.to_string())?;
    Ok((map, ts))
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
    let (map, ts) = match &loaded.0 {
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

    let sheets: Vec<Handle<Image>> = (0..ts.sheets.len())
        .map(|i| {
            let p = ts.sheet_path(i);
            assets.load(std::path::absolute(&p).unwrap_or(p))
        })
        .collect();
    let placements = draw::placements(map, ts);
    let step = DEPTH_RANGE / placements.len().max(1) as f32;
    let sprites: Vec<_> = placements
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let [rx, ry, w, h] = ts.tile(p.tile).rect.map(|v| v as f32);
            let at = world(p.left as f32, p.top as f32);
            (
                Sprite { image: sheets[p.sheet].clone(), rect: Some(Rect::new(rx, ry, rx + w, ry + h)), ..default() },
                Anchor::TOP_LEFT,
                Transform::from_xyz(at.x, at.y, i as f32 * step),
            )
        })
        .collect();
    info!("{}: {} pictures from {} sheets", map.info.name, sprites.len(), sheets.len());
    commands.spawn_batch(sprites);

    let [l, t, r, b] = draw::play_area_box(map).map(|v| v as f32);
    bounds.0 = Rect::from_corners(world(l, t), world(r, b));
    let centre = bounds.0.center();
    commands.spawn((Camera2d, Transform::from_xyz(centre.x, centre.y, DEPTH_RANGE + 100.0)));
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
