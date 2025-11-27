use std::fs;
use std::path::PathBuf;
use rfd::FileDialog;

#[derive(Debug, Clone)]
pub struct RomEntry {
    pub path: String,
    pub title: String,
}

pub enum MenuState {
    MainMenu,
    RomLibrary,
    Settings,
    Playing(String), // ROM path
}

pub struct Menu {
    pub state: MenuState,
    pub selected_index: usize,
    pub rom_folder: Option<PathBuf>,
    pub rom_list: Vec<RomEntry>,
}

impl Menu {
    pub fn new() -> Self {
        let rom_folder = get_rom_folder_config();
        let rom_list = if let Some(ref folder) = rom_folder {
            scan_roms(folder)
        } else {
            Vec::new()
        };

        Self {
            state: MenuState::MainMenu,
            selected_index: 0,
            rom_folder,
            rom_list,
        }
    }

    pub fn get_main_menu_items(&self) -> Vec<&str> {
        vec!["Play Game", "Settings", "Exit"]
    }

    pub fn get_settings_items(&self) -> Vec<String> {
        vec![
            format!("ROM Folder: {}", self.rom_folder.as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| "Not Set".to_string())),
            "Back".to_string(),
        ]
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self, max_items: usize) {
        if self.selected_index < max_items.saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    pub fn select(&mut self) -> Option<String> {
        match &self.state {
            MenuState::MainMenu => {
                match self.selected_index {
                    0 => {
                        // Play Game
                        if self.rom_list.is_empty() {
                            // No ROMs configured, show settings
                            self.state = MenuState::Settings;
                            self.selected_index = 0;
                            None
                        } else {
                            self.state = MenuState::RomLibrary;
                            self.selected_index = 0;
                            None
                        }
                    }
                    1 => {
                        // Settings
                        self.state = MenuState::Settings;
                        self.selected_index = 0;
                        None
                    }
                    2 => {
                        // Exit
                        Some("EXIT".to_string())
                    }
                    _ => None,
                }
            }
            MenuState::RomLibrary => {
                if self.selected_index < self.rom_list.len() {
                    let rom_path = self.rom_list[self.selected_index].path.clone();
                    self.state = MenuState::Playing(rom_path.clone());
                    Some(rom_path)
                } else {
                    // Back button
                    self.state = MenuState::MainMenu;
                    self.selected_index = 0;
                    None
                }
            }
            MenuState::Settings => {
                if self.selected_index == 0 {
                    // Choose ROM folder
                    if let Some(folder) = FileDialog::new()
                        .set_title("Select ROM Folder")
                        .pick_folder()
                    {
                        save_rom_folder_config(&folder);
                        self.rom_folder = Some(folder.clone());
                        self.rom_list = scan_roms(&folder);
                    }
                    None
                } else {
                    // Back
                    self.state = MenuState::MainMenu;
                    self.selected_index = 0;
                    None
                }
            }
            MenuState::Playing(_) => None,
        }
    }

    pub fn back(&mut self) {
        match &self.state {
            MenuState::RomLibrary | MenuState::Settings => {
                self.state = MenuState::MainMenu;
                self.selected_index = 0;
            }
            MenuState::Playing(_) => {
                self.state = MenuState::RomLibrary;
                self.selected_index = 0;
            }
            _ => {}
        }
    }
}

fn get_config_dir() -> PathBuf {
    let mut path = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("gbemu");
    fs::create_dir_all(&path).ok();
    path
}

fn get_rom_folder_config() -> Option<PathBuf> {
    let mut path = get_config_dir();
    path.push("rom_folder.txt");

    fs::read_to_string(path)
        .ok()
        .and_then(|s| {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                let path = PathBuf::from(trimmed);
                if path.exists() {
                    Some(path)
                } else {
                    None
                }
            }
        })
}

fn save_rom_folder_config(folder: &PathBuf) {
    let mut path = get_config_dir();
    path.push("rom_folder.txt");
    let _ = fs::write(path, folder.to_string_lossy().as_bytes());
}

fn scan_roms(folder: &PathBuf) -> Vec<RomEntry> {
    let mut roms = Vec::new();

    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_file() {
                    if let Some(path) = entry.path().to_str() {
                        let path_lower = path.to_lowercase();
                        if path_lower.ends_with(".gb") || path_lower.ends_with(".dmg") || path_lower.ends_with(".zip") {
                            let title = entry.file_name()
                                .to_string_lossy()
                                .to_string();
                            roms.push(RomEntry {
                                path: path.to_string(),
                                title,
                            });
                        }
                    }
                }
            }
        }
    }

    roms.sort_by(|a, b| a.title.cmp(&b.title));
    roms
}
