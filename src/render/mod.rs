use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::simulation::intersection::{Intersection, CENTER_X, CENTER_Y, HEIGHT, STOP_OFFSET, WIDTH};
use crate::simulation::types::{Direction, LightColor};

pub fn draw(canvas: &mut Canvas<Window>, sim: &Intersection) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(25, 120, 25));
    canvas.clear();

    draw_roads(canvas)?;
    draw_lights(canvas, sim)?;
    draw_vehicles(canvas, sim)?;

    canvas.present();
    Ok(())
}

fn draw_roads(canvas: &mut Canvas<Window>) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(50, 50, 50));

    let vertical = Rect::new((CENTER_X as i32) - 55, 0, 110, HEIGHT as u32);
    let horizontal = Rect::new(0, (CENTER_Y as i32) - 55, WIDTH as u32, 110);

    canvas.fill_rect(vertical)?;
    canvas.fill_rect(horizontal)?;
    Ok(())
}

fn draw_lights(canvas: &mut Canvas<Window>, sim: &Intersection) -> Result<(), String> {
    let lights = [
        (Direction::North, (CENTER_X as i32 + 26, (CENTER_Y - STOP_OFFSET) as i32 - 10)),
        (Direction::South, (CENTER_X as i32 - 42, (CENTER_Y + STOP_OFFSET) as i32 - 10)),
        (Direction::East, ((CENTER_X + STOP_OFFSET) as i32 - 10, CENTER_Y as i32 + 26)),
        (Direction::West, ((CENTER_X - STOP_OFFSET) as i32 - 10, CENTER_Y as i32 - 42)),
    ];

    for (dir, (x, y)) in lights {
        let c = match sim.traffic.light_for(dir) {
            LightColor::Red => Color::RGB(220, 40, 40),
            LightColor::Green => Color::RGB(40, 220, 40),
        };
        canvas.set_draw_color(c);
        canvas.fill_rect(Rect::new(x, y, 16, 16))?;
    }

    Ok(())
}

fn draw_vehicles(canvas: &mut Canvas<Window>, sim: &Intersection) -> Result<(), String> {
    for v in &sim.vehicles {
        draw_car(canvas, v.x as i32, v.y as i32, v.from, v.color())?;
    }
    Ok(())
}

fn draw_car(
    canvas: &mut Canvas<Window>,
    x: i32,
    y: i32,
    dir: Direction,
    body_color: Color,
) -> Result<(), String> {
    let (body_w, body_h, hood_w, hood_h) = match dir {
        Direction::North | Direction::South => (12, 22, 8, 6),
        Direction::East | Direction::West => (22, 12, 6, 8),
    };

    let body = Rect::new(x - body_w / 2, y - body_h / 2, body_w as u32, body_h as u32);

    canvas.set_draw_color(body_color);
    canvas.fill_rect(body)?;

    let windshield_color = Color::RGB(180, 220, 255);
    canvas.set_draw_color(windshield_color);

    let hood = match dir {
        Direction::North => Rect::new(x - hood_w / 2, y + body_h / 2 - hood_h - 1, hood_w as u32, hood_h as u32),
        Direction::South => Rect::new(x - hood_w / 2, y - body_h / 2 + 1, hood_w as u32, hood_h as u32),
        Direction::East => Rect::new(x - body_w / 2 + 1, y - hood_h / 2, hood_w as u32, hood_h as u32),
        Direction::West => Rect::new(x + body_w / 2 - hood_w - 1, y - hood_h / 2, hood_w as u32, hood_h as u32),
    };
    canvas.fill_rect(hood)?;

    let wheel_color = Color::RGB(30, 30, 30);
    canvas.set_draw_color(wheel_color);

    let wheels: [Rect; 4] = match dir {
        Direction::North | Direction::South => [
            Rect::new(x - body_w / 2 - 2, y - body_h / 2 + 2, 2, 5),
            Rect::new(x + body_w / 2, y - body_h / 2 + 2, 2, 5),
            Rect::new(x - body_w / 2 - 2, y + body_h / 2 - 7, 2, 5),
            Rect::new(x + body_w / 2, y + body_h / 2 - 7, 2, 5),
        ],
        Direction::East | Direction::West => [
            Rect::new(x - body_w / 2 + 2, y - body_h / 2 - 2, 5, 2),
            Rect::new(x + body_w / 2 - 7, y - body_h / 2 - 2, 5, 2),
            Rect::new(x - body_w / 2 + 2, y + body_h / 2, 5, 2),
            Rect::new(x + body_w / 2 - 7, y + body_h / 2, 5, 2),
        ],
    };

    for w in wheels {
        canvas.fill_rect(w)?;
    }

    Ok(())
}
