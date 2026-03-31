use std::collections::HashMap;

use crate::simulation::types::{Direction, LightColor};

pub struct TrafficController {
    pub lights: HashMap<Direction, LightColor>,
    timer: u32,
    phase_duration: u32,
    congestion_extension: u32,
    current_ns_green: bool,
}

impl TrafficController {
    pub fn new(phase_duration: u32, congestion_extension: u32) -> Self {
        let mut lights = HashMap::new();
        lights.insert(Direction::North, LightColor::Green);
        lights.insert(Direction::South, LightColor::Green);
        lights.insert(Direction::East, LightColor::Red);
        lights.insert(Direction::West, LightColor::Red);

        Self {
            lights,
            timer: 0,
            phase_duration,
            congestion_extension,
            current_ns_green: true,
        }
    }

    pub fn update(&mut self, max_queue_ns: usize, max_queue_ew: usize) {
        self.timer += 1;

        let mut effective_duration = self.phase_duration;
        if self.current_ns_green && max_queue_ns > max_queue_ew {
            effective_duration += self.congestion_extension;
        } else if !self.current_ns_green && max_queue_ew > max_queue_ns {
            effective_duration += self.congestion_extension;
        }

        if self.timer >= effective_duration {
            self.timer = 0;
            self.current_ns_green = !self.current_ns_green;
            self.apply_phase();
        }
    }

    fn apply_phase(&mut self) {
        if self.current_ns_green {
            self.lights.insert(Direction::North, LightColor::Green);
            self.lights.insert(Direction::South, LightColor::Green);
            self.lights.insert(Direction::East, LightColor::Red);
            self.lights.insert(Direction::West, LightColor::Red);
        } else {
            self.lights.insert(Direction::North, LightColor::Red);
            self.lights.insert(Direction::South, LightColor::Red);
            self.lights.insert(Direction::East, LightColor::Green);
            self.lights.insert(Direction::West, LightColor::Green);
        }
    }

    pub fn light_for(&self, dir: Direction) -> LightColor {
        *self.lights.get(&dir).unwrap_or(&LightColor::Red)
    }
}
