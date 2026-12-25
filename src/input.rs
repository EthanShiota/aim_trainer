use crate::actions::{self, DebugUI, FireWeapon, Pause, ToggleDebugOverlay, ToggleFreeCam, ToggleFullscreen};
use crate::state::AppState;
use crate::target::{DebugMode, Marker, Target};
use crate::{GameAction, GameState, PlayerCamera};
use bevy::input_focus::InputFocus;
use bevy::text::EditableText;
use bevy_egui::input::EguiWantsInput;
use bevy_enhanced_input::prelude::*;
use fps_camera::{FPSCamera, PlayerController};

use super::GameSettings;
use bevy::app::AnimationSystems;
use bevy::picking::mesh_picking::ray_cast::RayCastVisibility::Visible;
use bevy::prelude::*;

#[derive(SystemSet, Hash, Debug, PartialEq, PartialOrd, Ord, Eq, Clone, Copy)]
pub struct InputSet;

pub struct GameInputPlugin;
impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(
                Update,
                    disable_global_binds_in_textbox,
            )
            .add_systems(
                PreUpdate,
                update_raycast
                    .in_set(InputSet)
                    .distributive_run_if(in_state(GameState::Playing)),
            )
            .add_systems(PostUpdate, remove_hovered.after(AnimationSystems))
            .add_plugins(actions::ActionPlugin)
            .add_input_context::<GlobalBindContext>()
            .add_input_context::<InGameBindContext>()
            .sync_context_to_state::<InGameBindContext, GameState>()
            .sync_context_to_state::<InGameBindContext, AppState>()
            .add_systems(Startup, (binds.spawn(), weapon_binds));
    }
}

#[derive(Component, Clone, Copy, Default)]
struct GlobalBindContext;

#[derive(Component, Clone, Copy, Default)]
struct InGameBindContext;


fn weapon_binds(game_settings: Res<GameSettings>, mut commands: Commands) {
    let binds: bevy::prelude::Vec<_> = game_settings.keybinds.get(&GameAction::FireWeapon).unwrap().into_iter().map(|k| Binding::from(*k)).chain(
        game_settings.mousebinds.get(&GameAction::FireWeapon).unwrap().iter().map(|k| Binding::from(*k))
    ).map(|binding| Box::new(bsn!{
        Action::<FireWeapon>::new()
        Press
        Bindings [binding]
    })).collect();
    let binds = bsn! {
        InGameBindContext
        ~ActiveInStates::<InGameBindContext, AppState>::single(AppState::InGame)
        ~ActiveInStates::<InGameBindContext, GameState>::single(GameState::Playing)
        Actions<InGameBindContext> [
            {binds}
        ]
    };
    commands.spawn_scene(binds);
}
// Spawn binds
fn binds() -> impl SceneList {
    bsn_list! {
        GlobalBindContext
        Actions<GlobalBindContext> [
            Action::<ToggleFullscreen>::new()
            Bindings [
                Binding(KeyCode::KeyF)
            ]
            --
            Action::<ToggleDebugOverlay>::new()
            Bindings [
                Binding(KeyCode::Equal)
            ]
            --
            Action::<DebugUI>::new()
            Bindings [
                Binding(KeyCode::Comma)
            ]
            --
            Action::<ToggleFreeCam>::new()
            Bindings [
                Binding(KeyCode::Backslash)
            ]
        ]
        --
        InGameBindContext
        ~ActiveInStates::<InGameBindContext, AppState>::single(AppState::InGame)
        Actions<InGameBindContext> [
            Action::<Pause>::new()
            Bindings [
                Binding(KeyCode::Escape)
            ]
        ]
    }
}

fn disable_global_binds_in_textbox(
    egui_focus: Res<EguiWantsInput>,
    focus: Res<InputFocus>,
    q_window: Query<&Window>,
    q_text: Query<&EditableText>,
    q_binds: Single<Entity, With<Actions<GlobalBindContext>>>,
    mut commands: Commands,
) {
    // don't trigger if something is focused i.e. text input
    if egui_focus.wants_any_keyboard_input()
        || 
    // continue if
    // -> no focus
    // -> window focus
    // -> not text focus
    !focus.get().is_none_or(|e| q_window.contains(e) || !q_text.contains(e))
    {
        commands.entity(*q_binds).insert(ContextActivity::<GlobalBindContext>::INACTIVE);
    } else {
        commands.entity(*q_binds).insert(ContextActivity::<GlobalBindContext>::ACTIVE);
    }


}

#[derive(Component, Deref)]
pub struct Hovered(pub usize);
fn update_raycast(
    mut ray_cast: MeshRayCast,
    q_cam: Query<&Transform, With<FPSCamera>>,
    q_target: Query<&Target>,
    mut commands: Commands,
) {
    for cam in q_cam.iter() {
        // Cast hovered ray from fps camera look direction
        let ray = Ray3d::new(cam.translation, cam.forward());

        // Filter out non target meshes
        let filter = |entity| q_target.contains(entity);
        let settings = MeshRayCastSettings::default()
            .with_filter(&filter)
            .with_visibility(Visible)
            .never_early_exit();

        let results = ray_cast.cast_ray(ray, &settings);

        for (idx, (entity, _hit)) in results.iter().enumerate() {
            // Hovered idx is likely non-deterministic as targets can be at identical distances from the camera
            // or it is incorrect way of ordering hit priority
            commands.entity(*entity).insert(Hovered(idx));
        }
    }
}

fn remove_hovered(mut commands: Commands, q_hovered: Query<Entity, With<Hovered>>) {
    for hovered in q_hovered.into_iter() {
        commands.entity(hovered).remove::<Hovered>();
    }
}
