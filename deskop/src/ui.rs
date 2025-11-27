use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, TextureCreator};
use sdl2::ttf::{Font, Sdl2TtfContext};
use sdl2::video::{Window, WindowContext};

use crate::menu::{Menu, MenuState};

const BG_COLOR: Color = Color::RGB(32, 32, 48);
const TEXT_COLOR: Color = Color::RGB(220, 220, 220);
const SELECTED_COLOR: Color = Color::RGB(255, 140, 0);  // Orange color
const TITLE_COLOR: Color = Color::RGB(255, 200, 100);

pub struct UiRenderer<'a> {
    pub font: Font<'a, 'static>,
    pub font_small: Font<'a, 'static>,
}

impl<'a> UiRenderer<'a> {
    pub fn new(ttf_context: &'a Sdl2TtfContext) -> Self {
        // Try to load system font, fallback to any available font
        let font = ttf_context
            .load_font("/System/Library/Fonts/Helvetica.ttc", 24)
            .or_else(|_| ttf_context.load_font("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 24))
            .or_else(|_| ttf_context.load_font("C:\\Windows\\Fonts\\arial.ttf", 24))
            .expect("Failed to load font! Please install a system font.");

        let font_small = ttf_context
            .load_font("/System/Library/Fonts/Helvetica.ttc", 12)
            .or_else(|_| ttf_context.load_font("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 12))
            .or_else(|_| ttf_context.load_font("C:\\Windows\\Fonts\\arial.ttf", 12))
            .expect("Failed to load font! Please install a system font.");

        Self { font, font_small }
    }

    pub fn render_menu(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, menu: &Menu, window_width: u32, window_height: u32) {
        // Clear background
        canvas.set_draw_color(BG_COLOR);
        canvas.clear();

        match &menu.state {
            MenuState::MainMenu => self.render_main_menu(canvas, texture_creator, menu, window_width, window_height),
            MenuState::RomLibrary => self.render_rom_library(canvas, texture_creator, menu, window_width, window_height),
            MenuState::Settings => self.render_settings(canvas, texture_creator, menu, window_width, window_height),
            MenuState::Playing(_) => {} // Game is rendering
        }

        canvas.present();
    }

    fn render_main_menu(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, menu: &Menu, width: u32, height: u32) {
        // Title
        self.draw_title(canvas, texture_creator, "GameBoy Emulator", width, 50);

        // Menu items
        let items = menu.get_main_menu_items();
        let start_y = height / 2 - 60;

        for (i, item) in items.iter().enumerate() {
            let y = start_y + (i as u32 * 50);
            let is_selected = i == menu.selected_index;
            self.draw_menu_item(canvas, texture_creator, item, width / 2, y, is_selected, false);
        }

        // Instructions
        self.draw_text(canvas, texture_creator, "Use ↑↓ to navigate, Enter to select", width / 2, height - 50, TEXT_COLOR, true);
    }

    fn render_rom_library(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, menu: &Menu, width: u32, height: u32) {
        // Title
        self.draw_title(canvas, texture_creator, "Select Game", width, 30);

        if menu.rom_list.is_empty() {
            self.draw_text(canvas, texture_creator, "No ROMs found!", width / 2, height / 2, TEXT_COLOR, false);
            self.draw_text(canvas, texture_creator, "Go to Settings to choose ROM folder", width / 2, height / 2 + 30, TEXT_COLOR, true);
            self.draw_text(canvas, texture_creator, "Press ESC to go back", width / 2, height - 40, TEXT_COLOR, true);
            return;
        }

        // Layout: Left side = game list, Right side = info panel
        let left_width = width * 2 / 3;  // 2/3 for game list
        let right_x = left_width + 20;   // Info panel starts here

        // ROM list (scrollable) - LEFT ALIGNED
        let visible_items = 8;  // Reduced to avoid overlap
        let start_index = if menu.selected_index >= visible_items {
            menu.selected_index - visible_items + 1
        } else {
            0
        };
        let end_index = (start_index + visible_items).min(menu.rom_list.len());

        let start_y = 80;
        let left_x = 30;  // Left margin
        for i in start_index..end_index {
            let y = start_y + ((i - start_index) as u32 * 30);
            let is_selected = i == menu.selected_index;
            self.draw_text_left_aligned(canvas, texture_creator, &menu.rom_list[i].title, left_x, y,
                if is_selected { SELECTED_COLOR } else { TEXT_COLOR }, true);
        }

        // Back option - LEFT ALIGNED
        let back_y = start_y + (visible_items as u32 * 30) + 20;
        let is_back_selected = menu.selected_index == menu.rom_list.len();
        self.draw_text_left_aligned(canvas, texture_creator, "Back", left_x, back_y,
            if is_back_selected { SELECTED_COLOR } else { TEXT_COLOR }, false);

        // Info panel - RIGHT SIDE
        if menu.selected_index < menu.rom_list.len() {
            let selected_rom = &menu.rom_list[menu.selected_index];

            // Info box background
            canvas.set_draw_color(Color::RGBA(100, 100, 120, 30));
            let info_rect = Rect::new(right_x as i32, 80, width - right_x - 20, 200);
            canvas.fill_rect(info_rect).ok();
            canvas.set_draw_color(Color::RGBA(100, 100, 120, 100));
            canvas.draw_rect(info_rect).ok();

            // Display info
            self.draw_text_left_aligned(canvas, texture_creator, "Information", right_x + 10, 90, TITLE_COLOR, true);
            self.draw_text_left_aligned(canvas, texture_creator, &format!("Name: {}", selected_rom.title), right_x + 10, 120, TEXT_COLOR, true);
            self.draw_text_left_aligned(canvas, texture_creator, &format!("Path: {}", selected_rom.path), right_x + 10, 140, TEXT_COLOR, true);
        }

        // Footer
        let footer_y = height - 30;
        canvas.set_draw_color(Color::RGBA(50, 50, 70, 100));
        canvas.draw_line((0, footer_y as i32 - 10), (width as i32, footer_y as i32 - 10)).ok();

        let footer_text = format!("{} ROMs | UP/DOWN Navigate | ENTER Select | ESC Back", menu.rom_list.len());
        self.draw_text(canvas, texture_creator, &footer_text, width / 2, footer_y, TEXT_COLOR, true);
    }

    fn render_settings(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, menu: &Menu, width: u32, height: u32) {
        // Title
        self.draw_title(canvas, texture_creator, "Settings", width, 50);

        // Settings items
        let items = menu.get_settings_items();
        let start_y = height / 2 - 60;

        for (i, item) in items.iter().enumerate() {
            let y = start_y + (i as u32 * 50);
            let is_selected = i == menu.selected_index;
            self.draw_menu_item(canvas, texture_creator, item, width / 2, y, is_selected, false);
        }

        // Instructions
        self.draw_text(canvas, texture_creator, "Enter to change | ESC to go back", width / 2, height - 50, TEXT_COLOR, true);
    }

    fn draw_title(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, text: &str, width: u32, y: u32) {
        self.draw_text(canvas, texture_creator, text, width / 2, y, TITLE_COLOR, false);

        // Underline
        let text_width = (text.len() as u32 * 12) / 2;
        let x_start = (width / 2).saturating_sub(text_width);
        let x_end = (width / 2) + text_width;
        canvas.set_draw_color(TITLE_COLOR);
        canvas.draw_line((x_start as i32, (y + 30) as i32), (x_end as i32, (y + 30) as i32)).ok();
    }

    fn draw_menu_item(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, text: &str, x: u32, y: u32, selected: bool, small: bool) {
        let color = if selected { SELECTED_COLOR } else { TEXT_COLOR };
        self.draw_text(canvas, texture_creator, text, x, y, color, small);
    }

    fn draw_text(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, text: &str, x: u32, y: u32, color: Color, small: bool) {
        let font = if small { &self.font_small } else { &self.font };

        let surface = font.render(text)
            .blended(color)
            .unwrap();

        let texture = texture_creator
            .create_texture_from_surface(&surface)
            .unwrap();

        let texture_query = texture.query();
        let text_width = texture_query.width;
        let text_height = texture_query.height;

        let x_centered = x.saturating_sub(text_width / 2);
        let y_centered = y.saturating_sub(text_height / 2);

        let target = Rect::new(x_centered as i32, y_centered as i32, text_width, text_height);
        canvas.copy(&texture, None, Some(target)).ok();
    }

    fn draw_text_left_aligned(&self, canvas: &mut Canvas<Window>, texture_creator: &TextureCreator<WindowContext>, text: &str, x: u32, y: u32, color: Color, small: bool) {
        let font = if small { &self.font_small } else { &self.font };

        let surface = font.render(text)
            .blended(color)
            .unwrap();

        let texture = texture_creator
            .create_texture_from_surface(&surface)
            .unwrap();

        let texture_query = texture.query();
        let text_width = texture_query.width;
        let text_height = texture_query.height;

        let y_centered = y.saturating_sub(text_height / 2);

        let target = Rect::new(x as i32, y_centered as i32, text_width, text_height);
        canvas.copy(&texture, None, Some(target)).ok();
    }
}
