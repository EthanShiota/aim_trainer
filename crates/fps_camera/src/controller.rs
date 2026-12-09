use bevy::prelude::*;

pub struct PlayerControllerPlugin;
impl Plugin for PlayerControllerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (update, apply_velocity).chain());
    }
}

/// Control player movement
#[derive(Component, Debug, Clone, Copy)]
#[require(Velocity)]
pub struct PlayerController {
    pub impulse: f32,
    pub max_velocity: Vec3,
}

#[derive(Component, Debug, Clone, Copy, Default)]
struct Velocity(Vec3);

fn update(
    mut q_controller: Query<(&PlayerController, &mut Transform, &mut Velocity)>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Virtual>>,
) {
    for (settings, mut transform, mut velocity) in q_controller.iter_mut() {
        let PlayerController {
            impulse,
            max_velocity: _,
        } = *settings;

        // scale impulse
        let impulse = impulse * time.delta_secs();

        if keys.pressed(KeyCode::KeyW) {
            velocity.0 += transform.forward().as_vec3() * impulse;
        }
        if keys.pressed(KeyCode::KeyS) {
            velocity.0 += transform.back().as_vec3() * impulse;
        }
        if keys.pressed(KeyCode::KeyA) {
            velocity.0 += transform.left().as_vec3() * impulse;
        }
        if keys.pressed(KeyCode::KeyD) {
            velocity.0 += transform.right().as_vec3() * impulse;
        }
    }
}

fn apply_velocity(
    mut q_controller: Query<(&PlayerController, &mut Transform, &mut Velocity)>,
    time: Res<Time<Virtual>>,
) {
    // Friction Constant
    let b = 1.8;

    for (settings, mut transform, mut velocity) in q_controller.iter_mut() {
        let PlayerController {
            impulse: _,
            max_velocity,
        } = *settings;
        let dt = time.delta_secs();

        velocity.0 = velocity.0.clamp(-max_velocity, max_velocity);
        transform.translation += velocity.0 * dt;

        let vol = velocity.0;
        let dir = vol.signum();

        velocity.0 += -vol * dt * b;
        let new_dir = velocity.0.signum();

        velocity.0 *= (dir + new_dir).signum().abs();
    }
}
