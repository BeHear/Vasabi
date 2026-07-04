mod cake_system;
mod morphis_system;
mod note_list_system;
mod video;

use std::path::PathBuf;
use std::time::Instant;

use egui::{Image, Ui};

use crate::{
    midi::{MIDIColor, MIDIFileUnion},
    scenes::SceneSwapchain,
    settings::{BackgroundFit, BackgroundType, SceneSettings},
};

use self::{
    cake_system::CakeRenderer, morphis_system::MorphisRenderer, note_list_system::NoteRenderer,
    video::VideoBackground,
};

use super::{keyboard_layout::KeyboardView, GuiRenderer, GuiState};

enum CurrentRenderer {
    Note(NoteRenderer),
    Cake(CakeRenderer),
    Morphis(MorphisRenderer),
    None,
}

impl CurrentRenderer {
    fn get_note_renderer(&mut self, renderer: &GuiRenderer) -> &mut NoteRenderer {
        match self {
            CurrentRenderer::Note(renderer) => renderer,
            _ => {
                let renderer = NoteRenderer::new(renderer);
                *self = CurrentRenderer::Note(renderer);
                match self {
                    CurrentRenderer::Note(renderer) => renderer,
                    _ => unreachable!(),
                }
            }
        }
    }

    fn get_cake_renderer(&mut self, renderer: &GuiRenderer) -> &mut CakeRenderer {
        match self {
            CurrentRenderer::Cake(renderer) => renderer,
            _ => {
                let renderer = CakeRenderer::new(renderer);
                *self = CurrentRenderer::Cake(renderer);
                match self {
                    CurrentRenderer::Cake(renderer) => renderer,
                    _ => unreachable!(),
                }
            }
        }
    }

    fn get_morphis_renderer(&mut self, renderer: &GuiRenderer) -> &mut MorphisRenderer {
        match self {
            CurrentRenderer::Morphis(renderer) => renderer,
            _ => {
                let renderer = MorphisRenderer::new(renderer);
                *self = CurrentRenderer::Morphis(renderer);
                match self {
                    CurrentRenderer::Morphis(renderer) => renderer,
                    _ => unreachable!(),
                }
            }
        }
    }
}

pub struct GuiRenderScene {
    swap_chain: SceneSwapchain,
    draw_system: CurrentRenderer,
    bg_texture_id: Option<(egui::TextureId, f32, f32)>,
    current_bg_path: Option<PathBuf>,
    video_background: VideoBackground,
    last_video_path: Option<PathBuf>,
    last_frame_time: Option<Instant>,
    // Reusable buffers to avoid allocations every frame
    rgba_buffer: Vec<u8>,
    png_buffer: Vec<u8>,
}

pub struct RenderResultData {
    pub notes_rendered: u64,
    pub polyphony: Option<u64>,
    pub key_colors: Vec<Option<MIDIColor>>,
}

impl GuiRenderScene {
    pub fn new(renderer: &GuiRenderer) -> Self {
        Self {
            swap_chain: SceneSwapchain::new(renderer.device.clone()),
            draw_system: CurrentRenderer::None,
            bg_texture_id: None,
            current_bg_path: None,
            video_background: VideoBackground::new(),
            last_video_path: None,
            last_frame_time: None,
            rgba_buffer: Vec::new(),
            png_buffer: Vec::new(),
        }
    }

    fn load_background_image(
        &mut self,
        state: &mut GuiState,
        path: &PathBuf,
    ) -> Option<(egui::TextureId, f32, f32)> {
        if self.current_bg_path.as_ref() == Some(path) {
            return self.bg_texture_id;
        }

        if let Some((old_id, _, _)) = self.bg_texture_id {
            state.renderer.gui.unregister_user_image(old_id);
        }

        let extension = path.extension()?.to_str()?.to_lowercase();

        let video_formats = ["gif", "mp4", "webm", "avi", "mov", "mkv", "wmv", "flv"];
        if video_formats.contains(&extension.as_str()) {
            return None;
        }

        let img = image::open(path).ok()?;

        let mut png_bytes = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut png_bytes);
        img.write_to(&mut cursor, image::ImageFormat::Png).ok()?;

        let format = vulkano::format::Format::R8G8B8A8_SRGB;

        let id = state
            .renderer
            .gui
            .register_user_image(&png_bytes, format, Default::default());

        let (width, height) = (img.width() as f32, img.height() as f32);

        self.bg_texture_id = Some((id, width, height));
        self.current_bg_path = Some(path.clone());

        Some((id, width, height))
    }

    fn calculate_background_uv(
        fit: BackgroundFit,
        image_size: [f32; 2],
        canvas_size: [f32; 2],
    ) -> (egui::Vec2, egui::Vec2) {
        if image_size[0] == 0.0
            || image_size[1] == 0.0
            || canvas_size[0] == 0.0
            || canvas_size[1] == 0.0
        {
            return (
                egui::Vec2::new(canvas_size[0], canvas_size[1]),
                egui::Vec2::new(0.0, 0.0),
            );
        }

        let img_aspect = image_size[0] / image_size[1];
        let canvas_aspect = canvas_size[0] / canvas_size[1];

        match fit {
            BackgroundFit::Fill => {
                if img_aspect > canvas_aspect {
                    let h = canvas_size[1];
                    let w = h * img_aspect;
                    (
                        egui::Vec2::new(w, h),
                        egui::Vec2::new((canvas_size[0] - w) / 2.0, 0.0),
                    )
                } else {
                    let w = canvas_size[0];
                    let h = w / img_aspect;
                    (
                        egui::Vec2::new(w, h),
                        egui::Vec2::new(0.0, (canvas_size[1] - h) / 2.0),
                    )
                }
            }
            BackgroundFit::Fit => {
                if img_aspect > canvas_aspect {
                    let w = canvas_size[0];
                    let h = w / img_aspect;
                    (
                        egui::Vec2::new(w, h),
                        egui::Vec2::new(0.0, (canvas_size[1] - h) / 2.0),
                    )
                } else {
                    let h = canvas_size[1];
                    let w = h * img_aspect;
                    (
                        egui::Vec2::new(w, h),
                        egui::Vec2::new((canvas_size[0] - w) / 2.0, 0.0),
                    )
                }
            }
            BackgroundFit::Stretch => (
                egui::Vec2::new(canvas_size[0], canvas_size[1]),
                egui::Vec2::new(0.0, 0.0),
            ),
            BackgroundFit::Center => (
                egui::Vec2::new(image_size[0], image_size[1]),
                egui::Vec2::new(
                    (canvas_size[0] - image_size[0]) / 2.0,
                    (canvas_size[1] - image_size[1]) / 2.0,
                ),
            ),
        }
    }

    fn draw_static_background(
        &self,
        ui: &mut Ui,
        size: [u32; 2],
        scene_settings: &SceneSettings,
        texture_id: egui::TextureId,
        img_w: f32,
        img_h: f32,
    ) {
        let pixels_per_point = ui.ctx().pixels_per_point();
        let canvas_size = [
            size[0] as f32 * pixels_per_point,
            size[1] as f32 * pixels_per_point,
        ];

        let (draw_size, offset) = Self::calculate_background_uv(
            scene_settings.background_fit,
            [img_w, img_h],
            canvas_size,
        );

        let layer_painter = ui.ctx().layer_painter(egui::LayerId::background());

        let rect_min = egui::pos2(offset.x, offset.y);
        let rect_max = egui::pos2(offset.x + draw_size.x, offset.y + draw_size.y);

        let uv_min = egui::pos2(0.0, 0.0);
        let uv_max = egui::pos2(1.0, 1.0);
        let uv_rect = egui::Rect::from_min_max(uv_min, uv_max);

        let alpha = (scene_settings.background_opacity * 255.0) as u8;
        let color = egui::Color32::from_white_alpha(alpha);

        layer_painter.image(
            texture_id,
            egui::Rect::from_min_max(rect_min, rect_max),
            uv_rect,
            color,
        );
    }

    pub fn draw(
        &mut self,
        state: &mut GuiState,
        ui: &mut Ui,
        key_view: &KeyboardView,
        midi_file: &mut MIDIFileUnion,
        view_range: f64,
        scene_settings: &SceneSettings,
    ) -> RenderResultData {
        let size = ui.available_size();
        let size = [size.x as u32, size.y as u32];

        if scene_settings.background_type != BackgroundType::Color
            && !scene_settings.background_path.to_string_lossy().is_empty()
        {
            if scene_settings.background_type == BackgroundType::Video {
                let needs_load =
                    self.last_video_path.as_ref() != Some(&scene_settings.background_path);

                if needs_load {
                    if let Some(old_texture_id) = self.video_background.stop() {
                        state.renderer.gui.unregister_user_image(old_texture_id);
                    }
                    self.last_video_path = Some(scene_settings.background_path.clone());

                    if let Err(e) = self.video_background.load(&scene_settings.background_path) {
                        eprintln!("Failed to load video: {}", e);
                    }
                }

                if scene_settings.video_paused {
                    self.video_background.pause();
                } else {
                    self.video_background.play();
                }

                self.video_background.set_loop(scene_settings.video_loop);
                self.video_background.set_speed(scene_settings.video_speed);

                if self.video_background.is_ready() {
                    // Rate limit: only update frame at video's FPS
                    let now = Instant::now();
                    let fps = self.video_background.get_fps().max(1);
                    let min_frame_time = std::time::Duration::from_millis(1000 / fps as u64);

                    let should_update = match self.last_frame_time {
                        Some(last) => now.duration_since(last) >= min_frame_time,
                        None => true,
                    };

                    if should_update {
                        self.last_frame_time = Some(now);

                        if let Some(frame_data) = self.video_background.get_frame() {
                            if !frame_data.data.is_empty() {
                                let expected_rgb =
                                    (frame_data.width * frame_data.height * 3) as usize;
                                if frame_data.data.len() >= expected_rgb {
                                    let expected_rgba =
                                        (frame_data.width * frame_data.height * 4) as usize;

                                    // Reuse buffers to avoid allocations
                                    self.rgba_buffer.clear();
                                    self.rgba_buffer.reserve(expected_rgba);

                                    for chunk in frame_data.data.chunks(3) {
                                        if chunk.len() == 3 {
                                            self.rgba_buffer.push(chunk[0]);
                                            self.rgba_buffer.push(chunk[1]);
                                            self.rgba_buffer.push(chunk[2]);
                                            self.rgba_buffer.push(255);
                                        }
                                    }

                                    if !self.rgba_buffer.is_empty() {
                                        use image::{ImageBuffer, RgbaImage};

                                        let img: Option<RgbaImage> = ImageBuffer::from_raw(
                                            frame_data.width,
                                            frame_data.height,
                                            std::mem::take(&mut self.rgba_buffer),
                                        );
                                        if let Some(img) = img {
                                            // Reuse png buffer
                                            self.png_buffer.clear();
                                            let mut cursor =
                                                std::io::Cursor::new(&mut self.png_buffer);
                                            img.write_to(&mut cursor, image::ImageFormat::Png)
                                                .ok();

                                            // Restore the rgba buffer for reuse
                                            self.rgba_buffer = img.into_raw();
                                        }

                                        if !self.png_buffer.is_empty() {
                                            if let Some(old_id) =
                                                self.video_background.get_texture_id()
                                            {
                                                state.renderer.gui.unregister_user_image(old_id);
                                            }

                                            let format = vulkano::format::Format::R8G8B8A8_SRGB;
                                            let id = state.renderer.gui.register_user_image(
                                                &self.png_buffer,
                                                format,
                                                Default::default(),
                                            );
                                            self.video_background.set_texture_id(id);
                                        }
                                    }
                                }
                            }
                        }

                        // Draw video frame if available (always, not inside should_update)
                        if let Some(texture_id) = self.video_background.get_texture_id() {
                            let pixels_per_point = ui.ctx().pixels_per_point();
                            let canvas_size = [
                                size[0] as f32 * pixels_per_point,
                                size[1] as f32 * pixels_per_point,
                            ];

                            let (w, h) = self.video_background.get_dimensions();
                            if w > 0 && h > 0 {
                                let (draw_size, offset) = Self::calculate_background_uv(
                                    scene_settings.background_fit,
                                    [w as f32, h as f32],
                                    canvas_size,
                                );

                                let layer_painter =
                                    ui.ctx().layer_painter(egui::LayerId::background());

                                let rect_min = egui::pos2(offset.x, offset.y);
                                let rect_max =
                                    egui::pos2(offset.x + draw_size.x, offset.y + draw_size.y);

                                let uv_rect = egui::Rect::from_min_max(
                                    egui::pos2(0.0, 0.0),
                                    egui::pos2(1.0, 1.0),
                                );

                                let alpha = (scene_settings.background_opacity * 255.0) as u8;
                                let color = egui::Color32::from_white_alpha(alpha);

                                layer_painter.image(
                                    texture_id,
                                    egui::Rect::from_min_max(rect_min, rect_max),
                                    uv_rect,
                                    color,
                                );
                            }
                        }
                    } else if let Some(msg) = self.video_background.get_fallback_message() {
                        let layer_painter = ui.ctx().layer_painter(egui::LayerId::background());
                        let rect = ui.max_rect();
                        layer_painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(30, 30, 30));

                        let painter = ui.painter_at(rect);
                        painter.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            &msg,
                            egui::FontId::proportional(20.0),
                            egui::Color32::WHITE,
                        );
                    } else {
                        let layer_painter = ui.ctx().layer_painter(egui::LayerId::background());
                        let rect = ui.max_rect();
                        layer_painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(30, 30, 30));
                    }
                }
            } else if let Some((texture_id, img_w, img_h)) =
                self.load_background_image(state, &scene_settings.background_path)
            {
                self.draw_static_background(
                    ui,
                    size,
                    scene_settings,
                    texture_id,
                    img_w,
                    img_h,
                );
            }
        }

        let scene_image = self.swap_chain.get_next_image(state, size);
        let frame = scene_image.image.clone();

        let result = match midi_file {
            MIDIFileUnion::InRam(file) => self
                .draw_system
                .get_note_renderer(state.renderer)
                .draw(key_view, frame, file, view_range),

            MIDIFileUnion::Live(file) => self
                .draw_system
                .get_note_renderer(state.renderer)
                .draw(key_view, frame, file, view_range),

            MIDIFileUnion::Cake(file) => self
                .draw_system
                .get_cake_renderer(state.renderer)
                .draw(key_view, frame, file, view_range),

            MIDIFileUnion::Morphis(file) => self
                .draw_system
                .get_morphis_renderer(state.renderer)
                .draw(key_view, frame, file, view_range),
        };

        let scene_img = Image::new((scene_image.id, [size[0] as f32, size[1] as f32].into()));
        ui.add(scene_img);

        result
    }
}
