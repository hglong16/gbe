// Channel 2: Square Wave (without sweep)
// Registers: NR21-NR24 (0xFF16-0xFF19)

const NR21: u16 = 0xFF16;  // Length timer & duty
const NR22: u16 = 0xFF17;  // Volume & envelope
const NR23: u16 = 0xFF18;  // Frequency low
const NR24: u16 = 0xFF19;  // Frequency high & control

pub struct Channel2 {
    // NO SWEEP (key difference from Channel1)

    // Length timer
    length_timer: u8,
    length_enabled: bool,

    // Duty cycle (12.5%, 25%, 50%, 75%)
    duty: u8,
    duty_position: u8,

    // Envelope
    volume: u8,
    envelope_period: u8,
    envelope_add: bool,
    envelope_timer: u8,

    // Frequency
    frequency: u16,
    frequency_timer: u16,

    // State
    pub enabled: bool,
    dac_enabled: bool,
}

impl Channel2 {
    pub fn new() -> Self {
        Self {
            length_timer: 0,
            length_enabled: false,
            duty: 0,
            duty_position: 0,
            volume: 0,
            envelope_period: 0,
            envelope_add: false,
            envelope_timer: 0,
            frequency: 0,
            frequency_timer: 0,
            enabled: false,
            dac_enabled: false,
        }
    }

    pub fn read_register(&self, addr: u16) -> u8 {
        match addr {
            NR21 => (self.duty << 6) | 0x3F,
            NR22 => {
                (self.volume << 4)
                | ((self.envelope_add as u8) << 3)
                | self.envelope_period
            }
            NR23 => 0xFF,  // Write-only
            NR24 => 0x80 | ((self.length_enabled as u8) << 6),
            _ => 0xFF,
        }
    }

    pub fn write_register(&mut self, addr: u16, value: u8) {
        match addr {
            NR21 => {
                self.duty = value >> 6;
                self.length_timer = 64 - (value & 0x3F);
            }
            NR22 => {
                self.volume = value >> 4;
                self.envelope_add = (value & 0x08) != 0;
                self.envelope_period = value & 0x07;
                self.dac_enabled = (value & 0xF8) != 0;
                if !self.dac_enabled {
                    self.enabled = false;
                }
            }
            NR23 => {
                self.frequency = (self.frequency & 0x700) | (value as u16);
            }
            NR24 => {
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
            self.length_timer = 64;
        }
        self.frequency_timer = (2048 - self.frequency) * 4;
        self.envelope_timer = self.envelope_period;
    }

    pub fn get_sample(&self) -> f32 {
        if !self.enabled || !self.dac_enabled {
            return 0.0;
        }

        const DUTY_PATTERNS: [[u8; 8]; 4] = [
            [0, 0, 0, 0, 0, 0, 0, 1],  // 12.5%
            [1, 0, 0, 0, 0, 0, 0, 1],  // 25%
            [1, 0, 0, 0, 0, 1, 1, 1],  // 50%
            [0, 1, 1, 1, 1, 1, 1, 0],  // 75%
        ];

        let duty_output = DUTY_PATTERNS[self.duty as usize][self.duty_position as usize];
        let amplitude = self.volume as f32 / 15.0;  // 0.0 to 1.0

        // Bipolar square wave: oscillates between -amplitude and +amplitude
        if duty_output == 1 { amplitude } else { -amplitude }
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

    // Called at 64 Hz (envelope)
    pub fn tick_envelope(&mut self) {
        if self.envelope_period != 0 {
            if self.envelope_timer > 0 {
                self.envelope_timer -= 1;
            }

            if self.envelope_timer == 0 {
                self.envelope_timer = if self.envelope_period != 0 {
                    self.envelope_period
                } else {
                    8
                };

                if self.envelope_add && self.volume < 15 {
                    self.volume += 1;
                } else if !self.envelope_add && self.volume > 0 {
                    self.volume -= 1;
                }
            }
        }
    }

    // Called every CPU cycle
    pub fn tick(&mut self) {
        if self.frequency_timer > 0 {
            self.frequency_timer -= 1;
        }

        if self.frequency_timer == 0 {
            self.frequency_timer = (2048 - self.frequency) * 4;
            self.duty_position = (self.duty_position + 1) & 7;
        }
    }
}
