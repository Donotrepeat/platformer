use sdl2::rect::Rect;

pub struct Sprite {
    pub texture: String,
    pub settings: Animation,
}

impl Sprite {
    pub fn new(path: &str) -> Self {
        Sprite {
            texture: path.to_owned(),
            settings: Animation::default(),
        }
    }
}

pub struct Animation {
    pub current_frame: i32,
    pub frame_count: i32,
    pub frame_width: i32,
    pub frame_height: i32,
    pub timer: f32,
    pub frame_duration: f32, // seconds per frame
}

impl Animation {
    pub fn update(&mut self, delta_time: f32) {
        self.timer += delta_time;
        if self.timer >= self.frame_duration {
            self.timer = 0.0;
            self.current_frame = (self.current_frame + 1) % self.frame_count;
        }
    }
    fn default() -> Self {
        Animation {
            current_frame: 0,
            frame_count: 0,
            frame_width: 48,
            frame_height: 48,
            timer: 0.0,
            frame_duration: 1.5,
        }
    }

    pub fn get_src_rect(&self) -> Rect {
        Rect::new(
            self.current_frame * self.frame_width,
            0,
            self.frame_width as u32,
            self.frame_height as u32,
        )
    }
}
