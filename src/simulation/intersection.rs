use rand::Rng;
use std::collections::HashMap;

use crate::simulation::traffic_light::TrafficController;
use crate::simulation::types::{Direction, LightColor, Route};
use crate::simulation::vehicle::{Vehicle, SAFETY_GAP, VEHICLE_LENGTH, VEHICLE_SPEEDS};

pub const WIDTH: i32 = 900;
pub const HEIGHT: i32 = 600;
pub const CENTER_X: f32 = (WIDTH / 2) as f32;
pub const CENTER_Y: f32 = (HEIGHT / 2) as f32;
pub const STOP_OFFSET: f32 = 60.0;
pub const LANE_OFFSET: f32 = 16.0;
pub const SPAWN_MARGIN: f32 = 40.0;
pub const SPAWN_COOLDOWN_FRAMES: u32 = 10;
const RANDOM_SPAWN_COUNT: usize = 12;

#[derive(Default)]
pub struct SpawnState {
    pub cooldown: u32,
}

pub struct Intersection {
    pub traffic: TrafficController,
    pub vehicles: Vec<Vehicle>,
    pub spawn_state: SpawnState,
    pub stats: SimulationStats,
    pub lane_length: f32,
    frame: u32,
    next_vehicle_id: u64,
}

#[derive(Debug, Clone)]
pub struct SimulationStats {
    pub spawned: u32,
    pub passed: u32,
    pub max_velocity: f32,
    pub min_velocity: f32,
    pub max_pass_time_frames: Option<u32>,
    pub min_pass_time_frames: Option<u32>,
    pub close_calls: u32,
    pub max_lane_queue: usize,
}

impl Default for SimulationStats {
    fn default() -> Self {
        Self {
            spawned: 0,
            passed: 0,
            max_velocity: 0.0,
            min_velocity: f32::MAX,
            max_pass_time_frames: None,
            min_pass_time_frames: None,
            close_calls: 0,
            max_lane_queue: 0,
        }
    }
}

impl Intersection {
    pub fn new() -> Self {
        Self {
            traffic: TrafficController::new(180, 90),
            vehicles: Vec::new(),
            spawn_state: SpawnState::default(),
            stats: SimulationStats::default(),
            lane_length: 220.0,
            frame: 0,
            next_vehicle_id: 1,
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
        let route = random_route(&mut rng);
        let speed = VEHICLE_SPEEDS[rng.gen_range(0..VEHICLE_SPEEDS.len())];

        let id = self.next_vehicle_id;
        self.next_vehicle_id += 1;
        self.stats.spawned += 1;
        self.stats.max_velocity = self.stats.max_velocity.max(speed);
        self.stats.min_velocity = self.stats.min_velocity.min(speed);

        self.vehicles
            .push(Vehicle::new(id, dir, route, x, y, speed, self.frame));
        self.spawn_state.cooldown = SPAWN_COOLDOWN_FRAMES;
    }

    pub fn try_spawn_random_batch(&mut self) {
        let dirs = Direction::all();
        let mut rng = rand::thread_rng();

        for _ in 0..RANDOM_SPAWN_COUNT {
            let dir = dirs[rng.gen_range(0..dirs.len())];
            self.spawn_random_vehicle_in_lane(dir, &mut rng);
        }

        self.spawn_state.cooldown = SPAWN_COOLDOWN_FRAMES;
    }

    pub fn update(&mut self) {
        self.frame = self.frame.saturating_add(1);

        if self.spawn_state.cooldown > 0 {
            self.spawn_state.cooldown -= 1;
        }

        let queues = self.queue_sizes();
        self.stats.max_lane_queue = self
            .stats
            .max_lane_queue
            .max(queues.values().copied().max().unwrap_or(0));
        let ns = queues
            .get(&Direction::North)
            .copied()
            .unwrap_or(0)
            .max(queues.get(&Direction::South).copied().unwrap_or(0));
        let ew = queues
            .get(&Direction::East)
            .copied()
            .unwrap_or(0)
            .max(queues.get(&Direction::West).copied().unwrap_or(0));

        let cap = self.lane_capacity().max(1);
        if ns >= cap || ew >= cap {
            let boosted_ns = ns.saturating_add(1);
            let boosted_ew = ew.saturating_add(1);
            self.traffic.update(boosted_ns, boosted_ew);
        } else {
            self.traffic.update(ns, ew);
        }

        let snapshot = self.vehicles.clone();
        let mut close_calls = 0;
        let mut observed_min_velocity = self.stats.min_velocity;
        let mut observed_max_velocity = self.stats.max_velocity;
        for vehicle in &mut self.vehicles {
            let mut speed = vehicle.max_speed;

            if should_stop_at_red(vehicle, self.traffic.light_for(vehicle.from)) {
                speed = 0.0;
            } else {
                let proposed = projected_position(vehicle, speed);
                for other in &snapshot {
                    if other.id == vehicle.id {
                        continue;
                    }

                    let d = distance(proposed.0, proposed.1, other.x, other.y);
                    if other.id < vehicle.id && d < VEHICLE_LENGTH {
                        speed = 0.0;
                        close_calls += 1;
                        break;
                    }
                    if other.id < vehicle.id && d < VEHICLE_LENGTH + SAFETY_GAP {
                        speed = speed.min(0.45);
                        close_calls += 1;
                    }
                }
            }

            vehicle.speed = speed;
            vehicle.min_observed_speed = vehicle.min_observed_speed.min(speed);
            observed_min_velocity = observed_min_velocity.min(speed);
            observed_max_velocity = observed_max_velocity.max(speed);
            move_vehicle(vehicle, speed);
        }

        self.stats.close_calls = self.stats.close_calls.saturating_add(close_calls);
        self.stats.min_velocity = observed_min_velocity;
        self.stats.max_velocity = observed_max_velocity;

        let frame = self.frame;
        let stats = &mut self.stats;
        self.vehicles.retain(|v| {
            if v.finished {
                stats.passed += 1;
                let pass_time = frame.saturating_sub(v.spawn_frame);
                stats.max_pass_time_frames = Some(
                    stats
                        .max_pass_time_frames
                        .map_or(pass_time, |t| t.max(pass_time)),
                );
                stats.min_pass_time_frames = Some(
                    stats
                        .min_pass_time_frames
                        .map_or(pass_time, |t| t.min(pass_time)),
                );
                false
            } else {
                true
            }
        });
    }

    fn spawn_blocked(&self, dir: Direction, x: f32, y: f32) -> bool {
        self.vehicles
            .iter()
            .any(|v| v.from == dir && distance(v.x, v.y, x, y) < (VEHICLE_LENGTH + SAFETY_GAP))
    }

    fn spawn_random_vehicle_in_lane(&mut self, dir: Direction, rng: &mut impl Rng) {
        let spacing = VEHICLE_LENGTH + SAFETY_GAP + 8.0;
        let route = random_route(rng);
        let speed = VEHICLE_SPEEDS[rng.gen_range(0..VEHICLE_SPEEDS.len())];

        for slot in 0..8 {
            let (x, y) = spawn_slot(dir, slot as f32 * spacing);
            if self.spawn_blocked(dir, x, y) {
                continue;
            }

            let id = self.next_vehicle_id;
            self.next_vehicle_id += 1;
            self.stats.spawned += 1;
            self.stats.max_velocity = self.stats.max_velocity.max(speed);
            self.stats.min_velocity = self.stats.min_velocity.min(speed);
            self.vehicles
                .push(Vehicle::new(id, dir, route, x, y, speed, self.frame));
            break;
        }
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

fn spawn_slot(dir: Direction, offset: f32) -> (f32, f32) {
    let (x, y) = spawn_point(dir);
    match dir {
        Direction::North => (x, y - offset),
        Direction::South => (x, y + offset),
        Direction::East => (x + offset, y),
        Direction::West => (x - offset, y),
    }
}

fn random_route(rng: &mut impl Rng) -> Route {
    match rng.gen_range(0..3) {
        0 => Route::Left,
        1 => Route::Right,
        _ => Route::Straight,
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
    if v.passed_stop_line {
        return false;
    }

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

fn move_vehicle(v: &mut Vehicle, speed: f32) {
    if speed <= 0.0 {
        return;
    }

    if !v.turned && reached_turn_point(v) {
        v.heading = route_heading(v.from, v.route);
        v.turned = true;
    }

    match v.heading {
        Direction::North => {
            v.y -= speed;
        }
        Direction::South => {
            v.y += speed;
        }
        Direction::East => {
            v.x += speed;
        }
        Direction::West => {
            v.x -= speed;
        }
    }

    update_progress(v);
}

fn projected_position(v: &Vehicle, speed: f32) -> (f32, f32) {
    let mut clone = v.clone();
    move_vehicle(&mut clone, speed);
    (clone.x, clone.y)
}

fn update_progress(v: &mut Vehicle) {
    match v.from {
        Direction::North if v.y + VEHICLE_LENGTH / 2.0 >= stop_line(Direction::North) => {
            v.passed_stop_line = true;
        }
        Direction::South if v.y - VEHICLE_LENGTH / 2.0 <= stop_line(Direction::South) => {
            v.passed_stop_line = true;
        }
        Direction::East if v.x - VEHICLE_LENGTH / 2.0 <= stop_line(Direction::East) => {
            v.passed_stop_line = true;
        }
        Direction::West if v.x + VEHICLE_LENGTH / 2.0 >= stop_line(Direction::West) => {
            v.passed_stop_line = true;
        }
        _ => {}
    }

    if v.x < -30.0 || v.x > WIDTH as f32 + 30.0 || v.y < -30.0 || v.y > HEIGHT as f32 + 30.0 {
        v.finished = true;
    }
}

fn reached_turn_point(v: &Vehicle) -> bool {
    match v.from {
        Direction::North => v.y >= CENTER_Y,
        Direction::South => v.y <= CENTER_Y,
        Direction::East => v.x <= CENTER_X,
        Direction::West => v.x >= CENTER_X,
    }
}

fn route_heading(from: Direction, route: Route) -> Direction {
    match (from, route) {
        (_, Route::Straight) => from.opposite(),
        (Direction::North, Route::Left) => Direction::East,
        (Direction::North, Route::Right) => Direction::West,
        (Direction::South, Route::Left) => Direction::West,
        (Direction::South, Route::Right) => Direction::East,
        (Direction::East, Route::Left) => Direction::South,
        (Direction::East, Route::Right) => Direction::North,
        (Direction::West, Route::Left) => Direction::North,
        (Direction::West, Route::Right) => Direction::South,
    }
}

fn distance(x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()
}
