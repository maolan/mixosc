use crate::message::Message;
use crate::parameters::OscValue;
use crate::state::StatusApp;
use maolan_widgets::horizontal_slider::horizontal_slider;
use maolan_widgets::iced::widget::{
    Space, button, canvas,
    canvas::{Geometry, Path, Text},
    column, container, image, pick_list, row, text,
};
use maolan_widgets::iced::{
    Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Theme, mouse,
};
use maolan_widgets::iced_aw::{Menu, MenuBar, menu::Item};

pub(crate) const MIXER_PANEL_HEIGHT: f32 = 340.0;
pub(crate) const STRIP_METER_HEIGHT: f32 = 260.0;
pub(crate) const FADER_SCALE_WIDTH: f32 = 22.0;
pub(crate) const FADER_SCALE_GAP: f32 = 3.0;
pub(crate) const FADER_SCALE_OUTER_PAD_Y: f32 = 7.0;

#[derive(Clone, Copy)]
pub(crate) struct FaderTicks;

impl FaderTicks {
    const VALUES: [f32; 13] = [
        -90.0, -80.0, -70.0, -60.0, -50.0, -40.0, -30.0, -20.0, -10.0, -5.0, 0.0, 5.0, 10.0,
    ];

    fn label(db: f32) -> String {
        if db == 0.0 {
            "0".to_owned()
        } else {
            format!("{db:+.0}")
        }
    }
}

impl<Message> canvas::Program<Message> for FaderTicks {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if bounds.width <= 0.0 || bounds.height <= 0.0 {
            return vec![];
        }

        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let effective_height = (bounds.height - FADER_SCALE_OUTER_PAD_Y * 2.0).max(1.0);
        let tick_x = FADER_SCALE_GAP;

        for (index, db) in Self::VALUES.iter().enumerate() {
            let normalized = index as f32 / (Self::VALUES.len() - 1) as f32;
            let y = effective_height * (1.0 - normalized);
            let label_y = (y - 4.0).clamp(0.0, (effective_height - 10.0).max(0.0));
            frame.fill(
                &Path::rectangle(
                    Point::new(tick_x, FADER_SCALE_OUTER_PAD_Y + label_y + 4.0),
                    maolan_widgets::iced::Size::new(4.0, 1.0),
                ),
                Color::from_rgba(0.62, 0.67, 0.77, 0.78),
            );
            frame.fill_text(Text {
                content: Self::label(*db),
                position: Point::new(tick_x + 6.0, FADER_SCALE_OUTER_PAD_Y + label_y),
                color: Color::from_rgba(0.9, 0.92, 0.96, 0.9),
                size: 8.0.into(),
                ..Default::default()
            });
        }

        vec![frame.into_geometry()]
    }
}

pub(crate) fn fader_ticks<'a, Message>(_height: f32) -> Element<'a, Message>
where
    Message: 'a,
{
    canvas(FaderTicks)
        .width(Length::Fixed(FADER_SCALE_GAP + FADER_SCALE_WIDTH))
        .height(Length::Fill)
        .into()
}

pub(crate) const INSERT_NAMES: [&str; 23] = [
    "OFF", "FX1L", "FX1R", "FX2L", "FX2R", "FX3L", "FX3R", "FX4L", "FX4R", "FX5L", "FX5R", "FX6L",
    "FX6R", "FX7L", "FX7R", "FX8L", "FX8R", "AUX1", "AUX2", "AUX3", "AUX4", "AUX5", "AUX6",
];

pub(crate) fn insert_selector<'a>(path: String, current: i32) -> Element<'a, Message> {
    let name = INSERT_NAMES.get(current as usize).copied().unwrap_or("OFF");
    pick_list(INSERT_NAMES, Some(name), move |selected| {
        let value = INSERT_NAMES
            .iter()
            .position(|name| *name == selected)
            .unwrap_or_default() as i32;
        Message::ParameterChanged(path.clone(), OscValue::Int(value))
    })
    .text_size(11)
    .into()
}

pub(crate) fn cycle_button(
    label: &'static str,
    path: String,
    current: i32,
    names: &[&'static str],
) -> Element<'static, Message> {
    let name = names.get(current as usize).copied().unwrap_or("?");
    let next = ((current + 1) % names.len() as i32).max(0);
    row![
        text(label)
            .size(11)
            .width(Length::Fixed(40.0))
            .color(Color::from_rgb8(0xC7, 0xC9, 0xD3)),
        button(text(name).size(11))
            .on_press(Message::ParameterChanged(path, OscValue::Int(next)))
            .padding([2, 6])
            .style(|_theme: &Theme, _status: button::Status| button::Style {
                background: Some(Background::Color(Color::from_rgb8(0x2A, 0x2D, 0x33))),
                text_color: Color::from_rgb8(0xC7, 0xC9, 0xD3),
                border: Border {
                    color: Color::from_rgb8(0x4A, 0x4D, 0x52),
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }),
    ]
    .spacing(4)
    .align_y(maolan_widgets::iced::Alignment::Center)
    .into()
}

pub(crate) fn tap_type_selector<'a>(bus: u8, path: String, current: i32) -> Element<'a, Message> {
    const TAP_LABELS: [&str; 6] = ["IN/LC", "<-EQ", "EQ->", "PRE", "POST", "GRP"];
    let label = TAP_LABELS.get(current as usize).unwrap_or(&"POST");
    let next = (current + 1) % 6;
    row![
        text(format!("{bus:02}/{:02}", bus + 1))
            .size(11)
            .width(Length::Fixed(36.0))
            .color(Color::from_rgb8(0xC7, 0xC9, 0xD3)),
        button(text(*label).size(11))
            .on_press(Message::ParameterChanged(path, OscValue::Int(next)))
            .padding([2, 6])
            .style(
                move |_theme: &Theme, _status: button::Status| button::Style {
                    background: Some(Background::Color(Color::from_rgb8(0x2A, 0x2D, 0x33))),
                    text_color: Color::from_rgb8(0xC7, 0xC9, 0xD3),
                    border: Border {
                        color: Color::from_rgb8(0x4A, 0x4D, 0x52),
                        width: 1.0,
                        radius: 0.0.into(),
                    },
                    ..Default::default()
                }
            ),
    ]
    .spacing(4)
    .align_y(maolan_widgets::iced::Alignment::Center)
    .into()
}

pub(crate) fn param_float(app: &StatusApp, path: &str) -> f32 {
    match app.parameter_values.get(path) {
        Some(OscValue::Float(v)) => *v,
        Some(OscValue::Int(v)) => *v as f32,
        _ => 0.0,
    }
}

pub(crate) fn param_bool(app: &StatusApp, path: &str) -> bool {
    match app.parameter_values.get(path) {
        Some(OscValue::Bool(v)) => *v,
        Some(OscValue::Int(v)) => *v != 0,
        Some(OscValue::Float(v)) => *v != 0.0,
        _ => false,
    }
}

pub(crate) fn param_int(app: &StatusApp, path: &str) -> i32 {
    match app.parameter_values.get(path) {
        Some(OscValue::Int(v)) => *v,
        Some(OscValue::Float(v)) => *v as i32,
        _ => 0,
    }
}

pub(crate) fn param_slider_labeled<'a>(
    label: &'a str,
    path: String,
    value: f32,
    format_fn: fn(f32) -> String,
) -> Element<'a, Message> {
    param_slider_labeled_step(label, path, value, 0.01, format_fn)
}

pub(crate) fn param_slider_labeled_step<'a>(
    label: &'a str,
    path: String,
    value: f32,
    step: f32,
    format_fn: fn(f32) -> String,
) -> Element<'a, Message> {
    column![
        row![
            text(label)
                .size(11)
                .color(Color::from_rgb8(0xC7, 0xC9, 0xD3)),
            text(format_fn(value))
                .size(11)
                .color(Color::from_rgb8(0xA9, 0xAC, 0xB3)),
        ]
        .spacing(6)
        .align_y(maolan_widgets::iced::Alignment::Center),
        horizontal_slider(0.0..=1.0, value, move |next| {
            Message::ParameterChanged(path.clone(), OscValue::Float(next))
        })
        .fill_from_start()
        .step(step)
        .width(Length::Fixed(140.0))
        .height(Length::Fixed(16.0)),
    ]
    .spacing(2)
    .into()
}

pub(crate) fn enum_selector(
    path: String,
    current: i32,
    names: Vec<String>,
) -> Element<'static, Message> {
    let selected = names.get(current as usize).cloned();
    let options = names.clone();
    pick_list(options, selected, move |selected| {
        let value = names.iter().position(|name| name == &selected).unwrap_or(0) as i32;
        Message::ParameterChanged(path.clone(), OscValue::Int(value))
    })
    .width(Length::Shrink)
    .into()
}

pub(crate) fn param_toggle<'a>(label: &'a str, path: String, active: bool) -> Element<'a, Message> {
    let color = if active {
        Color::from_rgb8(0x7D, 0xD3, 0xA7)
    } else {
        Color::from_rgb8(0xF0, 0x7C, 0x82)
    };
    button(text(label).size(12))
        .on_press(Message::ParameterChanged(
            path.clone(),
            OscValue::Bool(!active),
        ))
        .style(move |_theme: &Theme, _status: button::Status| toggle_button_style(active, color))
        .into()
}

pub(crate) fn toggle_button_style(active: bool, color: Color) -> button::Style {
    if active {
        button::Style {
            background: Some(Background::Color(color)),
            text_color: Color::from_rgb8(0x14, 0x18, 0x20),
            border: Border {
                radius: 4.0.into(),
                width: 1.0,
                color,
            },
            ..Default::default()
        }
    } else {
        button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: color,
            border: Border {
                radius: 4.0.into(),
                width: 1.0,
                color,
            },
            ..Default::default()
        }
    }
}

fn color_swatch(color: Color) -> Element<'static, Message> {
    container(
        Space::new()
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(16.0)),
    )
    .style(move |_theme: &Theme| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::from_rgb8(0x6A, 0x6A, 0x6C),
            width: 1.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    })
    .into()
}

pub(crate) fn color_selector(path: String, current: u8) -> Element<'static, Message> {
    let colors = [
        Color::from_rgb8(0x3B, 0x42, 0x52),
        Color::from_rgb8(0xFF, 0x45, 0x45),
        Color::from_rgb8(0x32, 0xCD, 0x32),
        Color::from_rgb8(0xFF, 0xD7, 0x00),
        Color::from_rgb8(0x41, 0x69, 0xE1),
        Color::from_rgb8(0xFF, 0x00, 0xFF),
        Color::from_rgb8(0x00, 0xFF, 0xFF),
        Color::from_rgb8(0xFF, 0xFF, 0xFF),
        Color::from_rgb8(0x3B, 0x42, 0x52),
        Color::from_rgb8(0xCC, 0x33, 0x33),
        Color::from_rgb8(0x28, 0xA4, 0x28),
        Color::from_rgb8(0xCC, 0xAC, 0x00),
        Color::from_rgb8(0x33, 0x55, 0xB4),
        Color::from_rgb8(0xCC, 0x00, 0xCC),
        Color::from_rgb8(0x00, 0xCC, 0xCC),
        Color::from_rgb8(0xDD, 0xDD, 0xDD),
    ];
    let selected = colors.get(current as usize).copied().unwrap_or(colors[0]);
    let items = colors
        .into_iter()
        .enumerate()
        .map(|(value, color)| {
            Item::new(
                button(color_swatch(color))
                    .on_press(Message::ParameterChanged(
                        path.clone(),
                        OscValue::Int(value as i32),
                    ))
                    .padding(2),
            )
        })
        .collect();

    MenuBar::new(vec![Item::with_menu(
        button(color_swatch(selected)).padding(2),
        Menu::new(items).width(Length::Shrink),
    )])
    .into()
}

fn x32_icon(current: i32) -> image::Handle {
    static ICONS: &[&[u8]] = &[
        include_bytes!("../../assets/icons/01.png"),
        include_bytes!("../../assets/icons/02.png"),
        include_bytes!("../../assets/icons/03.png"),
        include_bytes!("../../assets/icons/04.png"),
        include_bytes!("../../assets/icons/05.png"),
        include_bytes!("../../assets/icons/06.png"),
        include_bytes!("../../assets/icons/07.png"),
        include_bytes!("../../assets/icons/08.png"),
        include_bytes!("../../assets/icons/09.png"),
        include_bytes!("../../assets/icons/10.png"),
        include_bytes!("../../assets/icons/11.png"),
        include_bytes!("../../assets/icons/12.png"),
        include_bytes!("../../assets/icons/13.png"),
        include_bytes!("../../assets/icons/14.png"),
        include_bytes!("../../assets/icons/15.png"),
        include_bytes!("../../assets/icons/16.png"),
        include_bytes!("../../assets/icons/17.png"),
        include_bytes!("../../assets/icons/18.png"),
        include_bytes!("../../assets/icons/19.png"),
        include_bytes!("../../assets/icons/20.png"),
        include_bytes!("../../assets/icons/21.png"),
        include_bytes!("../../assets/icons/22.png"),
        include_bytes!("../../assets/icons/23.png"),
        include_bytes!("../../assets/icons/24.png"),
        include_bytes!("../../assets/icons/25.png"),
        include_bytes!("../../assets/icons/26.png"),
        include_bytes!("../../assets/icons/27.png"),
        include_bytes!("../../assets/icons/28.png"),
        include_bytes!("../../assets/icons/29.png"),
        include_bytes!("../../assets/icons/30.png"),
        include_bytes!("../../assets/icons/31.png"),
        include_bytes!("../../assets/icons/32.png"),
        include_bytes!("../../assets/icons/33.png"),
        include_bytes!("../../assets/icons/34.png"),
        include_bytes!("../../assets/icons/35.png"),
        include_bytes!("../../assets/icons/36.png"),
        include_bytes!("../../assets/icons/37.png"),
        include_bytes!("../../assets/icons/38.png"),
        include_bytes!("../../assets/icons/39.png"),
        include_bytes!("../../assets/icons/40.png"),
        include_bytes!("../../assets/icons/41.png"),
        include_bytes!("../../assets/icons/42.png"),
        include_bytes!("../../assets/icons/43.png"),
        include_bytes!("../../assets/icons/44.png"),
        include_bytes!("../../assets/icons/45.png"),
        include_bytes!("../../assets/icons/46.png"),
        include_bytes!("../../assets/icons/47.png"),
        include_bytes!("../../assets/icons/48.png"),
        include_bytes!("../../assets/icons/49.png"),
        include_bytes!("../../assets/icons/50.png"),
        include_bytes!("../../assets/icons/51.png"),
        include_bytes!("../../assets/icons/52.png"),
        include_bytes!("../../assets/icons/53.png"),
        include_bytes!("../../assets/icons/54.png"),
        include_bytes!("../../assets/icons/55.png"),
        include_bytes!("../../assets/icons/56.png"),
        include_bytes!("../../assets/icons/57.png"),
        include_bytes!("../../assets/icons/58.png"),
        include_bytes!("../../assets/icons/59.png"),
        include_bytes!("../../assets/icons/60.png"),
        include_bytes!("../../assets/icons/61.png"),
        include_bytes!("../../assets/icons/62.png"),
        include_bytes!("../../assets/icons/63.png"),
        include_bytes!("../../assets/icons/64.png"),
        include_bytes!("../../assets/icons/65.png"),
        include_bytes!("../../assets/icons/66.png"),
        include_bytes!("../../assets/icons/67.png"),
        include_bytes!("../../assets/icons/68.png"),
        include_bytes!("../../assets/icons/69.png"),
        include_bytes!("../../assets/icons/70.png"),
        include_bytes!("../../assets/icons/71.png"),
        include_bytes!("../../assets/icons/72.png"),
        include_bytes!("../../assets/icons/73.png"),
        include_bytes!("../../assets/icons/74.png"),
    ];
    static HANDLES: std::sync::OnceLock<Vec<image::Handle>> = std::sync::OnceLock::new();

    let handles = HANDLES.get_or_init(|| {
        ICONS
            .iter()
            .map(|bytes| image::Handle::from_bytes(*bytes))
            .collect()
    });
    let index = usize::try_from(current.saturating_sub(1)).unwrap_or_default();
    handles.get(index).unwrap_or(&handles[0]).clone()
}

pub(crate) fn icon_display(current: i32, size: f32) -> Element<'static, Message> {
    if (1..=74).contains(&current) {
        image(x32_icon(current)).width(size).height(size).into()
    } else {
        Space::new().width(size).height(size).into()
    }
}

fn icon_button_style(theme: &Theme, status: button::Status) -> button::Style {
    button::Style {
        border: Border {
            color: Color::from_rgb8(0x5A, 0x5A, 0x62),
            width: 1.0,
            radius: 2.0.into(),
        },
        ..button::text(theme, status)
    }
}

pub(crate) fn icon_selector(path: String, current: i32) -> Element<'static, Message> {
    let values: Vec<i32> = (1..=74).collect();
    let items = values
        .chunks(6)
        .map(|chunk| {
            let buttons = chunk.iter().fold(row!().spacing(2), |row, value| {
                row.push(
                    button(image(x32_icon(*value)).width(28).height(28))
                        .style(icon_button_style)
                        .on_press(Message::ParameterChanged(
                            path.clone(),
                            OscValue::Int(*value),
                        ))
                        .padding(1),
                )
            });
            Item::new(buttons)
        })
        .collect();

    MenuBar::new(vec![Item::with_menu(
        button(icon_display(current, 32.0))
            .style(icon_button_style)
            .padding(2),
        Menu::new(items).width(Length::Shrink),
    )])
    .into()
}
