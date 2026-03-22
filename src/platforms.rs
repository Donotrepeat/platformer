use sdl2::rect::Rect;

use crate::FRICTION;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Platform {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub friction: f32,
}

impl Platform {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            friction: FRICTION,
        }
    }

    pub fn to_rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width as u32, self.height as u32)
    }
}
