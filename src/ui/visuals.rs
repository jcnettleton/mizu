use bevy::prelude::*;

use super::{
    BTN_ACTIVE_BG, BTN_BG, BTN_BORDER, BTN_HOVER_BORDER, PANEL_BORDER, ShaderPanel, TEXT_MUTED,
    TEXT_PRIMARY, UiAction, UiLabel, spawn_pill_button, spawn_stepper_row,
};
use crate::{pixelation::Pixelation, sim::RenderMode};

#[derive(Component)]
pub(super) struct RenderSettings(pub RenderMode);

pub(super) fn spawn_panel(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    current_mode: RenderMode,
) {
    parent
        .spawn((
            Node {
                display: Display::None,
                width: Val::Px(548.0),
                padding: UiRect::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BorderColor::all(PANEL_BORDER),
            BackgroundColor(Color::srgba(0.06, 0.08, 0.13, 0.96)),
            Interaction::None,
            ShaderPanel,
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|header| {
                    spawn_heading(header, "RENDER MODE", font);
                    spawn_heading(header, "W to switch", font);
                });

            panel
                .spawn(Node {
                    column_gap: Val::Px(6.0),
                    padding: UiRect::all(Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                })
                .insert(BackgroundColor(Color::srgba(0.03, 0.05, 0.09, 0.85)))
                .with_children(|selector| {
                    for mode in RenderMode::ALL {
                        let selected = mode == current_mode;
                        selector
                            .spawn((
                                Button,
                                Node {
                                    flex_basis: Val::Px(0.0),
                                    flex_grow: 1.0,
                                    min_height: Val::Px(42.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BorderColor::all(if selected {
                                    BTN_HOVER_BORDER
                                } else {
                                    BTN_BORDER
                                }),
                                BackgroundColor(if selected { BTN_ACTIVE_BG } else { BTN_BG }),
                                UiAction::SelectRenderMode(mode),
                            ))
                            .with_children(|button| {
                                button.spawn((
                                    Text::new(mode.name()),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 18.0,
                                        ..default()
                                    },
                                    TextColor(TEXT_PRIMARY),
                                ));
                            });
                    }
                });

            panel
                .spawn(Node {
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Start,
                    ..default()
                })
                .with_children(|settings| {
                    for mode in RenderMode::ALL {
                        let display = if mode == current_mode {
                            Display::Flex
                        } else {
                            Display::None
                        };
                        settings
                            .spawn(settings_card(display, 1.0))
                            .insert(RenderSettings(mode))
                            .with_children(|card| match mode {
                                RenderMode::Water => spawn_water_settings(card, font),
                                RenderMode::Particles => spawn_particle_settings(card, font),
                            });
                    }
                    settings
                        .spawn(settings_card(Display::Flex, 1.2))
                        .with_children(|card| spawn_shared_settings(card, font));
                });

            panel
                .spawn(Node {
                    justify_content: JustifyContent::End,
                    ..default()
                })
                .with_children(|footer| {
                    spawn_pill_button(
                        footer,
                        "Reset All Defaults",
                        font.clone(),
                        UiAction::ResetVisuals,
                        None,
                        10.0,
                    );
                });
        });
}

fn settings_card(display: Display, flex_grow: f32) -> (Node, BorderColor, BackgroundColor) {
    (
        Node {
            display,
            flex_basis: Val::Px(0.0),
            flex_grow,
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        },
        BorderColor::all(PANEL_BORDER),
        BackgroundColor(Color::srgba(0.09, 0.12, 0.20, 0.75)),
    )
}

fn spawn_heading(parent: &mut ChildSpawnerCommands, title: &str, font: &Handle<Font>) {
    parent.spawn((
        Text::new(title),
        TextFont {
            font: font.clone(),
            font_size: 13.0,
            ..default()
        },
        TextColor(TEXT_MUTED),
    ));
}

fn spawn_water_settings(card: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    use UiAction::*;

    spawn_heading(card, "WATER SHADER", font);
    spawn_stepper_row(
        card,
        "Palette",
        "Ocean",
        font.clone(),
        PalettePrev,
        PaletteNext,
        UiLabel::Palette,
        "<",
        ">",
    );
    spawn_stepper_row(
        card,
        "Threshold",
        "0.15",
        font.clone(),
        ThresholdDown,
        ThresholdUp,
        UiLabel::Threshold,
        "-",
        "+",
    );
    spawn_stepper_row(
        card,
        "Foam Rim",
        "0.05",
        font.clone(),
        FoamDown,
        FoamUp,
        UiLabel::Foam,
        "-",
        "+",
    );
    spawn_stepper_row(
        card,
        "Shimmer",
        "1.00",
        font.clone(),
        ShimmerDown,
        ShimmerUp,
        UiLabel::Shimmer,
        "-",
        "+",
    );
}

fn spawn_particle_settings(card: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    use UiAction::*;

    spawn_heading(card, "PARTICLE COLORS", font);
    spawn_stepper_row(
        card,
        "Gradient",
        "Speed",
        font.clone(),
        GradientPrev,
        GradientNext,
        UiLabel::Gradient,
        "<",
        ">",
    );
    spawn_stepper_row(
        card,
        "Colors",
        "Rainbow",
        font.clone(),
        RampPrev,
        RampNext,
        UiLabel::Ramp,
        "<",
        ">",
    );
    spawn_pill_button(
        card,
        "Invert Gradient: OFF",
        font.clone(),
        ToggleGradientReverse,
        Some(UiLabel::GradientReverse),
        8.0,
    );
}

fn spawn_shared_settings(card: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    use UiAction::*;

    spawn_heading(card, "SHARED SETTINGS", font);
    spawn_stepper_row(
        card,
        "Particle Size",
        "4.0",
        font.clone(),
        SizeDown,
        SizeUp,
        UiLabel::Size,
        "-",
        "+",
    );
    spawn_stepper_row(
        card,
        "Gravity Strength",
        "520",
        font.clone(),
        GravityStrengthDown,
        GravityStrengthUp,
        UiLabel::GravityStrength,
        "-",
        "+",
    );
    spawn_stepper_row(
        card,
        "Gravity Direction",
        "S",
        font.clone(),
        GravityDirPrev,
        GravityDirNext,
        UiLabel::GravityDir,
        "<",
        ">",
    );
    spawn_stepper_row(
        card,
        "Motion",
        "Fluid",
        font.clone(),
        MotionPrev,
        MotionNext,
        UiLabel::Motion,
        "<",
        ">",
    );
    spawn_stepper_row(
        card,
        "Shape",
        "Rectangle",
        font.clone(),
        ContainerPrev,
        ContainerNext,
        UiLabel::Container,
        "<",
        ">",
    );
    spawn_pill_button(
        card,
        "Pixelation: OFF",
        font.clone(),
        TogglePixelation,
        Some(UiLabel::Pixelation),
        8.0,
    );
    spawn_stepper_row(
        card,
        "Pixel Size",
        &format!("{} px", Pixelation::default().block_size),
        font.clone(),
        PixelSizeDown,
        PixelSizeUp,
        UiLabel::PixelSize,
        "-",
        "+",
    );
}
