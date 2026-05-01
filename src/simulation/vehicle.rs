use sdl2::pixels::Color;

use crate::simulation::types::{Direction, Route};

pub const VEHICLE_LENGTH: f32 = 18.0;
pub const SAFETY_GAP: f32 = 12.0;
pub const VEHICLE_SPEEDS: [f32; 3] = [1.1, 1.4, 1.7];

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub id: u64,
    pub from: Direction,
    pub heading: Direction,
    pub route: Route,
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub max_speed: f32,
    pub min_observed_speed: f32,
    pub spawn_frame: u32,
    pub turned: bool,
    pub passed_stop_line: bool,
    pub finished: bool,
}

impl Vehicle {
    pub fn new(
        id: u64,
        from: Direction,
        route: Route,
        x: f32,
        y: f32,
        speed: f32,
        spawn_frame: u32,
    ) -> Self {
        Self {
            id,
            from,
            heading: from.opposite(),
            route,
            x,
            y,
            speed,
            max_speed: speed,
            min_observed_speed: speed,
            spawn_frame,
            turned: false,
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
}
