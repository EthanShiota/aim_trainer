use std::{
    ops::{AddAssign, Div, RangeInclusive, Sub},
    str::FromStr,
};

use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    feathers::tokens,
    input::mouse::AccumulatedMouseMotion,
    input_focus::{FocusLost, InputFocus},
    picking::cursor::EntityCursor,
    prelude::*,
    text::{EditableText, TextCursorStyle, TextEditChange},
    ui_widgets::TextInput,
    window::CursorOptions,
};

use crate::{base, hover};

pub(crate) struct ValueSliderPlugin;
impl Plugin for ValueSliderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, drag::<f64>);
    }
}

#[derive(Component, Clone, Default)]
pub struct ValueSliderSoftLimit<T>(Option<RangeInclusive<T>>);

impl<T> ValueSliderSoftLimit<T> {
    pub fn new(t: RangeInclusive<T>) -> Self {
        Self(Some(t))
    }
}

#[derive(Component, Clone, Copy)]
struct ValueSliderDrag;

#[derive(Component, Default, Clone)]
#[component(on_add)]
pub struct ValueSlider<T>(pub T)
where
    T: Default + Clone + ToString + FromStr + Send + Sync;

impl<T> ValueSlider<T>
where
    T: Default + Clone + ToString + FromStr + Send + Sync + 'static,
{
    fn on_add(mut world: DeferredWorld, ctx: HookContext) {
        let inital_value = world
            .get::<ValueSlider<T>>(ctx.entity)
            .unwrap()
            .0
            .to_string();
        world.commands().entity(ctx.entity).apply_scene(bsn! {
            Node {
                width: px(150.),
                height: em(1.2),
                box_sizing: BoxSizing::ContentBox,
                border_radius: px(5.),
                padding: UiRect::vertical(em(0.25)),
                border: px(2),
                justify_content: JustifyContent::Center,
                align_content: AlignContent::Center,
            }
            TextLayout {
                justify: Justify::Center,
            }
            base::Border(tokens::MENU_BORDER)
            hover::Border(tokens::FOCUS_RING)
            base::Background(tokens::MENUITEM_BG)
            hover::Background(tokens::MENUITEM_BG_HOVER)
            base::Text(tokens::TEXT_MAIN)
            EditableText::new(inital_value)
            TextInput

            TextCursorStyle {
                unfocused_selection_color: Color::NONE,
            }
            EntityCursor::System(bevy::window::SystemCursorIcon::EwResize)
            on(validate::<T>)
            on(on_click)
            on(on_focus_loss::<T>)
            on(on_drag_end::<T>)
            on(on_drag_start)
        });
    }
}

fn on_click(mut ev: On<PointerClick>, mut focus: ResMut<InputFocus>) {
    focus.set(ev.entity, bevy::input_focus::FocusCause::Pressed);
    ev.propagate(false);
}

fn validate<T>(e: On<TextEditChange>, mut q: Query<(&mut EditableText, &mut ValueSlider<T>)>)
where
    T: Default + Clone + ToString + FromStr + Send + Sync + 'static,
{
    if let Ok((text, mut slider)) = q.get_mut(e.event_target())
        && let Ok(val) = text.value().to_string().parse::<T>()
    {
        slider.0 = val;
    }
}

fn on_focus_loss<T>(e: On<FocusLost>, mut q: Query<(&mut EditableText, &mut ValueSlider<T>)>)
where
    T: Default + Clone + ToString + FromStr + Send + Sync + 'static,
{
    if let Ok((mut text, mut slider)) = q.get_mut(e.event_target()) {
        if let Ok(val) = text.value().to_string().parse::<T>() {
            slider.0 = val;
        } else {
            text.editor_mut().set_text(&slider.0.to_string());
        }
    }
}
fn on_drag_end<T>(
    ev: On<PointerDragEnd>,
    mut commands: Commands,
    mut q: Query<(&mut EditableText, &mut ValueSlider<T>)>,
    mut window: Query<(&mut CursorOptions, &Window)>,
    mut focus: ResMut<InputFocus>,
) where
    T: Default + Clone + ToString + FromStr + Send + Sync + 'static,
{
    commands.entity(ev.entity).remove::<ValueSliderDrag>();
    if Some(ev.entity) == focus.get() {
        focus.clear();
    }

    if let Ok((mut text, slider)) = q.get_mut(ev.event_target()) {
        text.editor_mut().set_text(&slider.0.to_string());
    }

    for (mut options, _) in window.iter_mut().filter(|(_, w)| w.focused) {
        options.visible = true;
        options.grab_mode = bevy::window::CursorGrabMode::None;
    }
}

fn on_drag_start(
    ev: On<PointerDragStart>,
    mut window: Query<(&mut CursorOptions, &Window)>,
    mut commands: Commands,
) {
    commands.entity(ev.entity).insert(ValueSliderDrag);
    for (mut options, _) in window.iter_mut().filter(|(_, w)| w.focused) {
        options.visible = false;
        options.grab_mode = bevy::window::CursorGrabMode::Locked;
    }
}

fn drag<T>(
    mut slider: Query<
        (
            &mut ValueSlider<T>,
            &mut EditableText,
            Option<&ValueSliderSoftLimit<T>>,
        ),
        With<ValueSliderDrag>,
    >,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<AccumulatedMouseMotion>,
) where
    T: Default
        + Clone
        + ToString
        + FromStr
        + Send
        + Sync
        + 'static
        + From<f64>
        + AddAssign
        + Sub
        + Div
        + Copy
        + PartialOrd,
{
    let modifier = keyboard.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let multiplier = if modifier { 0.1 } else { 1. };

    for (mut slider, mut edit, limit) in slider.iter_mut() {
        slider.0 += (mouse.delta.x as f64 * multiplier).into();
        if let Some(ValueSliderSoftLimit(Some(limit))) = limit {
            if !limit.contains(&slider.0) {
                let val = slider.0;
                slider.0 = match limit.clone().into_inner() {
                    (l, _u) if val < l => l,
                    (_l, u) if val > u => u,
                    _ => T::default(),
                };
            }
        }
        let text = slider.0.to_string();
        edit.editor_mut().set_text(&text);
    }
}
