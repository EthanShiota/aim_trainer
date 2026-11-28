use std::f32::consts::PI;

use bevy::{
    color::palettes::{
        css::BLUE_VIOLET,
        tailwind::{GREEN_300, RED_800},
    },
    prelude::*,
    render::render_resource::AsBindGroup,
};

use crate::{input::Hovered, target::Target};

#[derive(AsBindGroup, Debug, Clone, Asset, Component, Reflect)]
pub struct TargetMaterial {
    #[uniform(100)]
    pub color: LinearRgba,
    #[uniform(101)]
    pub ring: f32,
    #[uniform(102)]
    pub ring_width: f32,
    #[uniform(103)]
    pub hovered: u32,
    #[uniform(104)]
    pub ready: u32, // indicates target is ready to hit
    #[uniform(105)]
    pub priority: u32,
}

impl Material for TargetMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "embedded://aim_game/target/target_material.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        -64. + self.priority as f32
    }
}

impl Default for TargetMaterial {
    fn default() -> Self {
        TargetMaterial {
            hovered: 0,
            ready: 0,
            ring: 0.1,
            ring_width: 0.1,
            color: GREEN_300.into(),
            priority: u32::MAX,
        }
    }
}

pub fn tick(
    q_hovered: Query<&Hovered>,
    q_mat: Query<(Entity, &MeshMaterial3d<TargetMaterial>), With<Target>>,
    mut target_mats: ResMut<Assets<TargetMaterial>>,
) {
    return;
    for (ent, mat) in q_mat.into_iter() {
        if let Some(mut mat) = target_mats.get_mut(mat.id()) {
            match q_hovered.get(ent) {
                Ok(Hovered(order)) => {
                    mat.color = Oklaba::from(BLUE_VIOLET)
                        .mix(&Oklaba::from(RED_800), 1. - f32::exp(-(*order as f32)))
                        .into();
                }
                Err(_) => mat.color = GREEN_300.into(),
            }
        }
    }
}
