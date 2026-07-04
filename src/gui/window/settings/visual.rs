use egui::WidgetText;
use egui_extras::{Column, TableBuilder};
use std::path::PathBuf;

use crate::{renderer::get_available_gpus, settings::WasabiSettings, utils::NOTE_SPEED_RANGE};

use super::SettingsWindow;

impl SettingsWindow {
    pub fn show_visual_settings(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut WasabiSettings,
        width: f32,
    ) {
        ui.heading("General");
        egui::Grid::new("general_visual_settings_grid")
            .num_columns(2)
            .spacing(super::SPACING)
            .striped(true)
            .min_col_width(width / 2.0)
            .show(ui, |ui| {
                ui.label("Check for updates on launch:");
                ui.checkbox(&mut settings.gui.check_for_updates, "");
                ui.end_row();

                ui.label("Enable VSync:");
                ui.checkbox(&mut settings.gui.vsync, "");
                ui.end_row();

                ui.label("Skip Control:");
                ui.add(
                    egui::DragValue::new(&mut settings.gui.skip_control)
                        .speed(0.5)
                        .range(0.0..=f64::MAX),
                );
                ui.end_row();

                ui.label("Speed Control:");
                ui.add(
                    egui::DragValue::new(&mut settings.gui.speed_control)
                        .speed(0.5)
                        .range(0.0..=f64::MAX),
                );
                ui.end_row();

                ui.label("FPS Limit (0 = unlimited):");
                let mut fps_limit = settings.gui.fps_limit.unwrap_or(0);
                ui.add(
                    egui::DragValue::new(&mut fps_limit)
                        .speed(1)
                        .range(0..=1000),
                );
                settings.gui.fps_limit = if fps_limit == 0 { None } else { Some(fps_limit) };
                ui.end_row();

                ui.label("Pause on Focus Loss:");
                ui.checkbox(&mut settings.gui.pause_on_focus_loss, "");
                ui.end_row();

                ui.label("GPU Device:");
                let gpus = get_available_gpus();
                let mut gpu_names: Vec<String> =
                    gpus.iter()
                        .map(|g| {
                            format!("{} ({})", g.name, match g.device_type {
                    vulkano::device::physical::PhysicalDeviceType::DiscreteGpu => "Discrete",
                    vulkano::device::physical::PhysicalDeviceType::IntegratedGpu => "Integrated",
                    vulkano::device::physical::PhysicalDeviceType::VirtualGpu => "Virtual",
                    vulkano::device::physical::PhysicalDeviceType::Cpu => "CPU",
                    _ => "Other",
                })
                        })
                        .collect();

                if gpu_names.is_empty() {
                    gpu_names.push("No GPU found".to_string());
                }

                let current = settings.gui.gpu_device.unwrap_or(0);
                let mut selected = current.min(gpu_names.len().saturating_sub(1));
                egui::ComboBox::from_id_salt("gpu_selector")
                    .selected_text(&gpu_names[selected])
                    .show_ui(ui, |ui| {
                        for (i, name) in gpu_names.iter().enumerate() {
                            ui.selectable_value(&mut selected, i, name);
                        }
                    });
                settings.gui.gpu_device = Some(selected);
                ui.end_row();
            });

        ui.add_space(super::CATEG_SPACE);
        ui.heading("Scene");

        egui::Grid::new("scene_visual_settings_grid")
            .num_columns(2)
            .spacing(super::SPACING)
            .striped(true)
            .min_col_width(width / 2.0)
            .show(ui, |ui| {
                ui.label("Background Type:");
                egui::ComboBox::from_id_salt("bg_type")
                    .selected_text(settings.scene.background_type.as_str())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut settings.scene.background_type,
                            crate::settings::BackgroundType::Color,
                            "Color",
                        );
                        ui.selectable_value(
                            &mut settings.scene.background_type,
                            crate::settings::BackgroundType::Image,
                            "Image",
                        );
                        ui.selectable_value(
                            &mut settings.scene.background_type,
                            crate::settings::BackgroundType::Gif,
                            "GIF",
                        );
                        ui.selectable_value(
                            &mut settings.scene.background_type,
                            crate::settings::BackgroundType::Video,
                            "Video",
                        );
                    });
                ui.end_row();

                if settings.scene.background_type != crate::settings::BackgroundType::Color {
                    ui.label("Background File:");
                    ui.horizontal(|ui| {
                        // Truncate long file names for display
                        let path_str = settings.scene.background_path.to_string_lossy().to_string();
                        let display_name = if path_str.len() > 35 {
                            format!("...{}", &path_str[path_str.len() - 32..])
                        } else if path_str.is_empty() {
                            "No file selected".to_string()
                        } else {
                            path_str
                        };
                        ui.label(display_name);
                        ui.add_space(10.0);
                        if ui.button("Browse").clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter(
                                    "Media files",
                                    &["png", "jpg", "jpeg", "gif", "mp4", "webm", "avi", "mov"],
                                )
                                .pick_file()
                            {
                                settings.scene.background_path = path;
                            }
                        }
                        if !settings.scene.background_path.to_string_lossy().is_empty()
                            && ui.button("Clear").clicked()
                        {
                            settings.scene.background_path = PathBuf::new();
                        }
                    });
                    ui.end_row();

                    ui.label("Background Fit:");
                    egui::ComboBox::from_id_salt("bg_fit")
                        .selected_text(match settings.scene.background_fit {
                            crate::settings::BackgroundFit::Fill => "Fill",
                            crate::settings::BackgroundFit::Fit => "Fit",
                            crate::settings::BackgroundFit::Stretch => "Stretch",
                            crate::settings::BackgroundFit::Center => "Center",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut settings.scene.background_fit,
                                crate::settings::BackgroundFit::Fill,
                                "Fill",
                            );
                            ui.selectable_value(
                                &mut settings.scene.background_fit,
                                crate::settings::BackgroundFit::Fit,
                                "Fit",
                            );
                            ui.selectable_value(
                                &mut settings.scene.background_fit,
                                crate::settings::BackgroundFit::Stretch,
                                "Stretch",
                            );
                            ui.selectable_value(
                                &mut settings.scene.background_fit,
                                crate::settings::BackgroundFit::Center,
                                "Center",
                            );
                        });
                    ui.end_row();

                    ui.label("Background Opacity: ");
                    ui.spacing_mut().slider_width = width / 2.0 - 100.0;
                    ui.add(egui::Slider::new(
                        &mut settings.scene.background_opacity,
                        0.0..=1.0,
                    ));
                    ui.end_row();
                }

                // Video-specific controls
                if settings.scene.background_type == crate::settings::BackgroundType::Video {
                    ui.label("Video Loop:");
                    ui.checkbox(&mut settings.scene.video_loop, "");
                    ui.end_row();

                    ui.label("Video Paused:");
                    ui.checkbox(&mut settings.scene.video_paused, "");
                    ui.end_row();

                    ui.label("Video Speed: ");
                    ui.spacing_mut().slider_width = width / 2.0 - 100.0;
                    ui.add(egui::Slider::new(
                        &mut settings.scene.video_speed,
                        0.25..=4.0,
                    ));
                    ui.end_row();

                    ui.label("Sync with Music:");
                    ui.checkbox(&mut settings.scene.video_sync_music, "");
                    ui.end_row();
                }

                if settings.scene.background_type == crate::settings::BackgroundType::Color {
                    ui.label("Background Color: ");
                    ui.color_edit_button_srgba(&mut settings.scene.bg_color);
                    ui.end_row();
                }

                ui.label("Bar Color: ");
                ui.color_edit_button_srgba(&mut settings.scene.bar_color);
                ui.end_row();

                ui.label("Keyboard Range: ");
                let mut firstkey = *settings.scene.key_range.start();
                let mut lastkey = *settings.scene.key_range.end();
                ui.horizontal(|ui| {
                    ui.add(egui::DragValue::new(&mut firstkey).speed(1).range(0..=253));
                    ui.add(
                        egui::DragValue::new(&mut lastkey)
                            .speed(1)
                            .range(firstkey + 1..=254),
                    );
                });
                ui.end_row();
                if firstkey != *settings.scene.key_range.start()
                    || lastkey != *settings.scene.key_range.end()
                {
                    settings.scene.key_range = firstkey..=lastkey;
                }

                ui.label("Note Speed: ");
                ui.spacing_mut().slider_width = width / 2.0 - 100.0;
                ui.add(
                    egui::Slider::new(&mut settings.scene.note_speed, NOTE_SPEED_RANGE)
                        .logarithmic(true),
                );
                ui.end_row();
            });

        ui.add_space(super::CATEG_SPACE);
        ui.heading("Statistics");

        egui::Grid::new("stats_visual_settings_grid")
            .num_columns(2)
            .spacing(super::SPACING)
            .striped(true)
            .min_col_width(width / 2.0)
            .show(ui, |ui| {
                ui.label("Floating:");
                ui.checkbox(&mut settings.scene.statistics.floating, "");
                ui.end_row();

                ui.label("Border:");
                ui.checkbox(&mut settings.scene.statistics.border, "");
                ui.end_row();

                ui.label("Background Opacity: ");
                ui.spacing_mut().slider_width = width / 2.0 - 100.0;
                ui.add(egui::Slider::new(
                    &mut settings.scene.statistics.opacity,
                    0.0..=1.0,
                ));
                ui.end_row();
            });

        ui.add_space(8.0);
        egui::Frame::default()
            .corner_radius(egui::CornerRadius::same(8))
            .stroke(ui.style().visuals.widgets.noninteractive.bg_stroke)
            .show(ui, |ui| {
                TableBuilder::new(ui)
                    .striped(true)
                    .cell_layout(egui::Layout::centered_and_justified(
                        egui::Direction::LeftToRight,
                    ))
                    .resizable(true)
                    .column(Column::exact(40.0).resizable(false))
                    .column(Column::exact(width - 150.0).resizable(false))
                    .column(Column::exact(110.0).resizable(false))
                    .body(|mut body| {
                        let row_height = super::SPACING[1] * 3.0;
                        let mut temp = settings.scene.statistics.order.clone();
                        for (i, item) in settings.scene.statistics.order.iter_mut().enumerate() {
                            body.row(row_height, |mut row| {
                                row.col(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.add_space(12.0);
                                        ui.checkbox(&mut temp[i].1, "");
                                    });
                                });
                                row.col(|ui| {
                                    ui.label(item.0.as_str());
                                });
                                row.col(|ui| {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .button(WidgetText::from(" \u{2191} ").text_style(
                                                egui::TextStyle::Name("monospace big".into()),
                                            ))
                                            .clicked()
                                            && i > 0
                                        {
                                            temp.swap(i, i - 1);
                                        }

                                        if ui
                                            .button(WidgetText::from(" \u{2193} ").text_style(
                                                egui::TextStyle::Name("monospace big".into()),
                                            ))
                                            .clicked()
                                            && i < temp.len() - 1
                                        {
                                            temp.swap(i, i + 1);
                                        }
                                    });
                                });
                            });
                        }
                        settings.scene.statistics.order = temp;
                    });
            });
    }
}
