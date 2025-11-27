// GameBoy APU (Audio Processing Unit)
// Handles all 4 sound channels and audio generation

pub mod channel1;
pub mod channel2;
pub mod channel3;
pub mod channel4;

use channel1::Channel1;
use channel2::Channel2;
use channel3::Channel3;
use channel4::Channel4;

pub const APU_REG_START: u16 = 0xFF10;
pub const APU_REG_STOP: u16 = 0xFF26;

const SAMPLE_RATE: u32 = 48000;  // Target output sample rate
const GB_CLOCK_SPEED: u32 = 4_194_304;  // GameBoy CPU clock speed
const CYCLES_PER_SAMPLE: u32 = GB_CLOCK_SPEED / SAMPLE_RATE;  // ~87 cycles per sample
const FRAME_SEQUENCER_RATE: u32 = 8192;  // 512 Hz frame sequencer

pub struct Apu {
    // Sound channels
    channel1: Channel1,
    channel2: Channel2,
    channel3: Channel3,
    channel4: Channel4,

    // Master control
    enabled: bool,

    // Sample generation
    sample_counter: u32,
    audio_buffer: Vec<(f32, f32)>,  // Stereo samples

    // Frame sequencer (512 Hz for length/envelope/sweep)
    frame_sequencer_counter: u32,
    frame_sequencer_step: u8,

    // Master volume and panning
    nr50: u8,  // Master volume control (0xFF24)
    nr51: u8,  // Sound panning control (0xFF25)
}

impl Apu {
    pub fn new() -> Self {
        Self {
            channel1: Channel1::new(),
            channel2: Channel2::new(),
            channel3: Channel3::new(),
            channel4: Channel4::new(),
            enabled: false,
            sample_counter: 0,
            audio_buffer: Vec::new(),
            frame_sequencer_counter: 0,
            frame_sequencer_step: 0,
            nr50: 0x77,  // Default: max volume both sides
            nr51: 0xFF,  // Default: all channels to both speakers
        }
    }

    // Cycle-based update (called every CPU cycle)
    pub fn update(&mut self, cycles: u8) {
        if !self.enabled {
            return;
        }

        for _ in 0..cycles {
            // Update all channels every cycle
            self.channel1.tick();
            self.channel2.tick();
            self.channel3.tick();
            self.channel4.tick();

            // Generate audio sample when counter reaches threshold
            self.sample_counter += 1;
            if self.sample_counter >= CYCLES_PER_SAMPLE {
                self.sample_counter -= CYCLES_PER_SAMPLE;

                // Mix all channels
                let sample = self.mix_channels();
                self.audio_buffer.push(sample);
            }
        }

        // Frame sequencer (512 Hz = every 8192 cycles)
        self.frame_sequencer_counter += cycles as u32;
        while self.frame_sequencer_counter >= FRAME_SEQUENCER_RATE {
            self.frame_sequencer_counter -= FRAME_SEQUENCER_RATE;
            self.tick_frame_sequencer();
        }
    }

    // Mix all 4 channels into stereo output with proper panning
    fn mix_channels(&self) -> (f32, f32) {
        let mut left = 0.0f32;
        let mut right = 0.0f32;

        // Get channel samples (bipolar: -1.0 to +1.0)
        let ch1_sample = self.channel1.get_sample();
        let ch2_sample = self.channel2.get_sample();
        let ch3_sample = self.channel3.get_sample();
        let ch4_sample = self.channel4.get_sample();

        // Mix based on NR51 panning bits
        // Left output (bits 7-4 of NR51)
        if self.nr51 & 0x10 != 0 { left += ch1_sample; }  // Bit 4: Ch1 to left
        if self.nr51 & 0x20 != 0 { left += ch2_sample; }  // Bit 5: Ch2 to left
        if self.nr51 & 0x40 != 0 { left += ch3_sample; }  // Bit 6: Ch3 to left
        if self.nr51 & 0x80 != 0 { left += ch4_sample; }  // Bit 7: Ch4 to left

        // Right output (bits 3-0 of NR51)
        if self.nr51 & 0x01 != 0 { right += ch1_sample; }  // Bit 0: Ch1 to right
        if self.nr51 & 0x02 != 0 { right += ch2_sample; }  // Bit 1: Ch2 to right
        if self.nr51 & 0x04 != 0 { right += ch3_sample; }  // Bit 2: Ch3 to right
        if self.nr51 & 0x08 != 0 { right += ch4_sample; }  // Bit 3: Ch4 to right

        // Apply NR50 master volume
        // Bits 6-4: Left volume (0-7)
        // Bits 2-0: Right volume (0-7)
        let left_vol = ((self.nr50 >> 4) & 0x07) as f32 / 7.0;
        let right_vol = (self.nr50 & 0x07) as f32 / 7.0;

        left *= left_vol;
        right *= right_vol;

        // Normalize to prevent clipping (max 4 channels at full amplitude)
        left /= 4.0;
        right /= 4.0;

        (left, right)
    }

    // Frame sequencer handles length, envelope, and sweep timing
    fn tick_frame_sequencer(&mut self) {
        // Length counter (called at 512 Hz on steps 0,2,4,6)
        if self.frame_sequencer_step % 2 == 0 {
            self.channel1.tick_length();
            self.channel2.tick_length();
            self.channel3.tick_length();
            self.channel4.tick_length();
        }

        // Volume envelope (called at 64 Hz on step 7)
        if self.frame_sequencer_step == 7 {
            self.channel1.tick_envelope();
            self.channel2.tick_envelope();
            // Channel 3 has no envelope!
            self.channel4.tick_envelope();
        }

        // Frequency sweep (called at 128 Hz on steps 2,6)
        if self.frame_sequencer_step == 2 || self.frame_sequencer_step == 6 {
            self.channel1.tick_sweep();
            // Only Channel 1 has sweep!
        }

        self.frame_sequencer_step = (self.frame_sequencer_step + 1) % 8;
    }

    // Read APU register
    pub fn read_register(&self, addr: u16) -> u8 {
        match addr {
            // Channel 1 (Square with Sweep)
            0xFF10..=0xFF14 => self.channel1.read_register(addr),

            // Channel 2 (Square)
            0xFF16..=0xFF19 => self.channel2.read_register(addr),

            // Channel 3 (Wave)
            0xFF1A..=0xFF1E => self.channel3.read_register(addr),

            // Channel 4 (Noise)
            0xFF20..=0xFF23 => self.channel4.read_register(addr),

            // Wave RAM (Channel 3)
            0xFF30..=0xFF3F => self.channel3.read_wave_ram(addr),

            // Master volume & panning
            0xFF24 => self.nr50,  // NR50 - Master volume
            0xFF25 => self.nr51,  // NR51 - Sound panning

            // Master control
            0xFF26 => {  // NR52 - Sound on/off
                0x70 | ((self.enabled as u8) << 7)
                    | ((self.channel1.enabled as u8) << 0)
                    | ((self.channel2.enabled as u8) << 1)
                    | ((self.channel3.enabled as u8) << 2)
                    | ((self.channel4.enabled as u8) << 3)
            }

            _ => 0xFF,
        }
    }

    // Write APU register
    pub fn write_register(&mut self, addr: u16, value: u8) {
        match addr {
            // Channel 1 (Square with Sweep)
            0xFF10..=0xFF14 => self.channel1.write_register(addr, value),

            // Channel 2 (Square)
            0xFF16..=0xFF19 => self.channel2.write_register(addr, value),

            // Channel 3 (Wave)
            0xFF1A..=0xFF1E => self.channel3.write_register(addr, value),

            // Channel 4 (Noise)
            0xFF20..=0xFF23 => self.channel4.write_register(addr, value),

            // Wave RAM (Channel 3)
            0xFF30..=0xFF3F => self.channel3.write_wave_ram(addr, value),

            // Master volume & panning
            0xFF24 => {
                self.nr50 = value;  // NR50 - Master volume
            }
            0xFF25 => {
                self.nr51 = value;  // NR51 - Sound panning
            }

            // Master control
            0xFF26 => {  // NR52 - Sound on/off
                self.enabled = (value & 0x80) != 0;
                if !self.enabled {
                    // Clear all sound registers when disabled
                    for addr in 0xFF10..=0xFF25 {
                        self.write_register(addr, 0);
                    }
                }
            }

            _ => {}
        }
    }

    // Get generated audio buffer (for platform to consume)
    pub fn get_audio_buffer(&self) -> &[(f32, f32)] {
        &self.audio_buffer
    }

    // Clear audio buffer after platform has consumed it
    pub fn clear_audio_buffer(&mut self) {
        self.audio_buffer.clear();
    }
}
