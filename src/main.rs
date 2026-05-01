mod input;
mod render;
mod simulation;

use std::time::{Duration, Instant};

use sdl2::messagebox::{show_simple_message_box, MessageBoxFlag};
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

    let summary = stats_summary(&sim);
    show_simple_message_box(
        MessageBoxFlag::INFORMATION,
        "Simulation statistics",
        &summary,
        Some(canvas.window()),
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

fn stats_summary(sim: &Intersection) -> String {
    let stats = &sim.stats;
    let min_velocity = if stats.min_velocity == f32::MAX {
        0.0
    } else {
        stats.min_velocity
    };

    format!(
        "Max number of vehicles that passed the intersection: {}\n\
         Vehicles generated: {}\n\
         Max velocity: {:.2}\n\
         Min velocity: {:.2}\n\
         Max time that took the vehicle to pass the intersection: {}\n\
         Min time that took the vehicle to pass the intersection: {}\n\
         Close calls: {}\n\
         Highest lane congestion: {}",
        stats.passed,
        stats.spawned,
        stats.max_velocity,
        min_velocity,
        format_time(stats.max_pass_time_frames),
        format_time(stats.min_pass_time_frames),
        stats.close_calls,
        stats.max_lane_queue,
    )
}

fn format_time(frames: Option<u32>) -> String {
    match frames {
        Some(frames) => format!("{:.2}s", frames as f32 * 0.016),
        None => "n/a".to_string(),
    }
}
