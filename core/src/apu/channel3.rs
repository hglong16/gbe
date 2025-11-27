// Channel 3: Wave Channel (custom waveform)
// Registers: NR30-NR34 (0xFF1A-0xFF1E) + Wave RAM (0xFF30-0xFF3F)

const NR30: u16 = 0xFF1A;  // DAC enable
const NR31: u16 = 0xFF1B;  // Length timer
const NR32: u16 = 0xFF1C;  // Output level
const NR33: u16 = 0xFF1D;  // Frequency low
const NR34: u16 = 0xFF1E;  // Frequency high & control

pub struct Channel3 {
    // Wave RAM - 16 bytes = 32 samples (4-bit each)
    wave_ram: [u8; 16],

    // Length timer (256 steps, not 64!)
    length_timer: u16,
    length_enabled: bool,

    // Volume (not envelope - just 4 levels)
    volume_code: u8,  // 0=mute, 1=100%, 2=50%, 3=25%

    // Frequency
    frequency: u16,
    frequency_timer: u16,

    // Playback position (0-31)
    position: u8,

    // State
    pub enabled: bool,
    dac_enabled: bool,
}

impl Channel3 {
    pub fn new() -> Self {
        Self {
            wave_ram: [0; 16],
            length_timer: 0,
            length_enabled: false,
            volume_code: 0,
            frequency: 0,
            frequency_timer: 0,
            position: 0,
            enabled: false,
            dac_enabled: false,
        }
    }

    // Wave RAM access (0xFF30-0xFF3F)
    pub fn read_wave_ram(&self, addr: u16) -> u8 {
        let index = (addr - 0xFF30) as usize;
        self.wave_ram[index]
    }

    pub fn write_wave_ram(&mut self, addr: u16, value: u8) {
        let index = (addr - 0xFF30) as usize;
        self.wave_ram[index] = value;
    }

    pub fn read_register(&self, addr: u16) -> u8 {
        match addr {
            NR30 => 0x7F | ((self.dac_enabled as u8) << 7),
            NR31 => 0xFF,  // Write-only
            NR32 => 0x9F | (self.volume_code << 5),
            NR33 => 0xFF,  // Write-only
            NR34 => 0x80 | ((self.length_enabled as u8) << 6),
            _ => 0xFF,
        }
    }

    pub fn write_register(&mut self, addr: u16, value: u8) {
        match addr {
            NR30 => {
                self.dac_enabled = (value & 0x80) != 0;
                if !self.dac_enabled {
                    self.enabled = false;
                }
            }
            NR31 => {
                self.length_timer = 256 - (value as u16);
            }
            NR32 => {
                self.volume_code = (value >> 5) & 0x03;
            }
            NR33 => {
                self.frequency = (self.frequency & 0x700) | (value as u16);
            }
            NR34 => {
                self.frequency = (self.frequency & 0xFF) | (((value & 0x07) as u16) << 8);
                self.length_enabled = (value & 0x40) != 0;

                // Trigger
                if (value & 0x80) != 0 {
                    self.trigger();
                }
            }
            _ => {}
        }
    }

    fn trigger(&mut self) {
        self.enabled = self.dac_enabled;
        if self.length_timer == 0 {
            self.length_timer = 256;
        }
        self.frequency_timer = (2048 - self.frequency) * 2;
        self.position = 0;
    }

    pub fn get_sample(&self) -> f32 {
        if !self.enabled || !self.dac_enabled {
            return 0.0;
        }

        // Read 4-bit sample from wave RAM
        let byte_index = (self.position / 2) as usize;
        let nibble = if self.position % 2 == 0 {
            // High nibble
            (self.wave_ram[byte_index] >> 4) & 0x0F
        } else {
            // Low nibble
            self.wave_ram[byte_index] & 0x0F
        };

        // Apply volume (shift-based, not envelope!)
        let shifted = match self.volume_code {
            0 => 0,            // Mute
            1 => nibble,       // 100% (no shift)
            2 => nibble >> 1,  // 50% (shift right 1)
            3 => nibble >> 2,  // 25% (shift right 2)
            _ => 0,
        };

        // Convert 0-15 to bipolar -1.0 to +1.0 (centered at 0)
        (shifted as f32 / 7.5) - 1.0
    }

    // Called at 512 Hz (frame sequencer)
    pub fn tick_length(&mut self) {
        if self.length_enabled && self.length_timer > 0 {
            self.length_timer -= 1;
            if self.length_timer == 0 {
                self.enabled = false;
            }
        }
    }

    // NO tick_envelope() - Channel 3 doesn't have envelope!

    // Called every CPU cycle
    pub fn tick(&mut self) {
        if self.frequency_timer > 0 {
            self.frequency_timer -= 1;
        }

        if self.frequency_timer == 0 {
            self.frequency_timer = (2048 - self.frequency) * 2;
            self.position = (self.position + 1) % 32;  // Wrap around 32 samples
        }
    }
}
