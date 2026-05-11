use chipchip_core::ChipChip;
use macroquad::prelude::*;

fn config() -> Conf {
    Conf {
        window_title: "ChipChip".to_owned(),
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(config)]
async fn main() {
    let mut zoom: f32 = 10.;

    let mut emulator = ChipChip::new();

    // Load the ROM
    let rom = std::fs::read("../1-chip8-logo.ch8").unwrap();
    // let rom = std::fs::read("../IBM Logo.ch8").unwrap();

    emulator.load(rom);

    loop {
        clear_background(WHITE);

        if is_key_pressed(KeyCode::Space) {
            emulator.tick();
        }

        let wheel = mouse_wheel().1;
        if wheel > 0. {
            zoom += 1.;
        } else if wheel < 0. && zoom > 1. {
            zoom -= 1.;
        }

        let sw = screen_width();
        let sh = screen_height();

        let scale = f32::min(sw / 64., sh / 32.) * (zoom / 10.);

        let camera = Camera2D {
            target: vec2(32., 16.),
            zoom: vec2((2. / sw) * scale, (2. / sh) * scale),
            ..Default::default()
        };

        set_camera(&camera);

        for y in 0..32 {
            for x in 0..64 {
                let is_white = emulator.display[y * 64 + x];
                draw_rectangle(
                    x as f32,
                    y as f32,
                    1.,
                    1.,
                    if is_white { WHITE } else { BLACK },
                );
            }
        }

        set_default_camera();
        draw_text(&format!("Zoom: {}x", zoom), 10.0, 20.0, 20.0, GREEN);
        draw_text(&format!("PC: {}", emulator.pc), 10.0, 40.0, 20.0, GREEN);

        next_frame().await
    }
}
