#![allow(unused)]
use bevy::asset::embedded_asset;
use bevy::asset::io::embedded::GetAssetServer;
use bevy::camera::visibility::RenderLayers;
use bevy::color::ColorCurve;
use bevy::color::palettes::css::{DARK_BLUE, LIGHT_BLUE, RED, TURQUOISE};
use bevy::color::palettes::tailwind::{RED_900, VIOLET_400};
use bevy::gltf::{self, GltfMesh, GltfPrimitive};
use bevy::math::{Affine3A, DAffine3, DQuat, DVec3, dmat3};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::wireframe::{Wireframe, WireframePlugin};
use bevy::render::render_resource::AsBindGroup;
use bevy_egui::egui::color_picker::show_color;
use tracing::{Instrument, instrument};

use std::{f32, ops::Range, time::Duration};

use bevy::{
    animation::{AnimatedBy, animate_targets, animated_field},
    asset::{RenderAssetUsages, uuid::Uuid},
    color::palettes::tailwind::{BLUE_300, GREEN_400, RED_100, RED_800},
    curve,
    prelude::*,
};

use crate::input::Hovered;
use crate::scoreing::{LifetimeEvent, Score, SliderScorer};
use crate::target::Active;
use crate::target::components::beat_map::BeatMapResource;
use crate::target::components::marker::curve::math_helpers::{circle, sample_circle};
use crate::{
    AppState, GameState,
    scoreing::Lifetime,
    target::{
        DebugMode, Target, TargetResource, events::*, target::FadeIn,
        target_material::TargetMaterial,
    },
};
use crate::{GameplaySettings, SoundSettings};

pub struct CurvePlugin;
impl Plugin for CurvePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "curve_marker.wesl");
        app.add_systems(
            Update,
            (curve_marker_gizmos.run_if(resource_equals(DebugMode(true))),),
        )
        .add_plugins(MaterialPlugin::<CurveMarkerMaterial>::default())
        .add_systems(
            Update,
            tick_curve_material.run_if(in_state(GameState::Playing)),
        )
        .insert_gizmo_config(
            CurveGizmo,
            GizmoConfig {
                render_layers: bevy::camera::visibility::RenderLayers::layer(0),
                ..default()
            },
        )
        .add_observer(on_spawn_hint)
        .add_observer(change_slider_color);
    }
}

#[derive(AsBindGroup, Clone, Asset, TypePath, Debug)]
pub struct CurveMarkerMaterial {
    #[uniform(0)]
    before_color: LinearRgba,

    #[uniform(1)]
    after_color: LinearRgba,

    // [0,1] -> indicate slider progress
    #[uniform(2)]
    t: f32,

    #[uniform(3)]
    slides: u32,

    color: ColorCurve<Oklaba>,

    elapsed_time: Timer,
}

/// Animate Curve material by updating the uniforms
fn tick_curve_material(
    mut materials: ResMut<Assets<CurveMarkerMaterial>>,
    q_animate: Query<&MeshMaterial3d<CurveMarkerMaterial>, With<AnimateCurveMarker>>,
    time: Res<Time<Virtual>>,
) {
    for ent in q_animate.iter() {
        if let Some(mut mat) = materials.get_mut(ent.id()) {
            mat.elapsed_time.tick(time.delta());
            mat.t = mat.elapsed_time.fraction();
        }
    }
}

#[instrument(skip_all)]
fn change_slider_color(
    e: On<SliderRepeat>,
    mut materials: ResMut<Assets<CurveMarkerMaterial>>,
    q_parent: Query<&ChildOf>,
    q_handle: Query<&MeshMaterial3d<CurveMarkerMaterial>>,
) {
    let parent = q_parent.get(e.0).unwrap();
    let handle = q_handle.get(parent.parent()).unwrap().id();
    let mut mat = materials.get_mut(handle).unwrap();
    debug!(material = ?*mat);
    let next_color_t = mat.t + (mat.slides as f32).recip();
    mat.before_color = mat.after_color;
    mat.after_color = mat.color.sample_clamped(next_color_t).into();
    if next_color_t >= 1. {
        mat.after_color.alpha = 0.;
    }
}

#[derive(Component)]
struct AnimateCurveMarker;

impl Material for CurveMarkerMaterial {
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "embedded://aim_game/target/components/marker/curve_marker.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Display preview of curve and then spawn curve in
#[derive(Component, Clone)]
#[require(super::Marker)]
pub struct CurveMarker {
    pub curve: bevy::curve::SampleAutoCurve<Vec3>,
    pub num_ticks: f32,
    pub slides: usize,
    // duration of curve
    pub duration: f32,
}

#[derive(GizmoConfigGroup, Default, Reflect)]
pub struct CurveGizmo;

fn curve_marker_gizmos(
    q_curve_marker: Query<(Entity, (&Visibility, &mut CurveMarker))>,
    mut gizmos: Gizmos<CurveGizmo>,
) {
    for (_, (vis, curve)) in q_curve_marker {
        let color = if Visibility::Visible == *vis {
            BLUE_300
        } else {
            GREEN_400
        };

        let curve_info = generate_curve_info(&curve.curve);
        for (idx, segment) in curve_info.iter().enumerate() {
            gizmos.arrow(
                segment.position,
                segment.position + segment.normal.normalize() * 2.,
                RED_900,
            );
            let y = segment.normal.to_vec3a().cross(Vec3A::Z);
            let transform = mat3a(segment.normal.to_vec3a(), y, Vec3A::Z).inverse();
            let mut circ = sample_circle(10, transform, 2.);
            circ.iter_mut().for_each(|v| v.position += segment.position);

            for sample in circ {
                gizmos.line(sample.position, segment.position, VIOLET_400);
            }
        }

        gizmos.curve_3d(
            &curve.curve,
            (0..=400).map(|i| (i as f32 / 400.) * curve.curve.domain().end()),
            color,
        );
    }
}

#[instrument(skip_all)]
fn on_spawn_hint(
    e: On<SpawnHint>,
    q_curve_marker: Query<(Entity, &super::Marker, &mut CurveMarker)>,
    mut commands: Commands,
    mut animation_clips: ResMut<Assets<AnimationClip>>,
    mut animation_graphs: ResMut<Assets<AnimationGraph>>,
    mut target_resource: ResMut<TargetResource>,
    gameplay_settings: Res<GameplaySettings>,
    asset_server: ResMut<AssetServer>,
    time: Res<Time<Virtual>>,
    beat_map: If<Res<BeatMapResource>>,
) {
    let now = std::time::Instant::now();
    let Ok((entity, marker, curve_marker)) = q_curve_marker.get(e.event_target()) else {
        return;
    };

    let preempt = marker.spawn_time - marker.preempt;
    // show curve

    let mesh_curve = curve_marker.curve.clone().reparametrize(
        Interval::new(
            0.,
            (curve_marker.curve.domain().end() / curve_marker.slides as f32),
        )
        .unwrap(),
        |f| f,
    );
    let mesh = create_curve_mesh(mesh_curve, gameplay_settings.target_scale * 1.5);
    let base_color: Oklaba = target_resource.color().into();
    let revealed_color = base_color.lighter(0.3).with_alpha(0.);
    let hint_color: ColorCurve<Oklaba> = ColorCurve::new([base_color, revealed_color]).unwrap();
    let hint = commands
        .spawn_scene(bsn! {
            Name("Curve Path")
            Mesh3d(asset_value(mesh))
            DespawnOnExit::<AppState>(AppState::InGame)
            MeshMaterial3d<CurveMarkerMaterial>(asset_value(CurveMarkerMaterial {
                before_color: base_color.into(),
                after_color: hint_color.sample_clamped((curve_marker.slides as f32).recip()).into(),
                t: 0.0,
                slides: curve_marker.slides as u32,
                color: hint_color,
                elapsed_time: Timer::from_seconds(curve_marker.duration, TimerMode::Once)
            }))

            // MeshMaterial3d<StandardMaterial>(asset_value(StandardMaterial::from_color(LIGHT_BLUE)))
        })
        .id();

    // INFO: Spawns curve
    let mut clip = AnimationClip::default();
    let curve = AnimatableCurve::new(
        animated_field!(Transform::translation),
        curve_marker.curve.clone(),
    );

    let anim_id = bevy::animation::AnimationTargetId(Uuid::from_u128(entity.index_u32() as u128));
    clip.add_curve_to_target(anim_id, curve);
    clip.set_duration(curve_marker.duration);

    let segment_duration = curve_marker.duration / curve_marker.slides as f32;

    // INFO: Add slider events

    // SliderHead
    clip.add_event_to_target(anim_id, 0.0, SliderHead(entity));

    // SliderRepeat
    for slide in 1..curve_marker.slides {
        clip.add_event_to_target(
            anim_id,
            segment_duration * slide as f32,
            SliderRepeat(entity),
        );
    }

    // SliderTail
    clip.add_event_to_target(anim_id, clip.duration(), SliderTail(entity));

    // SliderTick

    let tick_interval = clip.duration() / curve_marker.num_ticks;

    let mut total = 0;
    {
        let mut t = tick_interval;
        while t < clip.duration() {
            total += 1;
            clip.add_event_to_target(anim_id, t, SliderTick(entity));

            t += tick_interval;
        }
    }

    total += 2 + (curve_marker.slides as u32 - 1);

    let (animation_graph, animation_node_index) =
        AnimationGraph::from_clip(animation_clips.add(clip));

    let mut player = AnimationPlayer::default();

    let anim_duration = Duration::from_secs_f32(curve_marker.duration);
    let end_time = time.elapsed() + preempt + anim_duration;
    // total ticks
    let mut slider = commands
        .entity(entity)
        .apply_scene(bsn! {
            @{target_resource.target_scene(base_color.into())}
            Transform {
                translation: {curve_marker.curve.sample_unchecked(0.)}
            }
            FadeIn({Timer::new(preempt, TimerMode::Once)})
            Lifetime::duration(preempt + Duration::from_millis(400))
            Target::Marker
            player
            AnimationGraphHandle(asset_value(animation_graph))
            DespawnOnExit::<AppState>(AppState::InGame)
        })
        .observe(
            move |e: On<SpawnTarget>,
                  mut q_player: Query<&mut AnimationPlayer>,
                  mut commands: Commands,
                  time: Res<Time<Virtual>>| {
                commands.entity(hint).insert(AnimateCurveMarker);
                commands
                    .entity(e.event_target())
                    .insert(Target::Marker)
                    .insert(Active)
                    // .insert(Lifetime::duration(anim_duration))
                    .insert(SliderScorer { total, hits: 0 });

                if let Ok(mut p) = q_player.get_mut(e.event_target()) {
                    p.start(animation_node_index);
                }

                commands.entity(e.observer()).despawn();
            },
        )
        .observe(
            move |e: On<TargetHit>,
                  mut commands: Commands,
                  sound_settings: Res<SoundSettings>,
                  mut score: ResMut<Score>,
                  lifetime: Query<&Lifetime>| {
                debug_span!("Curve Target Hit").in_scope(|| {
                    debug!(target = ?e.0);
                    if let Ok(lifetime) = lifetime.get(e.event_target()) {
                        match lifetime.judge_hit(score.overall_difficulty) {
                            50.. => {
                                // Valid hit
                            }
                            info => {
                                score.score_hit(0);
                                // TODO: Indicate miss
                                commands.entity(hint).despawn();
                                return;
                            }
                        }
                    }

                    commands.entity(e.event_target()).remove::<Lifetime>();
                    commands.entity(e.event_target()).trigger(SpawnTarget);

                    // span.in_scope(|| {
                    //     commands.spawn_scene(crate::effects::hit_sound(sound_settings.effects_volume));
                    // });

                    commands.entity(e.observer()).despawn();
                });
            },
        )
        .observe(
            move |mut e: On<LifetimeEvent>, mut commands: Commands, mut score: ResMut<Score>| {
                debug_span!("curve_lifetime").in_scope(|| {
                    score.score_hit(0);
                    commands.entity(hint).despawn();
                });
            },
        )
        .observe(move |e: On<RemoveCurve>, mut commands: Commands| {
            commands.entity(hint).despawn();
        })
        .id();

    commands
        .entity(slider)
        .insert((anim_id, AnimatedBy(slider)));

    commands.entity(slider).insert(ChildOf(hint));
    debug!(
        "spawn curve {slider:?} in {:?}",
        std::time::Instant::now().duration_since(now)
    );
}

#[derive(Debug)]
struct Segment {
    position: Vec3,
    normal: Vec3,
}

/// Takes curve and generates a position and derivative at some number of sample points
fn generate_curve_info(curve: impl Curve<Vec3> + Clone) -> Vec<Segment> {
    let start = curve.domain().start();
    let domain = curve.domain();

    // Curve parameter
    let mut t = start;

    let step_size = curve.domain().length() / 200.;

    let mut segements: Vec<Segment> = Vec::with_capacity(256);

    // Iterate over curve domain
    while domain.contains(t + step_size) {
        // Compute tangent at each point

        // SAFETY: t is always in the domain
        let sample = curve.sample_unchecked(t);
        let next_sample = curve.sample_unchecked(t + step_size);

        // Approximate tangent
        let tangent = next_sample - sample;

        // Get normalized orthogonal vector
        let v = tangent.rotate_z(f32::consts::FRAC_PI_2).normalize();

        segements.push(Segment {
            position: sample,
            normal: tangent.normalize(),
        });

        // Advance by stepsize
        t += step_size;
    }

    segements
}
mod math_helpers {
    use std::f32::consts::TAU;

    use bevy::{math::Affine3A, prelude::*};

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Vertex {
        pub position: Vec3,
        pub normal: Vec3,
    }
    pub fn yz_circle(i: f32, r: f32) -> Vertex {
        let pos = vec3(0., f32::sin(i) * r, f32::cos(i) * r);
        Vertex {
            position: pos,
            // Normal is position because we are at the origin
            normal: pos,
        }
    }

    pub fn circle(i: f32, t: Mat3A, r: f32) -> Vertex {
        let circ = t * yz_circle(i * TAU, r).position;
        Vertex {
            position: circ,
            normal: circ,
        }
    }

    pub fn sample_circle(n: usize, t: Mat3A, r: f32) -> Vec<Vertex> {
        (0..n)
            .map(|i| circle(i as f32 / n as f32, t, r))
            .collect::<Vec<_>>()
    }

    mod test {
        use super::*;
        use std::f32::consts::*;

        fn is_close(a: Vec3, b: Vec3, tol: f32) -> bool {
            dbg!((dbg!(a) - dbg!(b)).abs().length() < tol)
        }

        #[test]
        fn circle_test() {
            assert!(is_close(yz_circle(0., 1.).position, vec3(0., 0., 1.), 0.01));
            assert!(is_close(
                yz_circle(PI, 1.).position,
                vec3(0., 0., -1.),
                0.01
            ));

            assert!(is_close(
                yz_circle(FRAC_PI_2, 1.).position,
                vec3(0., f32::sin(FRAC_PI_2), f32::cos(FRAC_PI_2)),
                0.06
            ));
        }
    }
}

macro_rules! debug_mesh {
    ($edge:expr, $mesh:expr) => {
        debug!("{} Primary: {:?}", line!(), $mesh.edge($edge));
        debug!("Twin: {:?}", $mesh.edge($edge).twin(&$mesh));
    };
}

fn create_curve_mesh(curve: impl Curve<Vec3> + Clone, radius: f32) -> Mesh {
    let now = std::time::Instant::now();
    let resolution = 32;

    let segments = generate_curve_info(curve);

    let vertex_count = resolution * segments.len();
    let segment_count = segments.len();
    // 0..resolution are ring 0

    // Should be fine
    let caps = [
        segments.first().expect("Curve has zero segments"),
        segments.last().expect("Curve has zero segments"),
    ];
    let cap_vertices = [
        math_helpers::Vertex {
            position: caps[0].position,
            normal: -caps[0].normal.normalize(),
        },
        math_helpers::Vertex {
            position: caps[1].position,
            normal: caps[1].normal.normalize(),
        },
    ];

    let vertices = segments
        .into_iter()
        .flat_map(|segment: Segment| {
            // Transform to apply to ring at the segment

            let normal = segment.normal.to_vec3a();
            let y = normal.cross(Vec3A::Z);
            let transform = mat3a(normal, y, Vec3A::Z).inverse();
            let mut circ = sample_circle(resolution, transform, radius);
            circ.iter_mut().for_each(|v| v.position += segment.position);
            circ
        })
        .chain(cap_vertices)
        .collect::<Vec<_>>();

    let diffs: Vec<_> = vertices
        .array_windows::<2>()
        .map(|[a, b]| a.normal.angle_between(b.normal))
        .collect();

    // Two vertices for end caps
    assert!(vertices.len() - 2 == vertex_count);

    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vertices
            .iter()
            .map(|v| v.position.to_array())
            .collect::<Vec<_>>(),
    )
    // Assign a UV coordinate to each vertex.
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        (0..vertex_count)
            .into_iter()
            .map(|i| {
                [
                    ((i % resolution) as f32 / resolution as f32),
                    (segment_count as f32 - (i / resolution) as f32) / segment_count as f32,
                ]
            })
            .chain(
                // bottom, top
                [[0.0, 1.], [0.0, 0.0]],
            )
            .collect::<Vec<_>>(),
    )
    // Assign normals (everything points outwards)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vertices.into_iter().map(|v| v.normal).collect::<Vec<_>>(),
    )
    // After defining all the vertices and their attributes, build each triangle using the
    // indices of the vertices that make it up in a counter-clockwise order.
    .with_inserted_indices(Indices::U32(
        // Iterate all but last row
        // each vertex gets 2 faces
        (0..vertex_count - resolution)
            .flat_map(|i| {
                // INFO: Wrap shape with faces
                let ring_base = (i / resolution) * resolution;
                let next_ring_base = ring_base + resolution;
                let local_index = |i| i % resolution;

                [
                    ring_base + local_index(i),
                    ring_base + local_index(i + 1),
                    next_ring_base + local_index(i),
                    next_ring_base + local_index(i),
                    ring_base + local_index(i + 1),
                    next_ring_base + local_index(i + 1),
                ]
            })
            .chain(
                // Bottom and top caps
                (0..=1).flat_map(|b| {
                    // 0 -> bottom
                    // 1 -> top
                    let base = b * (vertex_count - resolution);
                    let cap_vertex_index = vertex_count + b;

                    // walk edge and make triangles which connect to the cap vertex
                    (0..resolution).flat_map(move |i| {
                        let local_index = |i| i % resolution;
                        [
                            base + local_index(i + (1 - b)),
                            base + local_index(i + b),
                            cap_vertex_index,
                        ]
                    })
                }),
            )
            .map(|val| val as u32)
            .collect::<Vec<u32>>(),
    ));
    trace!(
        "Generated mesh in {:?}",
        std::time::Instant::now().duration_since(now)
    );
    mesh
}
