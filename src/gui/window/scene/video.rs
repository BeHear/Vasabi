use std::{
    io::Read,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

pub struct VideoBackground {
    current_frame: Arc<Mutex<Option<VideoFrame>>>,
    path: PathBuf,
    texture_id: Option<egui::TextureId>,
    fallback_message: Arc<Mutex<Option<String>>>,
    is_playing: Arc<AtomicBool>,
    is_loop: Arc<AtomicBool>,
    width: Arc<AtomicU32>,
    height: Arc<AtomicU32>,
    fps: Arc<AtomicUsize>,
    speed: Arc<AtomicU32>,
    is_loading: Arc<AtomicBool>,
    is_ready: Arc<AtomicBool>,
    thread_handle: Arc<Mutex<Option<thread::JoinHandle<()>>>>,
}

#[derive(Clone)]
pub struct VideoFrame {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl VideoBackground {
    pub fn new() -> Self {
        Self {
            current_frame: Arc::new(Mutex::new(None)),
            path: PathBuf::new(),
            texture_id: None,
            fallback_message: Arc::new(Mutex::new(None)),
            is_playing: Arc::new(AtomicBool::new(true)),
            is_loop: Arc::new(AtomicBool::new(true)),
            width: Arc::new(AtomicU32::new(1920)),
            height: Arc::new(AtomicU32::new(1080)),
            fps: Arc::new(AtomicUsize::new(30)),
            speed: Arc::new(AtomicU32::new(100)),
            is_loading: Arc::new(AtomicBool::new(false)),
            is_ready: Arc::new(AtomicBool::new(false)),
            thread_handle: Arc::new(Mutex::new(None)),
        }
    }

    pub fn load(&mut self, path: &PathBuf) -> Result<(), String> {
        if self.is_loading.load(Ordering::Relaxed) {
            return Ok(());
        }

        if self.path == *path && self.is_ready.load(Ordering::Relaxed) {
            return Ok(());
        }

        self.stop();
        self.path = path.clone();

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();

        let supported = ["mp4", "webm", "avi", "mov", "mkv", "wmv", "flv"];
        if !supported.contains(&extension.as_str()) {
            let msg = format!("Unsupported video format: {}", extension);
            *self.fallback_message.lock().unwrap() = Some(msg.clone());
            return Err(msg);
        }

        let ffmpeg_check = Command::new("ffmpeg").arg("-version").output();
        if ffmpeg_check.is_err() {
            let msg = "FFmpeg not installed. Please install ffmpeg.".to_string();
            *self.fallback_message.lock().unwrap() = Some(msg.clone());
            return Err(msg);
        }

        self.is_loading.store(true, Ordering::Relaxed);

        if let Err(e) = self.start_ffmpeg() {
            self.is_loading.store(false, Ordering::Relaxed);
            *self.fallback_message.lock().unwrap() = Some(e.clone());
            return Err(e);
        }

        Ok(())
    }

    fn start_ffmpeg(&mut self) -> Result<(), String> {
        let input_path = self.path.clone();
        let current_frame = self.current_frame.clone();
        let is_playing = self.is_playing.clone();
        let is_loop = self.is_loop.clone();
        let width_clone = self.width.clone();
        let height_clone = self.height.clone();
        let fps_clone = self.fps.clone();
        let is_ready = self.is_ready.clone();
        let is_loading = self.is_loading.clone();
        let thread_handle = self.thread_handle.clone();
        let speed_clone = self.speed.clone();

        let video_path_str = input_path.to_string_lossy().to_string();

        let handle = thread::spawn(move || {
            // Small delay to let the main thread settle
            thread::sleep(Duration::from_millis(100));

            // Get video info with ffprobe (fps, dimensions)
            let probe_result = Command::new("ffprobe")
                .args([
                    "-v",
                    "error",
                    "-select_streams",
                    "v:0",
                    "-show_entries",
                    "stream=width,height,r_frame_rate",
                    "-of",
                    "csv=p=0",
                    &video_path_str,
                ])
                .output();

            let mut width = 1920u32;
            let mut height = 1080u32;
            let mut fps = 30usize;

            if let Ok(output) = probe_result {
                if output.status.success() {
                    let info = String::from_utf8_lossy(&output.stdout);
                    let parts: Vec<&str> = info.trim().split(',').collect();

                    for part in parts.iter() {
                        if let Some((key, value)) = part.split_once('=') {
                            match key {
                                "width" => {
                                    if let Ok(w) = value.parse() {
                                        width = w;
                                    }
                                }
                                "height" => {
                                    if let Ok(h) = value.parse() {
                                        height = h;
                                    }
                                }
                                "r_frame_rate" => {
                                    // Format is "num/den" like "30000/1001"
                                    if let Some((num, den)) = value.split_once('/') {
                                        if let (Ok(n), Ok(d)) =
                                            (num.parse::<f64>(), den.parse::<f64>())
                                        {
                                            if d > 0.0 {
                                                fps = (n / d) as usize;
                                                if fps == 0 {
                                                    fps = 30;
                                                }
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }

            width_clone.store(width, Ordering::Relaxed);
            height_clone.store(height, Ordering::Relaxed);
            fps_clone.store(fps, Ordering::Relaxed);

            eprintln!("Video: {}x{} @ {} fps", width, height, fps);

            let frame_size = (width * height * 3) as usize;

            // Mark as ready
            is_ready.store(true, Ordering::Relaxed);
            is_loading.store(false, Ordering::Relaxed);

            // Continuous playback loop
            loop {
                if !is_ready.load(Ordering::Relaxed) {
                    break;
                }

                if !is_playing.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(50));
                    continue;
                }

                let start_time = Instant::now();

                // Spawn ffmpeg to get ONE frame
                let result = Command::new("ffmpeg")
                    .args([
                        "-i",
                        &video_path_str,
                        "-vframes",
                        "1",
                        "-f",
                        "rawvideo",
                        "-pix_fmt",
                        "rgb24",
                        "-",
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn();

                let mut child = match result {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("Failed to start ffmpeg: {}", e);
                        break;
                    }
                };

                let mut stdout = match child.stdout.take() {
                    Some(s) => s,
                    None => break,
                };

                let mut buffer = vec![0u8; frame_size];
                let mut total_read = 0;

                // Read exactly one frame
                while total_read < frame_size {
                    let buf = &mut buffer[total_read..];
                    match stdout.read(buf) {
                        Ok(0) => break,
                        Ok(n) => total_read += n,
                        Err(_) => break,
                    }
                }

                let _ = child.wait();

                // Only update frame if we got full frame
                if total_read >= frame_size {
                    let video_frame = VideoFrame {
                        data: buffer,
                        width,
                        height,
                    };

                    if let Ok(mut f) = current_frame.lock() {
                        *f = Some(video_frame);
                    }
                }

                // Calculate how long to sleep to maintain FPS with current speed
                let elapsed = start_time.elapsed();
                let cur_speed = speed_clone.load(Ordering::Relaxed) as f64 / 100.0;
                let cur_frame_duration =
                    Duration::from_millis((1000.0 / fps as f64 / cur_speed.max(0.1)) as u64);
                if elapsed < cur_frame_duration {
                    thread::sleep(cur_frame_duration - elapsed);
                }

                if !is_loop.load(Ordering::Relaxed) {
                    break;
                }
            }

            eprintln!("Video thread ended");
            is_ready.store(false, Ordering::Relaxed);
        });

        *thread_handle.lock().unwrap() = Some(handle);
        Ok(())
    }

    pub fn pause(&self) {
        self.is_playing.store(false, Ordering::Relaxed);
    }

    pub fn play(&self) {
        self.is_playing.store(true, Ordering::Relaxed);
    }

    pub fn set_loop(&self, loop_enabled: bool) {
        self.is_loop.store(loop_enabled, Ordering::Relaxed);
    }

    pub fn set_speed(&self, speed_percent: f32) {
        self.speed
            .store((speed_percent * 100.0) as u32, Ordering::Relaxed);
    }

    pub fn stop(&mut self) -> Option<egui::TextureId> {
        self.is_ready.store(false, Ordering::Relaxed);
        self.is_loading.store(false, Ordering::Relaxed);

        if let Some(handle) = self.thread_handle.lock().unwrap().take() {
            let _ = handle.join();
        }

        // Clear frame data to free memory
        if let Ok(mut frame) = self.current_frame.lock() {
            *frame = None;
        }

        // Return texture_id so caller can unregister it
        self.texture_id.take()
    }

    pub fn get_frame(&self) -> Option<VideoFrame> {
        match self.current_frame.try_lock() {
            Ok(frame) => frame.clone(),
            Err(_) => None,
        }
    }

    pub fn get_fallback_message(&self) -> Option<String> {
        self.fallback_message.lock().unwrap().clone()
    }

    pub fn set_texture_id(&mut self, id: egui::TextureId) {
        self.texture_id = Some(id);
    }

    pub fn get_texture_id(&self) -> Option<egui::TextureId> {
        self.texture_id
    }

    pub fn get_dimensions(&self) -> (u32, u32) {
        let w = self.width.load(Ordering::Relaxed);
        let h = self.height.load(Ordering::Relaxed);
        if w == 0 || h == 0 {
            (1920, 1080)
        } else {
            (w, h)
        }
    }

    pub fn is_ready(&self) -> bool {
        self.is_ready.load(Ordering::Relaxed)
    }

    pub fn get_fps(&self) -> usize {
        self.fps.load(Ordering::Relaxed)
    }
}

impl Default for VideoBackground {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for VideoBackground {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
