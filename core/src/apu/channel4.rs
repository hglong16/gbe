// Channel 4: Noise Channel (LFSR-based)
// Registers: NR41-NR44 (0xFF20-0xFF23)

const NR41: u16 = 0xFF20;  // Length timer
const NR42: u16 = 0xFF21;  // Volume & envelope
const NR43: u16 = 0xFF22;  // Frequency & randomness
const NR44: u16 = 0xFF23;  // Control

pub struct Channel4 {
    // Length timer
    length_timer: u8,
    length_enabled: bool,

    // Envelope
    volume: u8,
    envelope_period: u8,
    envelope_add: bool,
    envelope_timer: u8,

    // LFSR (Linear Feedback Shift Register)
    lfsr: u16,  // 15-bit shift register

    // Frequency control (different from other channels!)
    clock_shift: u8,    // 0-14
    width_mode: bool,   // false=15-bit, true=7-bit
    divisor_code: u8,   // 0-7
    frequency_timer: u16,

    // State
    pub enabled: bool,
    dac_enabled: bool,
}

impl Channel4 {
    pub fn new() -> Self {
        Self {
            length_timer: 0,
            length_enabled: false,
            volume: 0,
            envelope_period: 0,
            envelope_add: false,
            envelope_timer: 0,
            lfsr: 0x7FFF,  // Initialize with all 1s
            clock_shift: 0,
            width_mode: false,
            divisor_code: 0,
            frequency_timer: 0,
            enabled: false,
            dac_enabled: false,
        }
    }

    pub fn read_register(&self, addr: u16) -> u8 {
        match addr {
            NR41 => 0xFF,  // Write-only
            NR42 => {
                (self.volume << 4)
                | ((self.envelope_add as u8) << 3)
                | self.envelope_period
            }
            NR43 => {
                (self.clock_shift << 4)
                | ((self.width_mode as u8) << 3)
                | self.divisor_code
            }
            NR44 => 0x80 | ((self.length_enabled as u8) << 6),
            _ => 0xFF,
        }
    }

    pub fn write_register(&mut self, addr: u16, value: u8) {
        match addr {
            NR41 => {
                self.length_timer = 64 - (value & 0x3F);
            }
            NR42 => {
                self.volume = value >> 4;
                self.envelope_add = (value & 0x08) != 0;
                self.envelope_period = value & 0x07;
                self.dac_enabled = (value & 0xF8) != 0;
                if !self.dac_enabled {
                    self.enabled = false;
                }
            }
            NR43 => {
                self.clock_shift = value >> 4;
                self.width_mode = (value & 0x08) != 0;
                self.divisor_code = value & 0x07;
            }
            NR44 => {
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
        self.envelope_timer = self.envelope_period;
        self.lfsr = 0x7FFF;  // Reset LFSR to all 1s

        // Calculate frequency timer from divisor and shift
        let divisor = match self.divisor_code {
            0 => 8,
            n => (n as u16) * 16,
        };
        self.frequency_timer = divisor << self.clock_shift;
    }

    pub fn get_sample(&self) -> f32 {
        if !self.enabled || !self.dac_enabled {
            return 0.0;
        }

        // Output based on bit 0 of LFSR
        let amplitude = self.volume as f32 / 15.0;  // 0.0 to 1.0

        // Bipolar noise: oscillates between -amplitude and +amplitude
        if (self.lfsr & 1) == 0 { amplitude } else { -amplitude }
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
            // Reload timer
            let divisor = match self.divisor_code {
                0 => 8,
                n => (n as u16) * 16,
            };
            self.frequency_timer = divisor << self.clock_shift;

            // Update LFSR
            let xor_result = (self.lfsr & 0x01) ^ ((self.lfsr & 0x02) >> 1);
            self.lfsr >>= 1;
            self.lfsr |= xor_result << 14;

            // Width mode affects bit 6
            if self.width_mode {
                self.lfsr &= !(1 << 6);
                self.lfsr |= xor_result << 6;
            }
        }
    }
}
