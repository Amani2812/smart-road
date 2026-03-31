use rand::Rng;
use std::collections::HashMap;

use crate::simulation::traffic_light::TrafficController;
use crate::simulation::types::{Direction, LightColor, Route};
use crate::simulation::vehicle::{Vehicle, SAFETY_GAP, VEHICLE_LENGTH, VEHICLE_SPEED};

pub const WIDTH: i32 = 900;
pub const HEIGHT: i32 = 600;
pub const CENTER_X: f32 = (WIDTH / 2) as f32;
pub const CENTER_Y: f32 = (HEIGHT / 2) as f32;
pub const STOP_OFFSET: f32 = 60.0;
pub const LANE_OFFSET: f32 = 16.0;
pub const SPAWN_MARGIN: f32 = 40.0;
pub const SPAWN_COOLDOWN_FRAMES: u32 = 10;

#[derive(Default)]
pub struct SpawnState {
    pub cooldown: u32,
}

pub struct Intersection {
    pub traffic: TrafficController,
    pub vehicles: Vec<Vehicle>,
    pub spawn_state: SpawnState,
    pub lane_length: f32,
}

impl Intersection {
    pub fn new() -> Self {
        Self {
            traffic: TrafficController::new(180, 90),
            vehicles: Vec::new(),
            spawn_state: SpawnState::default(),
            lane_length: 220.0,
        }
    }

    pub fn lane_capacity(&self) -> usize {
        (self.lane_length / (VEHICLE_LENGTH + SAFETY_GAP)).floor() as usize
    }

    pub fn try_spawn(&mut self, dir: Direction) {
        if self.spawn_state.cooldown > 0 {
            return;
        }

        let (x, y) = spawn_point(dir);
        if self.spawn_blocked(dir, x, y) {
            return;
        }

        let mut rng = rand::thread_rng();
        let route = match rng.gen_range(0..3) {
            0 => Route::Left,
            1 => Route::Right,
            _ => Route::Straight,
        };

        self.vehicles.push(Vehicle::new(dir, route, x, y));
        self.spawn_state.cooldown = SPAWN_COOLDOWN_FRAMES;
    }

    pub fn try_spawn_random(&mut self) {
        let dirs = Direction::all();
        let mut rng = rand::thread_rng();
        let idx = rng.gen_range(0..dirs.len());
        self.try_spawn(dirs[idx]);
    }

    pub fn update(&mut self) {
        if self.spawn_state.cooldown > 0 {
            self.spawn_state.cooldown -= 1;
        }

        let queues = self.queue_sizes();
        let ns = queues.get(&Direction::North).copied().unwrap_or(0)
            .max(queues.get(&Direction::South).copied().unwrap_or(0));
        let ew = queues.get(&Direction::East).copied().unwrap_or(0)
            .max(queues.get(&Direction::West).copied().unwrap_or(0));

        let cap = self.lane_capacity().max(1);
        if ns >= cap || ew >= cap {
            let boosted_ns = ns.saturating_add(1);
            let boosted_ew = ew.saturating_add(1);
            self.traffic.update(boosted_ns, boosted_ew);
        } else {
            self.traffic.update(ns, ew);
        }

        for i in 0..self.vehicles.len() {
            let (head, tail) = self.vehicles.split_at_mut(i);
            let vehicle = &mut tail[0];

            let blocked_by_vehicle = head.iter().any(|v| same_lane(v, vehicle) && too_close_ahead(v, vehicle));
            if blocked_by_vehicle {
                continue;
            }

            if should_stop_at_red(vehicle, self.traffic.light_for(vehicle.from)) {
                continue;
            }

            move_vehicle(vehicle);
        }

        self.vehicles.retain(|v| !v.finished);
    }

    fn spawn_blocked(&self, dir: Direction, x: f32, y: f32) -> bool {
        self.vehicles
            .iter()
            .any(|v| v.from == dir && distance(v.x, v.y, x, y) < (VEHICLE_LENGTH + SAFETY_GAP))
    }

    pub fn queue_sizes(&self) -> HashMap<Direction, usize> {
        let mut m = HashMap::new();
        for d in Direction::all() {
            m.insert(d, 0);
        }

        for v in &self.vehicles {
            if !v.passed_stop_line {
                *m.entry(v.from).or_insert(0) += 1;
            }
        }

        m
    }
}

fn spawn_point(dir: Direction) -> (f32, f32) {
    match dir {
        Direction::North => (CENTER_X + LANE_OFFSET, SPAWN_MARGIN),
        Direction::South => (CENTER_X - LANE_OFFSET, HEIGHT as f32 - SPAWN_MARGIN),
        Direction::East => (WIDTH as f32 - SPAWN_MARGIN, CENTER_Y + LANE_OFFSET),
        Direction::West => (SPAWN_MARGIN, CENTER_Y - LANE_OFFSET),
    }
}

fn stop_line(dir: Direction) -> f32 {
    match dir {
        Direction::North => CENTER_Y - STOP_OFFSET,
        Direction::South => CENTER_Y + STOP_OFFSET,
        Direction::East => CENTER_X + STOP_OFFSET,
        Direction::West => CENTER_X - STOP_OFFSET,
    }
}

fn should_stop_at_red(v: &Vehicle, light: LightColor) -> bool {
    if light == LightColor::Green {
        return false;
    }
    match v.from {
        Direction::North => v.y + VEHICLE_LENGTH / 2.0 >= stop_line(Direction::North),
        Direction::South => v.y - VEHICLE_LENGTH / 2.0 <= stop_line(Direction::South),
        Direction::East => v.x - VEHICLE_LENGTH / 2.0 <= stop_line(Direction::East),
        Direction::West => v.x + VEHICLE_LENGTH / 2.0 >= stop_line(Direction::West),
    }
}

fn move_vehicle(v: &mut Vehicle) {
    match v.from {
        Direction::North => {
            v.y += VEHICLE_SPEED;
            if v.y >= stop_line(Direction::North) {
                v.passed_stop_line = true;
            }
            if v.y > HEIGHT as f32 + 30.0 {
                v.finished = true;
            }
        }
        Direction::South => {
            v.y -= VEHICLE_SPEED;
            if v.y <= stop_line(Direction::South) {
                v.passed_stop_line = true;
            }
            if v.y < -30.0 {
                v.finished = true;
            }
        }
        Direction::East => {
            v.x -= VEHICLE_SPEED;
            if v.x <= stop_line(Direction::East) {
                v.passed_stop_line = true;
            }
            if v.x < -30.0 {
                v.finished = true;
            }
        }
        Direction::West => {
            v.x += VEHICLE_SPEED;
            if v.x >= stop_line(Direction::West) {
                v.passed_stop_line = true;
            }
            if v.x > WIDTH as f32 + 30.0 {
                v.finished = true;
            }
        }
    }
}

fn same_lane(a: &Vehicle, b: &Vehicle) -> bool {
    a.from == b.from
}

fn too_close_ahead(front: &Vehicle, back: &Vehicle) -> bool {
    match back.from {
        Direction::North => front.y > back.y && (front.y - back.y) < (VEHICLE_LENGTH + SAFETY_GAP),
        Direction::South => front.y < back.y && (back.y - front.y) < (VEHICLE_LENGTH + SAFETY_GAP),
        Direction::East => front.x < back.x && (back.x - front.x) < (VEHICLE_LENGTH + SAFETY_GAP),
        Direction::West => front.x > back.x && (front.x - back.x) < (VEHICLE_LENGTH + SAFETY_GAP),
    }
}

fn distance(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}
