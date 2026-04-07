use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
use sdl2::Sdl;

/// SDL window, accelerated renderer, and streaming RGBA texture — same roles as the C++ `Platform`.
pub struct Platform {
    _sdl: Sdl,
    canvas: Canvas<Window>,
    texture: Texture,
    texture_pitch: usize,
    texture_width: u32,
    texture_height: u32,
}

impl Platform {
    pub fn new(
        title: &str,
        window_width: u32,
        window_height: u32,
        texture_width: u32,
        texture_height: u32,
    ) -> Result<Self, String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;

        let window = video
            .window(title, window_width, window_height)
            .position(0, 0)
            .build()
            .map_err(|e| e.to_string())?;

        let canvas = window
            .into_canvas()
            .accelerated()
            .build()
            .map_err(|e| e.to_string())?;

        let texture_creator = canvas.texture_creator();
        let texture = texture_creator
            .create_texture_streaming(PixelFormatEnum::RGBA8888, texture_width, texture_height)
            .map_err(|e| e.to_string())?;

        let texture_pitch = (texture_width as usize)
            .checked_mul(4)
            .ok_or_else(|| "texture pitch overflow".to_string())?;

        Ok(Self {
            _sdl: sdl,
            canvas,
            texture,
            texture_pitch,
            texture_width,
            texture_height,
        })
    }

    /// Uploads pixel data (`RGBA8888` packed as `u32`, native endian) and presents the frame.
    pub fn update(&mut self, buffer: &[u32]) -> Result<(), String> {
        let expected_pixels = (self.texture_width as usize)
            .checked_mul(self.texture_height as usize)
            .ok_or("texture size overflow")?;
        if buffer.len() != expected_pixels {
            return Err(format!(
                "buffer length {} does not match texture {}×{}",
                buffer.len(),
                self.texture_width,
                self.texture_height
            ));
        }

        let byte_len = buffer
            .len()
            .checked_mul(4)
            .ok_or("buffer size overflow")?;
        let bytes = unsafe {
            std::slice::from_raw_parts(buffer.as_ptr().cast::<u8>(), byte_len)
        };

        self.texture
            .update(None, bytes, self.texture_pitch)
            .map_err(|e| e.to_string())?;

        self.canvas.clear();
        self.canvas
            .copy(&self.texture, None, None)
            .map_err(|e| e.to_string())?;
        self.canvas.present();
        Ok(())
    }

    /// Drains the event queue; updates `keys` like the C++ `ProcessInput`. Returns `true` if the app should quit.
    pub fn process_input(&mut self, keys: &mut [u8; 16]) -> Result<bool, String> {
        let mut quit = false;
        let mut pump = self._sdl.event_pump()?;

        for event in pump.poll_iter() {
            match event {
                Event::Quit { .. } => quit = true,
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    if keycode == Keycode::Escape {
                        quit = true;
                    }
                    if let Some(i) = keycode_to_chip8_index(keycode) {
                        keys[i] = 1;
                    }
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    if let Some(i) = keycode_to_chip8_index(keycode) {
                        keys[i] = 0;
                    }
                }
                _ => {}
            }
        }

        Ok(quit)
    }
}

fn keycode_to_chip8_index(keycode: Keycode) -> Option<usize> {
    Some(match keycode {
        Keycode::X => 0,
        Keycode::Num1 => 1,
        Keycode::Num2 => 2,
        Keycode::Num3 => 3,
        Keycode::Q => 4,
        Keycode::W => 5,
        Keycode::E => 6,
        Keycode::A => 7,
        Keycode::S => 8,
        Keycode::D => 9,
        Keycode::Z => 0xA,
        Keycode::C => 0xB,
        Keycode::Num4 => 0xC,
        Keycode::R => 0xD,
        Keycode::F => 0xE,
        Keycode::V => 0xF,
        _ => return None,
    })
}
