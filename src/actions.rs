use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
    state::state::FreelyMutableState,
    window::{PrimaryWindow, WindowMode},
};
use bevy_enhanced_input::prelude::*;
use fps_camera::PlayerController;

use crate::{
    PlayerCamera,
    input::Hovered,
    state::{AppState, GameState},
    target::{Marker, Target, events::TargetHit},
};

// register actions for bevy_enhanced_input
pub struct ActionPlugin;

impl Plugin for ActionPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(on_start_toggle_fullscreen)
            .add_observer(on_start_toggle_debug_overlay)
            .add_observer(on_start_debug_ui)
            .add_observer(on_start_toggle_free_cam)
            .add_observer(on_start_pause)
            .add_observer(on_start_fire_weapon);
    }
}

#[derive(InputAction)]
#[action_output(bool)]
pub struct ToggleFullscreen;

fn on_start_toggle_fullscreen(
    _: On<Start<ToggleFullscreen>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut maximized: Local<bool>,
) {
    *maximized = !*maximized;
    if *maximized {
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    } else {
        window.mode = WindowMode::Windowed;
    }
}

#[derive(InputAction)]
#[action_output(bool)]
pub struct ToggleDebugOverlay;

fn on_start_toggle_debug_overlay(
    _: On<Start<ToggleDebugOverlay>>,
    mut ui: ResMut<GlobalUiDebugOptions>,
) {
    ui.enabled.toggle();
}

#[derive(InputAction)]
#[action_output(bool)]
pub struct ToggleMouseCapture;

#[derive(InputAction)]
#[action_output(bool)]
pub struct ToggleFreeCam;

fn on_start_toggle_free_cam(
    _: On<Start<ToggleFreeCam>>,
    mut q_cam: Query<(Entity, Has<PlayerController>, &mut Transform), With<PlayerCamera>>,
    mut commands: Commands,
) {
    if let Ok((cam, has_controller, mut transform)) = q_cam.single_mut() {
        if has_controller {
            commands.entity(cam).remove::<PlayerController>();
            transform.translation = Vec3::ZERO;
        } else {
            commands.entity(cam).insert(PlayerController {
                impulse: 80.,
                max_velocity: Vec3::splat(200.),
            });
        }
    }
}

#[derive(InputAction)]
#[action_output(bool)]
pub struct FireWeapon;

fn on_start_fire_weapon(
    _: On<Fire<FireWeapon>>,
    q_hit: Query<(Entity, &Marker), (With<Target>, With<Hovered>)>,
    mut commands: Commands,
) {
    let mut hits = q_hit.iter().sort::<&Marker>();
    if let Some((t, _)) = hits.next() {
        commands.entity(t).trigger(TargetHit);
    }
}

#[derive(InputAction)]
#[action_output(bool)]
pub struct DebugUI;

fn on_start_debug_ui(_: On<Start<DebugUI>>, mut commands: Commands) {
    commands.set_state(AppState::UiDebug);
}

#[derive(InputAction)]
#[action_output(bool)]
pub struct Pause;

fn on_start_pause(_: On<Start<Pause>>, mut commands: Commands, game_state: Res<State<GameState>>) {
    let game_state = game_state.get();
    match game_state {
        GameState::Playing => {
            commands.set_state(GameState::Paused);
        }
        GameState::Paused => commands.set_state(GameState::Playing),
    }
}
