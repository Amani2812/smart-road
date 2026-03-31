use sdl2::pixels::Color;
use sdl2::rect::Rect;

use crate::simulation::types::{Direction, Route};

pub const VEHICLE_LENGTH: f32 = 18.0;
pub const VEHICLE_WIDTH: f32 = 10.0;
pub const SAFETY_GAP: f32 = 12.0;
pub const VEHICLE_SPEED: f32 = 1.4;

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub from: Direction,
    pub route: Route,
    pub x: f32,
    pub y: f32,
    pub passed_stop_line: bool,
    pub finished: bool,
}

impl Vehicle {
    pub fn new(from: Direction, route: Route, x: f32, y: f32) -> Self {
        Self {
            from,
            route,
            x,
            y,
            passed_stop_line: false,
            finished: false,
        }
    }

    pub fn color(&self) -> Color {
        match self.route {
            Route::Left => Color::RGB(255, 200, 0),
            Route::Right => Color::RGB(0, 200, 255),
            Route::Straight => Color::RGB(120, 255, 120),
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(
            self.x as i32 - (VEHICLE_WIDTH as i32 / 2),
            self.y as i32 - (VEHICLE_LENGTH as i32 / 2),
            VEHICLE_WIDTH as u32,
            VEHICLE_LENGTH as u32,
        )
    }
}
