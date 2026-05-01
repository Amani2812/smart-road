use sdl2::event::Event;
use sdl2::keyboard::Keycode;

use crate::simulation::intersection::Intersection;
use crate::simulation::types::Direction;

pub fn handle_events(event_pump: &mut sdl2::EventPump, sim: &mut Intersection) -> bool {
    for event in event_pump.poll_iter() {
        match event {
            Event::Quit { .. } => return false,
            Event::KeyDown {
                keycode: Some(Keycode::Escape),
                ..
            } => return false,
            Event::KeyDown {
                keycode: Some(Keycode::Up),
                repeat: false,
                ..
            } => {
                sim.try_spawn(Direction::South);
            }
            Event::KeyDown {
                keycode: Some(Keycode::Down),
                repeat: false,
                ..
            } => {
                sim.try_spawn(Direction::North);
            }
            Event::KeyDown {
                keycode: Some(Keycode::Right),
                repeat: false,
                ..
            } => {
                sim.try_spawn(Direction::West);
            }
            Event::KeyDown {
                keycode: Some(Keycode::Left),
                repeat: false,
                ..
            } => {
                sim.try_spawn(Direction::East);
            }
            Event::KeyDown {
                keycode: Some(Keycode::R),
                repeat: false,
                ..
            } => {
                sim.try_spawn_random_batch();
            }
            _ => {}
        }
    }
    true
}
