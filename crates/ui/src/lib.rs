use bevy::{
    feathers::{FeathersPlugins, theme::ThemeBackgroundColor, tokens},
    input::common_conditions::input_just_pressed,
    input_focus::InputFocus,
    prelude::*,
    text::EditableText,
};

pub struct UiPlugin;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            settings_item_submit.run_if(input_just_pressed(KeyCode::Enter)),
        )
        .add_plugins(components::ValueSliderPlugin)
        .add_plugins(components::ThemePlugin)
        .add_plugins(FeathersPlugins);
    }
}

pub fn spawn_widget_gallery(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        Node {
            width: percent(100.),
            height: percent(100.),
            display: Display::Flex
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [
            @card(true)
            Children [
                @button("hello!")
            ]
            --
            @card(false)
            ValueSlider::<f64>(12.)
            ValueSliderSoftLimit::<f64>::new((1.)..=12.)
            base::Background(tokens::MENU_BG)
            --
            @card(false)
            Children [
                Text("hello")
                --
                ValueSlider::<f64>(22.)
            ]
            --
        ]
    });
}

fn settings_item_submit(mut focus: ResMut<InputFocus>, settings_item: Query<&EditableText>) {
    if let Some(focus_ent) = focus.get()
        && settings_item.contains(focus_ent)
    {
        focus.clear();
    }
}

mod components;
pub use components::*;
