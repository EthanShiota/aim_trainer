mod display_in_state;
mod hud;
mod layout;
mod value_slider;

pub use display_in_state::{DisplayInState, apply_display_in_state};
pub use hud::{ResourceDisplay, ResourceDisplayPlugin};
pub use layout::*;
pub(crate) use value_slider::ValueSliderPlugin;
pub use value_slider::{ValueSlider, ValueSliderSoftLimit};

pub mod spacing {
    #![allow(unused)]

    pub const fn space(scale: f32) -> Val {
        bevy::ui::Val::Rem(0.25 * scale)
    }
    use bevy::ui::Val;
    pub const XS: Val = space(1.);
    pub const SM: Val = space(2.);
    pub const MD: Val = space(3.);
    pub const LG: Val = space(4.);
    pub const XL: Val = space(6.);
    pub const XXL: Val = space(8.);
    pub const XXXL: Val = space(12.);
    pub const XXXXL: Val = space(16.);
}

pub use spacing::*;

use bevy::{
    feathers::{
        theme::{ThemeBackgroundColor, ThemeBorderColor, ThemeTextColor, ThemeToken},
        tokens,
    },
    picking::hover::Hovered,
    prelude::*,
    ui::{Pressed, Selected},
    ui_widgets::{ActivateOnPress, Button},
};

pub fn card(border: bool) -> impl Scene {
    bsn! {
        Node {
            padding: spacing::SM,
            border: {if border {px(2.)} else {space(0.)}},
            border_radius: BorderRadius::all(px(10.))
        }
    }
}

pub fn button(text: &'static str) -> impl Scene {
    bsn! {
        hover::Background(tokens::BUTTON_PRIMARY_BG_HOVER)
        pressed::Background(tokens::BUTTON_PRIMARY_BG_PRESSED)
        base::Background(tokens::BUTTON_PRIMARY_BG)
        Hovered
        Button
        ActivateOnPress
        Node {
            padding: spacing::SM,
            border: px(2.),
            align_items: AlignItems::Center,
            justify_items: JustifyItems::Center,
            width: space(32.),
            height: space(8.)
        }
        Children [
            ThemeTextColor(tokens::BUTTON_TEXT)
            Text(text)
        ]
    }
}

pub struct ThemePlugin;
impl Plugin for ThemePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (
                    update::<ThemeBackgroundColor, base::Background, hover::Background, Hovered>,
                    update_has::<ThemeBackgroundColor, selected::Background, Selected>,
                    update_has::<ThemeBackgroundColor, pressed::Background, Pressed>,
                )
                    .chain(),
                (
                    update::<ThemeTextColor, base::Text, hover::Text, Hovered>,
                    update_has::<ThemeTextColor, selected::Text, Selected>,
                    update_has::<ThemeTextColor, pressed::Text, Pressed>,
                )
                    .chain(),
                (
                    update::<ThemeBorderColor, base::Border, hover::Border, Hovered>,
                    update_has::<ThemeBorderColor, selected::Border, Selected>,
                    update_has::<ThemeBorderColor, pressed::Border, Pressed>,
                )
                    .chain(),
            ),
        );
    }
}

trait FromThemeToken {
    fn from_theme_token(token: ThemeToken) -> Self;
    fn to_theme_token(self) -> ThemeToken;
}

macro_rules! impl_from_theme_token {
    ($target:ident) => {
        impl FromThemeToken for $target {
            fn from_theme_token(token: ThemeToken) -> Self {
                Self(token)
            }

            fn to_theme_token(self) -> ThemeToken {
                self.0
            }
        }
    };
}

impl_from_theme_token! {ThemeBackgroundColor}
impl_from_theme_token! {ThemeBorderColor}
impl_from_theme_token! {ThemeTextColor}

trait ThemeState {
    fn state(&self) -> bool;
}

impl ThemeState for Hovered {
    fn state(&self) -> bool {
        self.0
    }
}

fn update<Target, OutStateTheme, InStateTheme, State>(
    q: Query<(Entity, &OutStateTheme, Option<&InStateTheme>, &State)>,
    mut commands: Commands,
) where
    InStateTheme: FromThemeToken + Component + Clone,
    OutStateTheme: FromThemeToken + Component + Clone,
    Target: Component + FromThemeToken,
    State: Component + ThemeState,
{
    for (entity, out_state, in_state, state) in q.iter() {
        if state.state()
            && let Some(in_state) = in_state
        {
            commands
                .entity(entity)
                .insert(Target::from_theme_token(in_state.clone().to_theme_token()));
        } else {
            commands
                .entity(entity)
                .insert(Target::from_theme_token(out_state.clone().to_theme_token()));
        }
    }
}

fn update_has<Target, InStateTheme, State>(
    q: Query<(Entity, &InStateTheme, Has<State>)>,
    mut commands: Commands,
) where
    InStateTheme: FromThemeToken + Component + Clone,
    Target: Component + FromThemeToken,
    State: Component,
{
    for (entity, in_state, state) in q.iter() {
        if state {
            commands
                .entity(entity)
                .insert(Target::from_theme_token(in_state.clone().to_theme_token()));
        }
    }
}

macro_rules! impl_theme_state {
    ($name:ident) => {
        pub mod $name {
            use crate::components::FromThemeToken;
            use bevy::{feathers::theme::ThemeToken, picking::hover::Hovered, prelude::*};
            #[derive(Component, FromTemplate, Clone)]
            #[require(Hovered)]
            pub struct Background(pub ThemeToken);
            #[derive(Component, FromTemplate, Clone)]
            #[require(Hovered)]
            pub struct Text(pub ThemeToken);
            #[derive(Component, FromTemplate, Clone)]
            #[require(Hovered)]
            pub struct Border(pub ThemeToken);

            impl_from_theme_token! {Background}
            impl_from_theme_token! {Text}
            impl_from_theme_token! {Border}
        }
    };
}

impl_theme_state! {hover}
impl_theme_state! {base}
impl_theme_state! {pressed}
impl_theme_state! {selected}
