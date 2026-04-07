mod chip8;
mod platform;

use std::time::Instant;

use chip8::{Chip8, VIDEO_HEIGHT, VIDEO_WIDTH};
use platform::Platform;

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!(
            "Usage: {} <Scale> <Delay> <ROM>",
            args.first().map(String::as_str).unwrap_or("emulador-chip-8")
        );
        std::process::exit(1);
    }

    let video_scale: u32 = args[1]
        .parse()
        .map_err(|_| format!("invalid Scale: {}", args[1]))?;
    let cycle_delay_ms: f64 = args[2]
        .parse()
        .map_err(|_| format!("invalid Delay: {}", args[2]))?;
    let rom_path = &args[3];

    let mut platform = Platform::new(
        "CHIP-8 Emulator",
        VIDEO_WIDTH as u32 * video_scale,
        VIDEO_HEIGHT as u32 * video_scale,
        VIDEO_WIDTH as u32,
        VIDEO_HEIGHT as u32,
    )?;

    let mut chip8 = Chip8::new();
    chip8.load_room(rom_path);

    let mut last_cycle_time = Instant::now();
    let mut quit = false;

    while !quit {
        quit = platform.process_input(&mut chip8.keypad)?;

        let now = Instant::now();
        let dt_ms = now
            .duration_since(last_cycle_time)
            .as_secs_f64()
            * 1000.0;

        if dt_ms > cycle_delay_ms {
            last_cycle_time = now;

            chip8.cycle();
            platform.update(&chip8.video)?;
        }
    }

    Ok(())
}
