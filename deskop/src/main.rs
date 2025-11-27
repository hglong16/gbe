mod debug;
mod menu;
mod ui;

use crate::debug::Debugger;
use crate::menu::{Menu, MenuState};

use gb_core::cpu::Cpu;
use gb_core::io::Buttons;
use gb_core::utils::{SCREEN_HEIGHT, SCREEN_WIDTH, DISPLAY_BUFFER};

use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use std::fs::{File, OpenOptions};
use std::io::prelude::*;
use std::io::Read;
use std::process::exit;
use std::time::{Duration, Instant};

const SCALE: u32 = 3;
const WINDOW_WIDTH: u32 = (SCREEN_WIDTH as u32) * SCALE;
const WINDOW_HEIGHT: u32 = (SCREEN_HEIGHT as u32) * SCALE;

// GameBoy native timing (not 60Hz!)
const TARGET_FPS: f64 = 59.7275;
const FRAME_DURATION: Duration = Duration::from_nanos((1_000_000_000.0 / TARGET_FPS) as u64);

fn main() {
    // Initialize SDL first
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let ttf_context = sdl2::ttf::init().unwrap();
    let mut events = sdl_context.event_pump().unwrap();

    // Create window for menu
    let window = video_subsystem.window("GameBoy Emulator", WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered().build().unwrap();
    let mut canvas = window.into_canvas().build().unwrap();
    let texture_creator = canvas.texture_creator();

    // Initialize UI and menu
    let ui_renderer = ui::UiRenderer::new(&ttf_context);
    let mut menu = Menu::new();

    // Main application loop
    'mainloop: loop {
        match &menu.state {
            MenuState::Playing(rom_path) => {
                // Start emulation
                if let Some(should_exit) = run_game(&sdl_context, &mut events, rom_path.clone()) {
                    if should_exit {
                        break 'mainloop;
                    }
                }
                // Return to menu after game ends
                menu.back();
                // Reset window title
                canvas.window_mut().set_title("GameBoy Emulator").ok();
            }
            _ => {
                // Render menu
                ui_renderer.render_menu(&mut canvas, &texture_creator, &menu, WINDOW_WIDTH, WINDOW_HEIGHT);

                // Handle menu input
                for event in events.poll_iter() {
                    match event {
                        Event::Quit{..} => {
                            break 'mainloop;
                        },
                        Event::KeyDown{keycode: Some(Keycode::Escape), ..} => {
                            menu.back();
                        },
                        Event::KeyDown{keycode: Some(Keycode::Up), ..} => {
                            menu.move_up();
                        },
                        Event::KeyDown{keycode: Some(Keycode::Down), ..} => {
                            let max_items = match &menu.state {
                                MenuState::MainMenu => menu.get_main_menu_items().len(),
                                MenuState::RomLibrary => menu.rom_list.len() + 1, // +1 for back
                                MenuState::Settings => menu.get_settings_items().len(),
                                _ => 0,
                            };
                            menu.move_down(max_items);
                        },
                        Event::KeyDown{keycode: Some(Keycode::Return), ..} => {
                            if let Some(action) = menu.select() {
                                if action == "EXIT" {
                                    break 'mainloop;
                                }
                                // If action is a ROM path, it will be handled by state change
                            }
                        },
                        _ => {}
                    }
                }

                std::thread::sleep(Duration::from_millis(16)); // ~60 FPS for menu
            }
        }
    }
}

fn run_game(sdl_context: &sdl2::Sdl, events: &mut sdl2::EventPump, rom_path: String) -> Option<bool> {
    let mut gbd = Debugger::new();
    let mut gb = Cpu::new();

    let rom = load_rom(&rom_path);
    gb.load_rom(&rom);
    load_battery_save(&mut gb, &rom_path);
    let title = gb.get_title();

    // Create game window
    let video_subsystem = sdl_context.video().unwrap();
    let window = video_subsystem.window(title, WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered().build().unwrap();
    let mut canvas = window.into_canvas().build().unwrap();

    // Initialize audio
    let audio_subsystem = sdl_context.audio().unwrap();
    let audio_spec = AudioSpecDesired {
        freq: Some(48000),
        channels: Some(2),
        samples: Some(1024),
    };
    let audio_queue: AudioQueue<f32> = audio_subsystem.open_queue(None, &audio_spec).unwrap();
    audio_queue.resume();
    loop {
        let frame_start = Instant::now();

        for event in events.poll_iter() {
            match event {
                Event::Quit{..} => {
                    return Some(true); // Exit application
                },
                Event::KeyDown{keycode: Some(Keycode::Escape), ..} => {
                    return Some(false); // Return to menu
                },
                Event::KeyDown{keycode: Some(Keycode::Space), ..} => {
                    gbd.set_debugging(true);
                },
                Event::KeyDown{keycode: Some(Keycode::F5), ..} => {
                    if let Err(e) = save_state(&gb, &rom_path) {
                        eprintln!("Failed to save state: {}", e);
                    }
                },
                Event::KeyDown{keycode: Some(Keycode::F9), ..} => {
                    if let Err(e) = load_state(&mut gb, &rom_path) {
                        eprintln!("Failed to load state: {}", e);
                    }
                },
                Event::KeyDown{keycode: Some(keycode), ..} => {
                    if let Some(button) = key2btn(keycode) {
                        gb.press_button(button, true);
                    }
                },
                Event::KeyUp{keycode: Some(keycode), ..} => {
                    if let Some(button) = key2btn(keycode) {
                        gb.press_button(button, false);
                    }
                },
                _ => {}
            }
        }

        tick_until_draw(&mut gb, &mut gbd, &rom_path);
        let frame = gb.render();
        draw_screen(&frame, &mut canvas);

        // Audio
        let audio_buffer = gb.get_audio_buffer();
        if !audio_buffer.is_empty() {
            let queued_samples = audio_queue.size() / (2 * std::mem::size_of::<f32>() as u32);
            const MAX_QUEUED_SAMPLES: u32 = 4096;

            if queued_samples < MAX_QUEUED_SAMPLES {
                let mut samples = Vec::with_capacity(audio_buffer.len() * 2);
                for (left, right) in audio_buffer {
                    samples.push(*left);
                    samples.push(*right);
                }
                audio_queue.queue_audio(&samples).unwrap();
            }
            gb.clear_audio_buffer();
        }

        let elapsed = frame_start.elapsed();
        if elapsed < FRAME_DURATION {
            std::thread::sleep(FRAME_DURATION - elapsed);
        }
    }
}

fn draw_screen(data: &[u8], canvas: &mut Canvas<Window>) {
    for i in (0..DISPLAY_BUFFER).step_by(4) {
        canvas.set_draw_color(Color::RGB(data[i], data[i + 1], data[i + 2]));
        let pixel = i / 4;
        let x = (pixel % SCREEN_WIDTH) as u32;
        let y = (pixel / SCREEN_WIDTH) as u32;

        let rect = Rect::new((x * SCALE) as i32, (y * SCALE) as i32, SCALE, SCALE);
        canvas.fill_rect(rect).unwrap();
    }
    canvas.present();
}

fn key2btn(key: Keycode) -> Option<Buttons> {
    match key {
        Keycode::Down =>        { Some(Buttons::Down)   },
        Keycode::Up =>          { Some(Buttons::Up)     },
        Keycode::Left =>        { Some(Buttons::Left)   },
        Keycode::Right =>       { Some(Buttons::Right)  },
        Keycode::Return =>      { Some(Buttons::Start)  },
        Keycode::Backspace =>   { Some(Buttons::Select) },
        Keycode::X =>           { Some(Buttons::A)      },
        Keycode::Z =>           { Some(Buttons::B)      },
        _ =>                    { None                  }
    }
}

fn load_battery_save(gb: &mut Cpu, gamename: &str) {
    if gb.has_battery() {
        let mut battery_data: Vec<u8> = Vec::new();
        let mut filename = gamename.to_owned();
        filename.push_str(".sav");

        let f = OpenOptions::new().read(true).open(filename);
        if f.is_ok() {
            f.unwrap().read_to_end(&mut battery_data).expect("Error reading save file");
            gb.set_battery_data(&battery_data);
        }
    }
}

fn load_rom(path: &str) -> Vec<u8> {
    let mut buffer: Vec<u8> = Vec::new();

    let mut f = File::open(path).expect("Error opening ROM file");
    f.read_to_end(&mut buffer).expect("Error loading ROM");
    buffer
}

fn tick_until_draw(gb: &mut Cpu, gbd: &mut Debugger, gamename: &str) {
    loop {
        let render = gb.tick();

        gbd.check_exec_breakpoints(gb.get_pc());
        if let Some(addr) = gb.get_read() {
            gbd.check_read_breakpoints(addr);
        }
        if let Some(addr) = gb.get_write() {
            gbd.check_write_breakpoints(addr);
        }
        if gbd.is_debugging() {
            gbd.print_info();
            let quit = gbd.debugloop(gb);
            if quit {
                exit(0);
            }
        }

        if render {
            break;
        }
    }

    if gb.is_battery_dirty() {
        write_battery_save(gb, &gamename);
    }
}

fn save_state(gb: &Cpu, rom_path: &str) -> std::io::Result<()> {
    // Simple save state: just save battery RAM if available
    // Full state would need CPU/PPU/APU serialization
    if gb.has_battery() {
        let state_path = format!("{}.state", rom_path);
        let battery_data = gb.get_battery_data();
        std::fs::write(state_path, battery_data)?;
        println!("✓ State saved to {}.state", rom_path);
    } else {
        println!("⚠ No battery save to snapshot");
    }
    Ok(())
}

fn load_state(gb: &mut Cpu, rom_path: &str) -> std::io::Result<()> {
    let state_path = format!("{}.state", rom_path);
    let data = std::fs::read(&state_path)?;
    gb.set_battery_data(&data);
    println!("✓ State loaded from {}.state", rom_path);
    Ok(())
}

fn write_battery_save(gb: &mut Cpu, gamename: &str) {
    if gb.has_battery() {
        let battery_data = gb.get_battery_data();
        let mut filename = gamename.to_owned();
        filename.push_str(".sav");

        let mut file = OpenOptions::new().write(true).create(true).open(filename).expect("Error opening save file");
        file.write(battery_data).unwrap();
        gb.clean_battery();
    }
}