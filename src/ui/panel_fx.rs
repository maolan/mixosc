use crate::message::{Message, SelectedStrip};
use crate::model::{FaderTarget, MixerModel};
use crate::parameters::OscValue;
use crate::state::StatusApp;
use crate::ui::format::*;
use crate::ui::panel_routing::{detail_panel, top_panel_shell};
use crate::ui::widgets::*;
use crate::ui::x32_fx::{self, FxParameter, FxParameterKind};
use maolan_widgets::horizontal_slider::horizontal_slider;
use maolan_widgets::iced::widget::{button, column, container, row, scrollable, text};
use maolan_widgets::iced::{Background, Border, Color, Element, Length, Theme};
use maolan_widgets::knob::{Knob, knob};
use maolan_widgets::multi_toggler::{LabelPosition, MultiToggler, Orientation};

pub(crate) fn main_detail_panel(app: &StatusApp) -> Element<'_, Message> {
    let selected = app.selected_strip.unwrap_or(SelectedStrip::Strip(0));
    let index = match selected {
        SelectedStrip::Strip(index) => index,
        SelectedStrip::Master => {
            let base = main_base_path(app.mixer_model);
            let st_on = param_bool(app, &format!("{base}/mix/on"));
            let st_fader = param_float(app, &format!("{base}/mix/fader"));
            let st_pan = param_float(app, &format!("{base}/mix/pan"));
            let mut row = row![detail_panel(
                "Main",
                column![
                    param_toggle("On", format!("{base}/mix/on"), st_on),
                    param_slider_labeled(
                        "Fader",
                        format!("{base}/mix/fader"),
                        st_fader,
                        format_fader_label
                    ),
                    param_slider_labeled(
                        "Pan",
                        format!("{base}/mix/pan"),
                        st_pan,
                        format_pan_label
                    ),
                ]
                .spacing(8)
            ),];
            if app.mixer_model == MixerModel::X32 {
                let m_on = param_bool(app, "/main/m/mix/on");
                let m_fader = param_float(app, "/main/m/mix/fader");
                row = row.push(detail_panel(
                    "Main Mono",
                    column![
                        param_toggle("On", "/main/m/mix/on".to_owned(), m_on),
                        param_slider_labeled(
                            "Fader",
                            "/main/m/mix/fader".to_owned(),
                            m_fader,
                            format_fader_label
                        ),
                    ]
                    .spacing(8),
                ));
            }
            return top_panel_shell(row);
        }
    };
    let target = app.visible_strips()[index];
    let base = strip_base_path(target, app.mixer_model);

    let mut panels = row!().spacing(8);

    match target {
        FaderTarget::Channel(_)
        | FaderTarget::Aux(_)
        | FaderTarget::FxRtn(_)
        | FaderTarget::Bus(_) => {
            let lr_on = param_bool(app, &format!("{base}/mix/st"));
            let lr_fader = param_float(app, &format!("{base}/mix/fader"));
            let lr_pan = param_float(app, &format!("{base}/mix/pan"));
            let mono_on = param_bool(app, &format!("{base}/mix/mono"));
            let mono_level = param_float(app, &format!("{base}/mix/mlevel"));

            panels = panels.push(detail_panel(
                "Main LR",
                column![
                    param_toggle("On", format!("{base}/mix/st"), lr_on),
                    param_slider_labeled(
                        "Fader",
                        format!("{base}/mix/fader"),
                        lr_fader,
                        format_fader_label
                    ),
                    param_slider_labeled(
                        "Pan",
                        format!("{base}/mix/pan"),
                        lr_pan,
                        format_pan_label
                    ),
                ]
                .spacing(8),
            ));
            panels = panels.push(detail_panel(
                "Main Mono",
                column![
                    param_toggle("On", format!("{base}/mix/mono"), mono_on),
                    param_slider_labeled(
                        "Level",
                        format!("{base}/mix/mlevel"),
                        mono_level,
                        format_fader_label
                    ),
                ]
                .spacing(8),
            ));
        }
        FaderTarget::Mtx(_) => {
            let on = param_bool(app, &format!("{base}/mix/on"));
            let fader = param_float(app, &format!("{base}/mix/fader"));
            let pan = param_float(app, &format!("{base}/mix/pan"));
            panels = panels.push(detail_panel(
                "Matrix Output",
                column![
                    param_toggle("On", format!("{base}/mix/on"), on),
                    param_slider_labeled(
                        "Fader",
                        format!("{base}/mix/fader"),
                        fader,
                        format_fader_label
                    ),
                    param_slider_labeled("Pan", format!("{base}/mix/pan"), pan, format_pan_label),
                ]
                .spacing(8),
            ));
        }
        FaderTarget::Dca(_) => {
            let on = param_bool(app, &format!("{base}/on"));
            let fader = param_float(app, &format!("{base}/fader"));
            panels = panels.push(detail_panel(
                "DCA",
                column![
                    param_toggle("On", format!("{base}/on"), on),
                    param_slider_labeled(
                        "Fader",
                        format!("{base}/fader"),
                        fader,
                        format_fader_label
                    ),
                ]
                .spacing(8),
            ));
        }
        FaderTarget::Main => unreachable!(),
    }

    top_panel_shell(panels)
}

pub(crate) fn output_routing_message(
    path: String,
    byte_offset: u8,
    new_source: i32,
    app: &StatusApp,
) -> Message {
    let current = match app.parameter_values.get(&path) {
        Some(OscValue::Int(v)) => *v,
        _ => 0,
    };
    let shift = byte_offset * 8;
    let new_val = (current & !(0xFF << shift)) | ((new_source & 0xFF) << shift);
    Message::ParameterChanged(path, OscValue::Int(new_val))
}

pub(crate) fn fx_type_name(slot: u8, fx_type: i32) -> &'static str {
    if slot <= 4 {
        const FX1_4_NAMES: [&str; 61] = [
            "HALL", "AMBI", "RPLT", "ROOM", "CHAM", "PLAT", "VREV", "VRM", "GATE", "RVRS", "DLY",
            "3TAP", "4TAP", "CRS", "FLNG", "PHAS", "DIMC", "FILT", "ROTA", "PAN", "SUB", "D/RV",
            "CR/R", "FL/R", "D/CR", "D/FL", "MODD", "GEQ2", "GEQ", "TEQ2", "TEQ", "DES2", "DES",
            "P1A", "P1A2", "PQ5", "PQ5S", "WAVD", "LIM", "CMB", "CMB2", "FAC", "FAC1M", "FAC2",
            "LEC", "LEC2", "ULC", "ULC2", "ENH2", "ENH", "EXC2", "EXC", "IMG", "EDI", "SON",
            "AMP2", "AMP", "DRV2", "DRV", "PIT2", "PIT",
        ];
        FX1_4_NAMES
            .get(fx_type as usize)
            .copied()
            .unwrap_or("UNKNOWN")
    } else {
        const FX5_8_NAMES: [&str; 34] = [
            "GEQ2", "GEQ", "TEQ2", "TEQ", "DES2", "DES", "P1A", "P1A2", "PQ5", "PQ5S", "WAVD",
            "LIM", "FAC", "FAC1M", "FAC2", "LEC", "LEC2", "ULC", "ULC2", "ENH2", "ENH", "EXC2",
            "EXC", "IMG", "EDI", "SON", "AMP2", "AMP", "DRV2", "DRV", "PHAS", "FILT", "PAN", "SUB",
        ];
        FX5_8_NAMES
            .get(fx_type as usize)
            .copied()
            .unwrap_or("UNKNOWN")
    }
}

pub(crate) fn fx_source_name(source: i32) -> &'static str {
    const SOURCES: [&str; 18] = [
        "INS", "MIX1", "MIX2", "MIX3", "MIX4", "MIX5", "MIX6", "MIX7", "MIX8", "MIX9", "MIX10",
        "MIX11", "MIX12", "MIX13", "MIX14", "MIX15", "MIX16", "M/C",
    ];
    SOURCES.get(source as usize).copied().unwrap_or("-")
}

fn x32_fx_detail_panel(app: &StatusApp) -> Element<'_, Message> {
    let slot = app.selected_fx_slot.clamp(1, 8);
    let slots = (1..=8).fold(row!().spacing(4), |row, slot_index| {
        let label = if slot_index == slot {
            format!(
                "> FX {slot_index}\n{}",
                x32_fx::fx_type_label(
                    slot_index,
                    param_int(app, &format!("/fx/{slot_index:02}/type"))
                )
            )
        } else {
            format!(
                "FX {slot_index}\n{}",
                x32_fx::fx_type_label(
                    slot_index,
                    param_int(app, &format!("/fx/{slot_index:02}/type"))
                )
            )
        };
        row.push(
            button(text(label).size(11))
                .on_press(Message::FxSlotSelected(slot_index))
                .padding([5, 10]),
        )
    });

    let base = format!("/fx/{slot:02}");
    let fx_type = param_int(app, &format!("{base}/type"));
    let fx_name = x32_fx::fx_type_name(slot, fx_type);
    let type_names = if slot <= 4 {
        x32_fx::FX1_4_NAMES
    } else {
        x32_fx::FX5_8_NAMES
    };
    let mut settings = row![
        column![
            text("Effect").size(11),
            enum_selector(
                format!("{base}/type"),
                fx_type,
                type_names
                    .iter()
                    .enumerate()
                    .map(|(index, _)| x32_fx::fx_type_label(slot, index as i32).to_owned())
                    .collect(),
            ),
        ]
        .width(Length::Fixed(180.0)),
    ]
    .spacing(8);

    if slot <= 4 {
        let source_names = (0..18).map(|index| fx_source_name(index).to_owned());
        settings = settings.push(
            column![
                text("Source L").size(11),
                enum_selector(
                    format!("{base}/source/l"),
                    param_int(app, &format!("{base}/source/l")),
                    source_names.clone().collect(),
                ),
            ]
            .width(Length::Fixed(130.0)),
        );
        settings = settings.push(
            column![
                text("Source R").size(11),
                enum_selector(
                    format!("{base}/source/r"),
                    param_int(app, &format!("{base}/source/r")),
                    source_names.collect(),
                ),
            ]
            .width(Length::Fixed(130.0)),
        );
    }

    let parameters = x32_fx_parameter_controls(app, &base, fx_name);
    let parameter_scroll_direction = fx_parameter_scroll_direction(fx_name);

    top_panel_shell(
        column![
            slots,
            settings,
            scrollable(parameters)
                .direction(parameter_scroll_direction)
                .width(Length::Fill)
                .height(Length::Fixed(280.0)),
        ]
        .spacing(10),
    )
}

fn is_graphic_eq(fx_name: &str) -> bool {
    matches!(fx_name, "GEQ2" | "GEQ" | "TEQ2" | "TEQ")
}

fn fx_parameter_scroll_direction(fx_name: &str) -> scrollable::Direction {
    match fx_name {
        "GEQ2" | "TEQ2" => scrollable::Direction::Both {
            vertical: scrollable::Scrollbar::new(),
            horizontal: scrollable::Scrollbar::new(),
        },
        "GEQ" | "TEQ" => scrollable::Direction::Horizontal(scrollable::Scrollbar::new()),
        _ => scrollable::Direction::Vertical(scrollable::Scrollbar::new()),
    }
}

fn x32_fx_parameter_controls<'a>(
    app: &'a StatusApp,
    base: &str,
    fx_name: &str,
) -> Element<'a, Message> {
    let Some(definition) = x32_fx::fx_definition(fx_name) else {
        return text("No parameters available for this effect").into();
    };
    let graphic_eq = is_graphic_eq(fx_name);
    let parameters_per_row = match fx_name {
        "GEQ2" | "TEQ2" => definition.parameters.len() / 2,
        "GEQ" | "TEQ" => definition.parameters.len(),
        "AMP" | "AMP2" => 9,
        _ => 8,
    };

    definition
        .parameters
        .chunks(parameters_per_row)
        .enumerate()
        .fold(column!().spacing(8), |column, (chunk_index, chunk)| {
            let controls = chunk.iter().enumerate().fold(
                row!().spacing(if graphic_eq { 6 } else { 12 }),
                |row, (offset, parameter)| {
                    let index = chunk_index * parameters_per_row + offset + 1;
                    if graphic_eq {
                        row.push(x32_graphic_eq_parameter_control(
                            app, base, index, parameter,
                        ))
                    } else {
                        row.push(x32_fx_parameter_control(
                            app, base, fx_name, index, parameter,
                        ))
                    }
                },
            );
            column.push(controls)
        })
        .into()
}

pub(crate) fn x32_insert_fx_panel(app: &StatusApp, insert: i32) -> Option<Element<'_, Message>> {
    if app.mixer_model != MixerModel::X32 || !(1..=16).contains(&insert) {
        return None;
    }
    let slot = (insert as u8).div_ceil(2);
    let base = format!("/fx/{slot:02}");
    let fx_type = param_int(app, &format!("{base}/type"));
    let fx_name = x32_fx::fx_type_name(slot, fx_type);
    let names = if slot <= 4 {
        x32_fx::FX1_4_NAMES
    } else {
        x32_fx::FX5_8_NAMES
    };
    let effect = enum_selector(
        format!("{base}/type"),
        fx_type,
        names.iter().map(|name| (*name).to_owned()).collect(),
    );
    let parameters = x32_fx_parameter_controls(app, &base, fx_name);
    let parameter_scroll_direction = fx_parameter_scroll_direction(fx_name);
    Some(
        container(
            column![
                text(format!("Insert FX {slot} · {fx_name}"))
                    .size(14)
                    .color(Color::from_rgb8(0xC7, 0xC9, 0xD3)),
                effect,
                scrollable(parameters)
                    .direction(parameter_scroll_direction)
                    .width(Length::Fill)
                    .height(Length::Fixed(200.0)),
            ]
            .spacing(8),
        )
        .style(|_theme: &Theme| container::Style {
            background: Some(Background::Color(Color::from_rgb8(0x1A, 0x1A, 0x1C))),
            border: Border {
                color: Color::from_rgb8(0x4B, 0x4B, 0x4B),
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .padding(10)
        .width(Length::Shrink)
        .height(Length::Fixed(280.0))
        .into(),
    )
}

fn normalized_fx_parameter(app: &StatusApp, path: &str) -> f32 {
    let value = param_float(app, path);
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn x32_graphic_eq_parameter_control<'a>(
    app: &'a StatusApp,
    base: &str,
    index: usize,
    parameter: &'a FxParameter,
) -> Element<'a, Message> {
    let path = format!("{base}/par/{index:02}");
    let value = normalized_fx_parameter(app, &path);
    let label = parameter
        .name
        .strip_suffix(" A")
        .or_else(|| parameter.name.strip_suffix(" B"))
        .or_else(|| parameter.name.strip_suffix(" L/R"))
        .unwrap_or(parameter.name);
    let label = label.strip_suffix(" Level").unwrap_or(label);

    let knob_label = label
        .replace(" Hz", "\u{00a0}Hz")
        .replace(" kHz", "\u{00a0}kHz");

    knob(
        Knob {
            label: knob_label,
            value,
            range: 0.0..=1.0,
            default: 0.5,
            step: 0.001,
            value_text: parameter.kind.format(label, value),
            assigned: false,
        },
        move |next| Message::ParameterChanged(path.clone(), OscValue::Float(next)),
        Message::ParameterSetFinished(Ok(())),
    )
}

fn x32_fx_parameter_control<'a>(
    app: &'a StatusApp,
    base: &str,
    fx_name: &str,
    index: usize,
    parameter: &'a FxParameter,
) -> Element<'a, Message> {
    let path = format!("{base}/par/{index:02}");
    let label = if fx_name == "AMP2" {
        parameter
            .name
            .strip_suffix(" A")
            .or_else(|| parameter.name.strip_suffix(" B"))
            .unwrap_or(parameter.name)
    } else {
        parameter.name
    };

    match parameter.kind {
        FxParameterKind::Enum(values) if values == ["OFF", "ON"] => {
            let selected = usize::try_from(param_int(app, &path).max(0)).unwrap_or_default();
            column![
                text(label).size(11),
                MultiToggler::new(
                    ["OFF", "ON"],
                    selected,
                    Orientation::Horizontal,
                    move |selected| {
                        Message::ParameterChanged(path.clone(), OscValue::Int(selected as i32))
                    },
                )
                .label_position(LabelPosition::Below)
                .text_size(10)
                .size(14),
            ]
            .spacing(2)
            .into()
        }
        FxParameterKind::Enum(values) => row![
            text(label)
                .size(11)
                .width(Length::Fixed(100.0))
                .color(Color::from_rgb8(0xC7, 0xC9, 0xD3)),
            enum_selector(
                path,
                param_int(app, &format!("{base}/par/{index:02}")),
                values.iter().map(|value| (*value).to_owned()).collect(),
            ),
        ]
        .spacing(4)
        .width(Length::FillPortion(1))
        .into(),
        kind => {
            let value = normalized_fx_parameter(app, &path);
            knob(
                Knob {
                    label: label.to_owned(),
                    value,
                    range: 0.0..=1.0,
                    default: value,
                    step: 0.001,
                    value_text: kind.format(label, value),
                    assigned: false,
                },
                move |next| Message::ParameterChanged(path.clone(), OscValue::Float(next)),
                Message::ParameterSetFinished(Ok(())),
            )
        }
    }
}

pub(crate) fn fx_param_names(fx_name: &str) -> [&'static str; 8] {
    match fx_name {
        "HALL" | "AMBI" | "RPLT" | "ROOM" | "CHAM" | "PLAT" => [
            "Pre Delay",
            "Decay",
            "Size",
            "Damping",
            "Diffuse",
            "Level",
            "Lo Cut",
            "Hi Cut",
        ],
        "VREV" => [
            "Pre Delay",
            "Decay",
            "Modulate",
            "Vintage",
            "Position",
            "Level",
            "Lo Cut",
            "Hi Cut",
        ],
        "VRM" => [
            "Rvb Delay",
            "Decay",
            "Size",
            "Density",
            "ER Level",
            "Level",
            "Lo Cut",
            "Hi Cut",
        ],
        "GATE" => [
            "Pre Delay",
            "Decay",
            "Attack",
            "Density",
            "Spread",
            "Level",
            "Lo Cut",
            "Hi Cut",
        ],
        "RVRS" => [
            "Pre Delay",
            "Decay",
            "Rise",
            "Diffuse",
            "Spread",
            "Level",
            "Lo Cut",
            "Hi Cut",
        ],
        "DLY" => [
            "Mix", "Time", "Mode", "Factor L", "Factor R", "Feedback", "Hi Cut", "X Feed",
        ],
        "3TAP" => [
            "Time", "Gain", "Pan", "Feedback", "Lo Cut", "Hi Cut", "Tap 2", "Tap 3",
        ],
        "4TAP" => [
            "Time", "Gain", "Feedback", "Lo Cut", "Hi Cut", "Tap 2", "Tap 3", "Tap 4",
        ],
        "CRS" => [
            "Speed", "Depth L", "Depth R", "Delay L", "Delay R", "Phase", "Mod", "Mix",
        ],
        "FLNG" => [
            "Speed", "Depth L", "Depth R", "Delay L", "Delay R", "Phase", "Feed", "Mix",
        ],
        "PHAS" => [
            "Speed",
            "Depth",
            "Resonance",
            "Base",
            "Stages",
            "Mix",
            "Spacing",
            "Pole",
        ],
        "DIMC" => ["Active", "Mode", "Dry", "M1", "M2", "M3", "M4", "M5"],
        "FILT" => [
            "Speed",
            "Depth",
            "Resonance",
            "Base",
            "Mode",
            "Polarity",
            "Mix",
            "Level",
        ],
        "ROTA" => [
            "Lo Speed", "Hi Speed", "Accel", "Distance", "Balance", "Mic Dist", "Mix", "Level",
        ],
        "PAN" => [
            "Speed", "Phase", "Wave", "Depth", "Env Spd", "Env Dpth", "Pan Ctr", "Mix",
        ],
        "SUB" => [
            "Active L", "Dry L", "Oct -1 L", "Oct -2 L", "Active R", "Dry R", "Oct -1 R",
            "Oct -2 R",
        ],
        "D/RV" => [
            "Time", "Pattern", "Feedback", "X Feed", "Hi Cut", "Mix", "Reverb", "D/R Lvl",
        ],
        "CR/R" => [
            "Speed", "Depth", "Delay", "Phase", "Wave", "Balance", "Reverb", "Level",
        ],
        "FL/R" => [
            "Speed", "Depth", "Delay", "Phase", "Feed", "Balance", "Reverb", "Level",
        ],
        "D/CR" => [
            "Time", "Pattern", "Hi Cut", "Feedback", "X Feed", "Mix", "Chorus", "D/C Lvl",
        ],
        "D/FL" => [
            "Time", "Pattern", "Hi Cut", "Feedback", "X Feed", "Mix", "Flanger", "D/F Lvl",
        ],
        "MODD" => [
            "Time", "Delay", "Feed", "Lo Cut", "Hi Cut", "Mod Spd", "Mod Dpth", "Mix",
        ],
        "GEQ2" | "GEQ" | "TEQ2" | "TEQ" => [
            "Band 1", "Band 2", "Band 3", "Band 4", "Band 5", "Band 6", "Band 7", "Band 8",
        ],
        "DES2" => [
            "Lo A", "Hi A", "Lo B", "Hi B", "Voice A", "Voice B", "In Gain", "Out Gain",
        ],
        "DES" => [
            "Lo L", "Hi L", "Lo R", "Hi R", "Voice L", "Voice R", "In Gain", "Out Gain",
        ],
        "P1A" => [
            "Active",
            "Gain",
            "Lo Boost",
            "Lo Freq",
            "Mid W",
            "Mid Boost",
            "Mid Freq",
            "Hi Boost",
        ],
        "P1A2" => [
            "Act A",
            "Gain A",
            "Lo A",
            "Lo F A",
            "Mid A",
            "Mid Bst A",
            "Mid F A",
            "Hi A",
        ],
        "PQ5" => [
            "Active",
            "Gain",
            "Lo Freq",
            "Mid Boost",
            "Hi Freq",
            "Hi Boost",
            "In Gain",
            "Out Gain",
        ],
        "PQ5S" => [
            "Act A", "Gain A", "Lo F A", "Mid A", "Hi F A", "Hi Bst A", "In Gain", "Out Gain",
        ],
        "WAVD" => ["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8"],
        "LIM" => [
            "In Gain",
            "Out Gain",
            "Squeeze",
            "Knee",
            "Attack",
            "Release",
            "Stereo Lk",
            "Auto Gain",
        ],
        "CMB" => ["Active", "Solo", "P1", "P2", "P3", "P4", "P5", "P6"],
        "CMB2" => ["Act A", "Solo A", "P1", "P2", "P3", "P4", "P5", "P6"],
        "FAC" | "FAC1M" => [
            "Active",
            "In Gain",
            "Threshold",
            "Time",
            "Bias",
            "Gain",
            "P7",
            "P8",
        ],
        "FAC2" => [
            "Act A",
            "In Gain A",
            "Thr A",
            "Time A",
            "Bias A",
            "Gain A",
            "P7",
            "P8",
        ],
        "LEC" => ["Active", "Gain", "Peak", "Mode", "Gain", "P6", "P7", "P8"],
        "LEC2" => [
            "Act A", "Gain A", "Peak A", "Mode A", "Gain A", "P6", "P7", "P8",
        ],
        "ULC" => [
            "Active", "In Gain", "Out Gain", "Attack", "Release", "Ratio", "P7", "P8",
        ],
        "ULC2" => [
            "Act A",
            "In Gain A",
            "Out A",
            "Att A",
            "Rel A",
            "Ratio A",
            "P7",
            "P8",
        ],
        "ENH2" => [
            "Out A",
            "Speed A",
            "Bass A",
            "Bass F A",
            "Mid A",
            "Mid F A",
            "Treble A",
            "Treble F A",
        ],
        "ENH" => [
            "Out Gain", "Speed", "Bass", "Bass F", "Mid", "Mid F", "Treble", "Treble F",
        ],
        "EXC2" => [
            "Tune A", "Peak A", "Zero A", "Timbre A", "Harm A", "Mix A", "P7", "P8",
        ],
        "EXC" => ["Tune", "Peak", "Zero", "Timbre", "Harm", "Mix", "P7", "P8"],
        "IMG" => [
            "Balance",
            "Mono Pan",
            "Stereo Pan",
            "Shv Gain",
            "Shv Freq",
            "Width",
            "Mix",
            "Level",
        ],
        "EDI" => [
            "Active", "In Gain", "Out Gain", "Attack", "Release", "Ratio", "P7", "P8",
        ],
        "SON" => ["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8"],
        "AMP2" => [
            "Pre A", "Buzz A", "Punch A", "Crunch A", "Drive A", "Low A", "Mid A", "High A",
        ],
        "AMP" => [
            "Preamp", "Buzz", "Punch", "Crunch", "Drive", "Low", "Mid", "High",
        ],
        "DRV2" => [
            "Drive A", "Even A", "Odd A", "Gain A", "Lo Cut A", "Hi Cut A", "Mix A", "Level A",
        ],
        "DRV" => [
            "Drive", "Even", "Odd", "Gain", "Lo Cut", "Hi Cut", "Mix", "Level",
        ],
        "PIT2" => [
            "Semi A", "Cent A", "Delay A", "Lo Cut A", "Hi Cut A", "Mix A", "P7", "P8",
        ],
        "PIT" => [
            "Semitone", "Cent", "Delay", "Lo Cut", "Hi Cut", "Mix", "P7", "P8",
        ],
        _ => ["P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8"],
    }
}

pub(crate) fn fx_detail_panel(app: &StatusApp) -> Element<'_, Message> {
    if app.mixer_model == MixerModel::X32 {
        return x32_fx_detail_panel(app);
    }

    let mut slots = row!().spacing(6);
    let fx_slots = if app.mixer_model == MixerModel::X32 {
        8
    } else {
        4
    };
    for slot in 1..=fx_slots {
        let base = format!("/fx/{slot:02}");
        let fx_type = match app.parameter_values.get(&format!("{base}/type")) {
            Some(OscValue::Int(t)) => fx_type_name(slot, *t),
            _ => "-",
        };
        let source_l = match app.parameter_values.get(&format!("{base}/source/l")) {
            Some(OscValue::Int(v)) => fx_source_name(*v),
            _ => "-",
        };
        let source_r = match app.parameter_values.get(&format!("{base}/source/r")) {
            Some(OscValue::Int(v)) => fx_source_name(*v),
            _ => "-",
        };

        let mut col = column![
            text(format!("FX {slot}"))
                .size(12)
                .color(Color::from_rgb8(0xC7, 0xC9, 0xD3)),
            text(fx_type)
                .size(11)
                .color(Color::from_rgb8(0xA9, 0xAC, 0xB3)),
        ]
        .spacing(2)
        .width(Length::Fixed(90.0));

        if slot <= 4 {
            col = col.push(text(format!("L: {source_l}")).size(10));
            col = col.push(text(format!("R: {source_r}")).size(10));
        }

        let param_names = fx_param_names(fx_type);
        for par in 1..=8 {
            let par_path = format!("{base}/par/{par:02}");
            let par_val = param_float(app, &par_path);
            let par_name = param_names.get(par - 1).copied().unwrap_or("P?");
            col = col.push(
                row![
                    text(par_name).size(9).width(Length::Fixed(36.0)),
                    horizontal_slider(0.0..=1.0, par_val, move |v| {
                        Message::ParameterChanged(par_path.clone(), OscValue::Float(v))
                    })
                    .fill_from_start()
                    .step(0.01)
                    .width(Length::Fixed(50.0))
                    .height(Length::Fixed(12.0)),
                ]
                .spacing(2)
                .align_y(maolan_widgets::iced::Alignment::Center),
            );
        }

        slots = slots.push(col);
    }

    top_panel_shell(
        scrollable(slots).direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new(),
        )),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_parameters_replace_non_finite_values_for_knob_rendering() {
        let mut app = StatusApp::default();
        for (value, expected) in [
            (f32::NAN, 0.0),
            (f32::INFINITY, 0.0),
            (f32::NEG_INFINITY, 0.0),
            (-1.0, 0.0),
            (0.25, 0.25),
            (2.0, 1.0),
        ] {
            app.parameter_values
                .insert("/fx/01/par/01".to_owned(), OscValue::Float(value));
            assert_eq!(normalized_fx_parameter(&app, "/fx/01/par/01"), expected);
        }
    }

    #[test]
    fn builds_controls_for_every_x32_effect_type() {
        let mut app = StatusApp::default();
        for (slot, names) in [(1, x32_fx::FX1_4_NAMES), (5, x32_fx::FX5_8_NAMES)] {
            app.selected_fx_slot = slot;
            for effect_type in 0..names.len() {
                app.parameter_values.insert(
                    format!("/fx/{slot:02}/type"),
                    OscValue::Int(effect_type as i32),
                );
                let _ = x32_fx_detail_panel(&app);
            }
        }
    }
}
