use std::f32::{self, consts::PI};

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

mod controller;
pub use controller::{PlayerController, PlayerControllerPlugin};

#[derive(Resource, Reflect)]
pub struct FPSCameraConfig {
    pub sensitivity: f32,
}
const RADIANS_PER_DOT: f32 = 2. * PI;

impl Default for FPSCameraConfig {
    fn default() -> Self {
        // Self {
        //     sensitivity: 0.0275212525,
        // }
        FPSCameraConfig::with_sens(16.351, 800)
    }
}

impl FPSCameraConfig {
    // in / 360
    pub fn with_sens(sens: f32, dpi: usize) -> Self {
        // in / revolution * dot / in -> dot / revolution
        // * revolution / TAU -> dot / rad
        // ^ -1 -> rad / dot
        let sensitivity = 1. / (sens * (dpi as f32));
        println!("sensitivity: {:?}", sensitivity);
        Self { sensitivity }
    }
}

/// Marker trait for fps camera
#[derive(Component, Default, Clone, Debug)]
pub struct FPSCamera {
    pub pitch: f32,
    pub yaw: f32,
}

pub struct FPSCameraPlugin;
impl Plugin for FPSCameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FPSCameraConfig::default())
            .add_systems(Update, update);
    }
}

#[derive(Resource, Clone, Copy, DerefMut, Deref)]
pub struct GrabMouse(pub bool);
fn update(
    q_fps_camera: Single<(&mut FPSCamera, &mut Transform)>,
    grab_mouse: ResMut<GrabMouse>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    config: Res<FPSCameraConfig>,
) {
    if !**grab_mouse {
        return;
    }

    let (mut state, mut transform) = q_fps_camera.into_inner();
    debug!(?state);

    if mouse_motion.delta != Vec2::ZERO {
        state.pitch = (state.pitch - (mouse_motion.delta.y * config.sensitivity * RADIANS_PER_DOT))
            .clamp(-PI / 2., PI / 2.);
        state.yaw -= mouse_motion.delta.x * config.sensitivity * RADIANS_PER_DOT;
        transform.rotation = Quat::from_euler(EulerRot::ZYX, 0.0, state.yaw, state.pitch);
    }
}
