use gb_core::cpu::Cpu;
use gb_core::io::Buttons;
use gb_core::utils::{SCREEN_HEIGHT, SCREEN_WIDTH};
use js_sys::Uint8Array;
use wasm_bindgen::prelude::*;
use wasm_bindgen::Clamped;

use web_sys::{AudioContext, CanvasRenderingContext2d, HtmlCanvasElement, ImageData, KeyboardEvent};

#[wasm_bindgen]
pub struct GB {
    cpu: Cpu,
    ctx: CanvasRenderingContext2d,
    audio_ctx: AudioContext,
    next_audio_time: f64,
}

#[wasm_bindgen]
impl GB {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<GB, JsValue> {
        let cpu = Cpu::new();

        let document = web_sys::window().unwrap().document().unwrap();
        let canvas = document.get_element_by_id("canvas").unwrap();
        let canvas: HtmlCanvasElement = canvas
            .dyn_into::<HtmlCanvasElement>()
            .map_err(|_| ())
            .unwrap();

        let ctx = canvas
            .get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();

        // Initialize Web Audio API
        let audio_ctx = AudioContext::new()?;

        let gb = GB {
            cpu,
            ctx,
            audio_ctx,
            next_audio_time: 0.0,
        };
        Ok(gb)
    }

    #[wasm_bindgen]
    pub fn load_rom(&mut self, data: Uint8Array) {
        let mut rom: Vec<u8> = Vec::new();

        for i in 0..data.byte_length() {
            rom.push(data.get_index(i));
        }

        self.cpu.load_rom(&rom);
    }

    #[wasm_bindgen]
    pub fn tick(&mut self) -> bool {
        self.cpu.tick()
    }

    #[wasm_bindgen]
    pub fn get_title(&self) -> String {
        self.cpu.get_title().to_string()
    }

    #[wasm_bindgen]
    pub fn draw_screen(&mut self) {
        let mut framebuffer = self.cpu.render();
        let img_data = ImageData::new_with_u8_clamped_array_and_sh(Clamped(&mut framebuffer), SCREEN_WIDTH as u32, SCREEN_HEIGHT as u32).unwrap();
        self.ctx.put_image_data(&img_data, 0.0, 0.0).unwrap();
    }

    #[wasm_bindgen]
    pub fn queue_audio(&mut self) -> Result<(), JsValue> {
        let audio_buffer = self.cpu.get_audio_buffer();
        if audio_buffer.is_empty() {
            return Ok(());
        }

        // Initialize next_audio_time if this is first call
        if self.next_audio_time == 0.0 {
            self.next_audio_time = self.audio_ctx.current_time();
        }

        let sample_rate = self.audio_ctx.sample_rate();
        let num_samples = audio_buffer.len() as u32;

        // Create audio buffer
        let buffer = self.audio_ctx.create_buffer(2, num_samples, sample_rate)?;

        // Separate left and right channels
        let mut left_channel = Vec::with_capacity(audio_buffer.len());
        let mut right_channel = Vec::with_capacity(audio_buffer.len());
        for (left, right) in audio_buffer {
            left_channel.push(*left);
            right_channel.push(*right);
        }

        // Copy data to audio buffer
        buffer.copy_to_channel(&left_channel, 0)?;
        buffer.copy_to_channel(&right_channel, 1)?;

        // Create source node and schedule for continuous playback
        let source = self.audio_ctx.create_buffer_source()?;
        source.set_buffer(Some(&buffer));
        source.connect_with_audio_node(&self.audio_ctx.destination())?;

        // Schedule for continuous playback
        let current_time = self.audio_ctx.current_time();
        let start_time = if self.next_audio_time < current_time {
            current_time  // Catch up if we're behind
        } else {
            self.next_audio_time
        };

        source.start_with_when(start_time)?;

        // Update next scheduled time
        let duration = num_samples as f64 / sample_rate as f64;
        self.next_audio_time = start_time + duration;

        // Don't let scheduling get too far ahead (prevents excessive lag)
        const MAX_AUDIO_AHEAD: f64 = 0.1;  // 100ms
        if self.next_audio_time > current_time + MAX_AUDIO_AHEAD {
            self.next_audio_time = current_time + MAX_AUDIO_AHEAD;
        }

        // Clear the buffer
        self.cpu.clear_audio_buffer();

        Ok(())
    }

    #[wasm_bindgen]
    pub fn press_button(&mut self, event: KeyboardEvent, pressed: bool) {
        let key = event.key();
        if let Some(button) = key2btn(&key) {
            self.cpu.press_button(button, pressed);
        }
    }
}


fn key2btn(key: &str) -> Option<Buttons> {
    match key {
        "ArrowDown" =>    { Some(Buttons::Down)   },
        "ArrowUp" =>      { Some(Buttons::Up)     },
        "ArrowRight" =>   { Some(Buttons::Right)  },
        "ArrowLeft" =>    { Some(Buttons::Left)   },
        "Enter" =>        { Some(Buttons::Start)  },
        "Backspace" =>    { Some(Buttons::Select) },
        "x" =>            { Some(Buttons::A)      },
        "z" =>            { Some(Buttons::B)      },
        _ =>              { None                  }
    }
}