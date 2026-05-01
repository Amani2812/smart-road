use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::simulation::intersection::{
    Intersection, CENTER_X, CENTER_Y, HEIGHT, STOP_OFFSET, WIDTH,
};
use crate::simulation::types::{Direction, LightColor};

pub fn draw(canvas: &mut Canvas<Window>, sim: &Intersection) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(25, 120, 25));
    canvas.clear();

    draw_roads(canvas)?;
    draw_lights(canvas, sim)?;
    draw_vehicles(canvas, sim)?;
    draw_stats_panel(canvas, sim)?;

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
        (
            Direction::North,
            (CENTER_X as i32 + 26, (CENTER_Y - STOP_OFFSET) as i32 - 10),
        ),
        (
            Direction::South,
            (CENTER_X as i32 - 42, (CENTER_Y + STOP_OFFSET) as i32 - 10),
        ),
        (
            Direction::East,
            ((CENTER_X + STOP_OFFSET) as i32 - 10, CENTER_Y as i32 + 26),
        ),
        (
            Direction::West,
            ((CENTER_X - STOP_OFFSET) as i32 - 10, CENTER_Y as i32 - 42),
        ),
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
        draw_car(canvas, v.x as i32, v.y as i32, v.heading, v.color())?;
    }
    Ok(())
}

fn draw_stats_panel(canvas: &mut Canvas<Window>, sim: &Intersection) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(18, 18, 18));
    canvas.fill_rect(Rect::new(12, 12, 330, 150))?;
    canvas.set_draw_color(Color::RGB(220, 220, 220));
    canvas.draw_rect(Rect::new(12, 12, 330, 150))?;

    let min_velocity = if sim.stats.min_velocity == f32::MAX {
        0.0
    } else {
        sim.stats.min_velocity
    };

    draw_stat_row(canvas, 24, 26, "PASSED", sim.stats.passed as i32)?;
    draw_stat_row(canvas, 24, 46, "ACTIVE", sim.vehicles.len() as i32)?;
    draw_stat_row(canvas, 24, 66, "CLOSE CALLS", sim.stats.close_calls as i32)?;
    draw_stat_row(canvas, 24, 86, "MAX QUEUE", sim.stats.max_lane_queue as i32)?;
    draw_stat_row(
        canvas,
        24,
        106,
        "MAX SPEED",
        (sim.stats.max_velocity * 10.0) as i32,
    )?;
    draw_stat_row(canvas, 24, 126, "MIN SPEED", (min_velocity * 10.0) as i32)?;

    Ok(())
}

fn draw_stat_row(
    canvas: &mut Canvas<Window>,
    x: i32,
    y: i32,
    label: &str,
    value: i32,
) -> Result<(), String> {
    draw_text(canvas, x, y, label, 2, Color::RGB(180, 220, 255))?;
    draw_text(canvas, x + 168, y, ":", 2, Color::RGB(220, 220, 220))?;
    draw_text(
        canvas,
        x + 184,
        y,
        &value.to_string(),
        2,
        Color::RGB(255, 255, 255),
    )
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
        Direction::North => Rect::new(
            x - hood_w / 2,
            y + body_h / 2 - hood_h - 1,
            hood_w as u32,
            hood_h as u32,
        ),
        Direction::South => Rect::new(
            x - hood_w / 2,
            y - body_h / 2 + 1,
            hood_w as u32,
            hood_h as u32,
        ),
        Direction::East => Rect::new(
            x - body_w / 2 + 1,
            y - hood_h / 2,
            hood_w as u32,
            hood_h as u32,
        ),
        Direction::West => Rect::new(
            x + body_w / 2 - hood_w - 1,
            y - hood_h / 2,
            hood_w as u32,
            hood_h as u32,
        ),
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

fn draw_text(
    canvas: &mut Canvas<Window>,
    x: i32,
    y: i32,
    text: &str,
    scale: i32,
    color: Color,
) -> Result<(), String> {
    let mut cursor = x;
    canvas.set_draw_color(color);

    for ch in text.chars() {
        if ch == ' ' {
            cursor += 4 * scale;
            continue;
        }

        draw_char(canvas, cursor, y, ch, scale)?;
        cursor += 7 * scale;
    }

    Ok(())
}

fn draw_char(
    canvas: &mut Canvas<Window>,
    x: i32,
    y: i32,
    ch: char,
    scale: i32,
) -> Result<(), String> {
    for (row, pattern) in glyph(ch).iter().enumerate() {
        for (col, pixel) in pattern.chars().enumerate() {
            if pixel == '1' {
                canvas.fill_rect(Rect::new(
                    x + col as i32 * scale,
                    y + row as i32 * scale,
                    scale as u32,
                    scale as u32,
                ))?;
            }
        }
    }
    Ok(())
}

fn glyph(ch: char) -> [&'static str; 7] {
    match ch {
        '0' => [
            "01110", "10001", "10011", "10101", "11001", "10001", "01110",
        ],
        '1' => [
            "00100", "01100", "00100", "00100", "00100", "00100", "01110",
        ],
        '2' => [
            "01110", "10001", "00001", "00010", "00100", "01000", "11111",
        ],
        '3' => [
            "11110", "00001", "00001", "01110", "00001", "00001", "11110",
        ],
        '4' => [
            "00010", "00110", "01010", "10010", "11111", "00010", "00010",
        ],
        '5' => [
            "11111", "10000", "10000", "11110", "00001", "00001", "11110",
        ],
        '6' => [
            "01110", "10000", "10000", "11110", "10001", "10001", "01110",
        ],
        '7' => [
            "11111", "00001", "00010", "00100", "01000", "01000", "01000",
        ],
        '8' => [
            "01110", "10001", "10001", "01110", "10001", "10001", "01110",
        ],
        '9' => [
            "01110", "10001", "10001", "01111", "00001", "00001", "01110",
        ],
        'A' => [
            "01110", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'C' => [
            "01111", "10000", "10000", "10000", "10000", "10000", "01111",
        ],
        'D' => [
            "11110", "10001", "10001", "10001", "10001", "10001", "11110",
        ],
        'E' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "11111",
        ],
        'I' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "11111",
        ],
        'L' => [
            "10000", "10000", "10000", "10000", "10000", "10000", "11111",
        ],
        'M' => [
            "10001", "11011", "10101", "10101", "10001", "10001", "10001",
        ],
        'N' => [
            "10001", "11001", "10101", "10011", "10001", "10001", "10001",
        ],
        'O' => [
            "01110", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'P' => [
            "11110", "10001", "10001", "11110", "10000", "10000", "10000",
        ],
        'Q' => [
            "01110", "10001", "10001", "10001", "10101", "10010", "01101",
        ],
        'R' => [
            "11110", "10001", "10001", "11110", "10100", "10010", "10001",
        ],
        'S' => [
            "01111", "10000", "10000", "01110", "00001", "00001", "11110",
        ],
        'T' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "00100",
        ],
        'U' => [
            "10001", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'V' => [
            "10001", "10001", "10001", "10001", "10001", "01010", "00100",
        ],
        'X' => [
            "10001", "10001", "01010", "00100", "01010", "10001", "10001",
        ],
        ':' => [
            "00000", "00100", "00100", "00000", "00100", "00100", "00000",
        ],
        '-' => [
            "00000", "00000", "00000", "11111", "00000", "00000", "00000",
        ],
        _ => [
            "00000", "00000", "00000", "00000", "00000", "00000", "00000",
        ],
    }
}
