//! HammerClient: the Bevy program.
//!
//! First step (RESEARCH.md §6, step 1): an empty window that proves the
//! toolchain and finds the converted data. Options are in `options.rs`.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};

use hammer_client::options::{self, Options};

// Same window size as the map editor (refcode/main.rs).
const WINDOW_W: u32 = 1280;
const WINDOW_H: u32 = 800;

#[derive(Resource)]
struct Settings(Options);

/// Why the data could not be used, if it could not. Shown on our own
/// screen instead of a message box (DESIGN.md §6.3).
#[derive(Resource)]
struct DataProblem(Option<String>);

fn main() -> AppExit {
    let options = match options::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("hammer_client: {e}");
            eprintln!("usage: hammer_client [--data <dir>] [--frames <n>]");
            return AppExit::error();
        }
    };
    let problem = options::check_data_dir(&options.data_dir).err();

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "HammerClient".into(),
                        resolution: WindowResolution::new(WINDOW_W, WINDOW_H)
                            .with_scale_factor_override(1.0),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                })
                // The game's art is pixel art: no smoothing when zoomed.
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Settings(options))
        .insert_resource(DataProblem(problem))
        .add_systems(Startup, setup)
        .add_systems(Update, quit_after_frames)
        .run()
}

fn setup(mut commands: Commands, settings: Res<Settings>, problem: Res<DataProblem>) {
    // Logged here, not in main(): Bevy's logger starts with the app.
    match &problem.0 {
        None => info!("data folder: {}", settings.0.data_dir.display()),
        Some(e) => error!("{e}"),
    }
    commands.spawn(Camera2d);
    let (text, color) = match &problem.0 {
        None => (
            format!("HammerClient\n\ndata: {}", settings.0.data_dir.display()),
            Color::WHITE,
        ),
        Some(e) => (format!("HammerClient\n\n{e}"), Color::srgb(1.0, 0.4, 0.4)),
    };
    commands.spawn((Text2d::new(text), TextColor(color), TextLayout::justify(Justify::Center)));
}

/// `--frames n`: quit after n frames, so tests can start the window and
/// check that it runs.
fn quit_after_frames(settings: Res<Settings>, mut frames: Local<u32>, mut exit: MessageWriter<AppExit>) {
    let Some(limit) = settings.0.quit_after_frames else { return };
    *frames += 1;
    if *frames >= limit {
        info!("quitting after {limit} frames");
        exit.write(AppExit::Success);
    }
}
