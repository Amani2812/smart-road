mod input;
mod render;
mod simulation;

use std::time::{Duration, Instant};

use simulation::intersection::{Intersection, HEIGHT, WIDTH};

fn main() -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;

    let window = video
        .window("Road Intersection Simulation", WIDTH as u32, HEIGHT as u32)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;

    let mut event_pump = sdl.event_pump()?;
    let mut sim = Intersection::new();

    let mut last = Instant::now();
    let target_frame = Duration::from_millis(16);

    'running: loop {
        if !input::handle_events(&mut event_pump, &mut sim) {
            break 'running;
        }

        sim.update();
        render::draw(&mut canvas, &sim)?;

        let elapsed = last.elapsed();
        if elapsed < target_frame {
            std::thread::sleep(target_frame - elapsed);
        }
        last = Instant::now();
    }

    Ok(())
}
