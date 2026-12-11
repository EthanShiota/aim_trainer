use bevy::{
    feathers::{theme::ThemeTextColor, tokens},
    prelude::*,
};
use ui::{ResourceDisplay, ResourceDisplayPlugin, spacing};

use crate::{scoreing::Score, state::AppState};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ResourceDisplayPlugin::new(score))
            .add_systems(OnEnter(AppState::InGame), setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Node {
            display: Display::Flex,
            flex_direction: FlexDirection::Row
            align_self: AlignSelf::Start,
            justify_content: JustifyContent::Start,
            padding: spacing::MD,
            width: vw(100.),
        }
        Children [
            ResourceDisplay<Score>()
            Text("hello")
            TextFont {
                font_size: px(44.),
            }
            ThemeTextColor(tokens::TEXT_MAIN)
        ]
        DespawnOnExit::<AppState>(AppState::InGame)
    });
}

fn score(s: &Score) -> String {
    let points = s.points;
    let acc = s.hit_counts.accuracy() * 100.;
    format!("{acc:.1}% {points}")
}
