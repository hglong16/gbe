pub mod opcodes;

use crate::ppu::modes::LcdResults;
use crate::{bus::Bus, utils::*};
use crate::io::Buttons;

const IF: u16 = 0xFF0F;
const IE: u16 = 0xFFFF;

pub struct Cpu {
    pc: u16,
    sp: u16,
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    h: u8,
    l: u8,
    irq_enabled: bool,
    halted: bool,
    bus: Bus,
    last_read: Option<u16>,
    last_write: Option<u16>,
    dirty_battery: bool,
}

impl Cpu {
    pub fn new() -> Self {
        let mut cpu = Self {
            pc: 0x0100,
            sp: 0xFFFE,
            a: 0x01,
            b: 0x00,
            c: 0x13,
            d: 0x00,
            e: 0xD8,
            f: 0xB0,
            h: 0x01,
            l: 0x4D,
            irq_enabled: false,
            halted: false,
            last_read: None,
            last_write: None,
            bus: Bus::new(),
            dirty_battery: false,
        };

        // Magic values for RAM initialization
        cpu.write_ram(0xFF10, 0x80);
        cpu.write_ram(0xFF11, 0xBF);
        cpu.write_ram(0xFF12, 0xF3);
        cpu.write_ram(0xFF14, 0xBF);
        cpu.write_ram(0xFF16, 0x3F);
        cpu.write_ram(0xFF19, 0xBF);
        cpu.write_ram(0xFF1A, 0x7F);
        cpu.write_ram(0xFF1B, 0xFF);
        cpu.write_ram(0xFF1C, 0x9F);
        cpu.write_ram(0xFF1E, 0xBF);
        cpu.write_ram(0xFF20, 0xFF);
        cpu.write_ram(0xFF23, 0xBF);
        cpu.write_ram(0xFF24, 0x77);
        cpu.write_ram(0xFF25, 0xF3);
        cpu.write_ram(0xFF26, 0xF1); // 0xF0 for SGB
        cpu.write_ram(0xFF40, 0x91);
        cpu.write_ram(0xFF47, 0xFC);
        cpu.write_ram(0xFF48, 0xFF);
        cpu.write_ram(0xFF49, 0xFF);

        cpu
    }
}

#[derive(Copy, Clone)]
pub enum Regs8 {
    A,
    B,
    C,
    D,
    E,
    F,
    H,
    L,
    HL,
}

#[derive(Copy, Clone)]
pub enum Regs16 {
    AF,
    BC,
    DE,
    HL,
    SP,
}

pub enum Flags {
    Z,
    N,
    H,
    C,
}

impl Cpu {
    pub fn clean_battery(&mut self) {
        self.dirty_battery = false;
    }

    pub fn is_battery_dirty(&self) -> bool {
        self.dirty_battery
    }


    pub fn get_r8(&self, r: Regs8) -> u8 {
        match r {
            Regs8::A => self.a,
            Regs8::B => self.b,
            Regs8::C => self.c,
            Regs8::D => self.d,
            Regs8::E => self.e,
            Regs8::F => self.f,
            Regs8::H => self.h,
            Regs8::L => self.l,
            Regs8::HL => {
                let addr = self.get_r16(Regs16::HL);
                self.read_ram(addr)
            }
        }
    }

    pub fn set_r8(&mut self, r: Regs8, val: u8) {
        match r {
            Regs8::A => self.a = val,
            Regs8::B => self.b = val,
            Regs8::C => self.c = val,
            Regs8::D => self.d = val,
            Regs8::E => self.e = val,
            Regs8::F => self.f = val & 0xF0, // Lower nibble of F is always 0
            Regs8::H => self.h = val,
            Regs8::L => self.l = val,
            Regs8::HL => {
                let addr = self.get_r16(Regs16::HL);
                self.write_ram(addr, val);
            }
        }
    }
}

impl Cpu {
    pub fn get_r16(&self, r: Regs16) -> u16 {
        match r {
            Regs16::AF => merge_bytes(self.a, self.f),
            Regs16::BC => merge_bytes(self.b, self.c),
            Regs16::DE => merge_bytes(self.d, self.e),
            Regs16::HL => merge_bytes(self.h, self.l),
            Regs16::SP => self.sp,
        }
    }

    pub fn set_r16(&mut self, r: Regs16, val: u16) {
        let high = val.high_byte();
        let low = val.low_byte();

        match r {
            Regs16::AF => {
                self.set_r8(Regs8::A, high);
                self.set_r8(Regs8::F, low);
            }
            Regs16::BC => {
                self.set_r8(Regs8::B, high);
                self.set_r8(Regs8::C, low);
            }
            Regs16::DE => {
                self.set_r8(Regs8::D, high);
                self.set_r8(Regs8::E, low);
            }

            Regs16::HL => {
                self.set_r8(Regs8::H, high);
                self.set_r8(Regs8::L, low);
            }
            Regs16::SP => {
                self.sp = val;
            }
        }
    }
}

impl Cpu {
    pub fn get_flag(&self, f: Flags) -> bool {
        match f {
            Flags::Z => (self.f & 0b1000_0000) != 0,
            Flags::N => (self.f & 0b0100_0000) != 0,
            Flags::H => (self.f & 0b0010_0000) != 0,
            Flags::C => (self.f & 0b0001_0000) != 0,
        }
    }

    pub fn set_flag(&mut self, f: Flags, val: bool) {
        if val {
            match f {
                Flags::Z => self.f |= 0b1000_0000,
                Flags::N => self.f |= 0b0100_0000,
                Flags::H => self.f |= 0b0010_0000,
                Flags::C => self.f |= 0b0001_0000,
            }
        } else {
            match f {
                Flags::Z => self.f &= 0b0111_1111,
                Flags::N => self.f &= 0b1011_1111,
                Flags::H => self.f &= 0b1101_1111,
                Flags::C => self.f &= 0b1110_1111,
            }
        }
    }
}

impl Cpu {
    pub fn fetch(&mut self) -> u8 {
        let val = self.read_ram(self.pc);
        self.pc += 1;
        val
    }

    pub fn fetch_u16(&mut self) -> u16 {
        let low = self.fetch();
        let high = self.fetch();
        let val = merge_bytes(high, low);
        val
    }

    pub fn read_ram(&self, addr: u16) -> u8 {
        self.bus.read_ram(addr)
    }

    pub fn write_ram(&mut self, addr: u16, val: u8) {
        self.last_write = Some(addr);
        self.dirty_battery |= self.bus.write_ram(addr, val);
    }

    pub fn get_battery_data(&self) -> &[u8] {
        self.bus.get_battery_data()
    }

    pub fn set_battery_data(&mut self, data: &[u8]) {
        self.bus.set_battery_data(data);
    }

     pub fn get_write(&self) -> Option<u16> {
        self.last_write
    }

    pub fn get_read(&self) -> Option<u16> {
        self.last_read
    }

    pub fn has_battery(&self) -> bool {
        self.bus.has_battery()
    }
}

impl Cpu {
    pub fn dec_r16(&mut self, r: Regs16) {
        let val = self.get_r16(r);
        let dec = val.wrapping_sub(1);
        self.set_r16(r, dec);
    }

    pub fn inc_r16(&mut self, r: Regs16) {
        let val = self.get_r16(r);
        let inc = val.wrapping_add(1);
        self.set_r16(r, inc);
    }
}

impl Cpu {
    pub fn dec_r8(&mut self, r: Regs8) {
        let val = self.get_r8(r);
        let dec = val.wrapping_sub(1);
        let set_h = check_h_borrow_u8(val, 1);

        self.set_r8(r, dec);
        self.set_flag(Flags::N, true);
        self.set_flag(Flags::Z, dec == 0);
        self.set_flag(Flags::H, set_h);
    }

    pub fn inc_r8(&mut self, r: Regs8) {
        let val = self.get_r8(r);
        let inc = val.wrapping_add(1);
        let set_h = check_h_carry_u8(val, 1);

        self.set_r8(r, inc);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::Z, inc == 0);
        self.set_flag(Flags::H, set_h);
    }
}

impl Cpu {
    pub fn and_a_u8(&mut self, val: u8) {
        let mut a = self.get_r8(Regs8::A);

        a &= val;

        self.set_r8(Regs8::A, a);
        self.set_flag(Flags::Z, a == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, true);
        self.set_flag(Flags::C, false);
    }

    pub fn or_a_u8(&mut self, val: u8) {
        let mut a = self.get_r8(Regs8::A);

        a |= val;
        self.set_r8(Regs8::A, a);
        self.set_flag(Flags::Z, a == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, false);
    }

    pub fn xor_a_u8(&mut self, val: u8) {
        let mut a = self.get_r8(Regs8::A);

        a ^= val;
        self.set_r8(Regs8::A, a);
        self.set_flag(Flags::Z, a == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, false);
    }

    pub fn add_a_u8(&mut self, val: u8, adc: bool) {
        let mut carry = 0;
        if adc && self.get_flag(Flags::C) {
            carry = 1;
        }

        let a = self.get_r8(Regs8::A);
        let result1 = a.overflowing_add(val);
        let h_check1 = check_h_carry_u8(a, val);
        let result2 = result1.0.overflowing_add(carry);
        let h_check2 = check_h_carry_u8(result1.0, carry);
        let set_h = h_check1 || h_check2;
        let set_c = result1.1 || result2.1;

        self.set_flag(Flags::N, false);
        self.set_flag(Flags::C, set_c);
        self.set_flag(Flags::H, set_h);
        self.set_flag(Flags::Z, result2.0 == 0);
        self.set_r8(Regs8::A, result2.0);
    }

    pub fn sub_a_u8(&mut self, val: u8, sbc: bool) {
        let mut carry = 0;
        if sbc && self.get_flag(Flags::C) {
            carry = 1;
        }

        let a = self.get_r8(Regs8::A);
        let result1 = a.overflowing_sub(val);
        let check_h1 = check_h_borrow_u8(a, val);
        let result2 = result1.0.overflowing_sub(carry);
        let check_h2 = check_h_borrow_u8(result1.0, carry);
        let set_h = check_h1 || check_h2;

        self.set_flag(Flags::N, true);
        self.set_flag(Flags::Z, result2.0 == 0);
        self.set_flag(Flags::H, set_h);
        self.set_flag(Flags::C, result1.1 || result2.1);
        self.set_r8(Regs8::A, result2.0);
    }

    pub fn cp_a_u8(&mut self, val: u8) {
        let a = self.get_r8(Regs8::A);
        let set_h = check_h_borrow_u8(a, val);

        self.set_flag(Flags::Z, a == val);
        self.set_flag(Flags::N, true);
        self.set_flag(Flags::H, set_h);
        self.set_flag(Flags::C, a < val);
    }

    pub fn add_r16(&mut self, dst_r: Regs16, src_r: Regs16) {
        let dst = self.get_r16(dst_r);
        let src = self.get_r16(src_r);
        let res = dst.overflowing_add(src);
        let set_h = check_h_carry_u16(dst, src);

        self.set_r16(dst_r, res.0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, set_h);
        self.set_flag(Flags::C, res.1);
    }
}

impl Cpu {
    pub fn pop(&mut self) -> u16 {
        assert_ne!(self.sp, 0xFFFE, "POP!! -> STACK IS EMPTY");
        let low = self.read_ram(self.sp);
        let high = self.read_ram(self.sp + 1);
        let val = merge_bytes(high, low);
        self.sp += 2;

        val
    }

    pub fn push(&mut self, val: u16) {
        self.sp = self.sp.wrapping_sub(2);
        self.write_ram(self.sp, val.low_byte());
        self.write_ram(self.sp + 1, val.high_byte());
    }
}

impl Cpu {
    pub fn get_pc(&self) -> u16 {
        self.pc
    }

    pub fn set_pc(&mut self, val: u16) {
        self.pc = val;
    }
}

impl Cpu {
    pub fn rotate_left(&mut self, reg: Regs8, carry: bool) {
        let val = self.get_r8(reg);
        let msb = val.get_bit(7);
        let mut new = val.rotate_left(1);
        if carry {
            new.set_bit(0, self.get_flag(Flags::C));
        }

        self.set_r8(reg, new);
        self.set_flag(Flags::Z, new == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, msb);
    }

    pub fn rotate_right(&mut self, reg: Regs8, carry: bool) {
        let val = self.get_r8(reg);
        let lsb = val.get_bit(0);
        let mut new = val.rotate_right(1);
        if carry {
            new.set_bit(7, self.get_flag(Flags::C));
        }

        self.set_r8(reg, new);
        self.set_flag(Flags::Z, new == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, lsb);
    }
}

impl Cpu {
    pub fn shift_left(&mut self, reg: Regs8) {
        let val = self.get_r8(reg);
        let msb = val.get_bit(7);
        let res = val.wrapping_shl(1);
        self.set_r8(reg, res);

        self.set_flag(Flags::Z, res == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, msb);
    }

    pub fn shift_right(&mut self, reg: Regs8, arith: bool) {
        let val = self.get_r8(reg);
        let msb = val.get_bit(7);
        let lsb = val.get_bit(0);
        let mut res = val.wrapping_shr(1);
        if arith {
            res.set_bit(7, msb);
        }
        self.set_r8(reg, res);

        self.set_flag(Flags::Z, res == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, lsb);
    }
}

impl Cpu {
    pub fn swap_bits(&mut self, reg: Regs8) {
        let val = self.get_r8(reg);
        let low = val & 0xF;
        let high = (val & 0xF0) >> 4;
        let res = (low << 4) | high;

        self.set_r8(reg, res);

        self.set_flag(Flags::Z, res == 0);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, false);
        self.set_flag(Flags::C, false);
    }
}

impl Cpu {
    pub fn test_bit(&mut self, reg: Regs8, bit: u8) {
        let byte = self.get_r8(reg);
        let val = byte.get_bit(bit);

        self.set_flag(Flags::Z, !val);
        self.set_flag(Flags::N, false);
        self.set_flag(Flags::H, true);
    }

    pub fn write_bit(&mut self, reg: Regs8, bit: u8, set: bool) {
        let mut byte = self.get_r8(reg);
        byte.set_bit(bit, set);
        self.set_r8(reg, byte);
    }
}

impl Cpu {
    pub fn set_irq(&mut self, enabled: bool) {
        self.irq_enabled = enabled;
    }
}

impl Cpu {
    pub fn set_halted(&mut self, halted: bool) {
        self.halted = halted;
    }
}

impl Cpu {
    pub fn tick(&mut self) -> bool {
        self.last_read = None;
        self.last_write = None;
        let mut draw_time = false;
        let cycles = if self.halted {
            1
        } else {
            opcodes::execute(self)
        };
        let ppu_result = self.bus.update_ppu(cycles);
        if ppu_result.irq {
            self.enable_irq_type(Interrupts::Stat, true);
        }
        match ppu_result.lcd_result {
            LcdResults::RenderFrame => {
                self.bus.render_scanline();
                self.enable_irq_type(Interrupts::Vblank, true);
                draw_time = true
            },
            LcdResults::RenderLine => {
                self.bus.render_scanline();

            },
            _ => {}
        }
        let timer_irq = self.bus.update_timer(cycles);
        if timer_irq {
            self.enable_irq_type(Interrupts::Timer, true);
        }

        // Update APU with the same cycle count
        self.bus.update_apu(cycles);

        if let Some(irq) = self.check_irq() {
            self.trigger_irq(irq);
        }

        draw_time
    }

    fn check_irq(&mut self) -> Option<Interrupts> {
        if !self.irq_enabled && !self.halted {
            return None;
        }

        let if_reg = self.read_ram(IF);
        let ie_reg = self.read_ram(IE);
        let irq_flags = if_reg & ie_reg;
        for (i, irq) in IRQ_PRIORITIES.iter().enumerate() {
            if irq_flags.get_bit(i as u8) {
                return Some(*irq);
            }
        }
        None
    }

    fn enable_irq_type(&mut self, irq: Interrupts, enabled: bool) {
        let mut if_reg = self.read_ram(IF);
        match irq {
            Interrupts::Vblank => if_reg.set_bit(0, enabled),
            Interrupts::Stat => if_reg.set_bit(1, enabled),
            Interrupts::Timer => if_reg.set_bit(2, enabled),
            Interrupts::Serial => if_reg.set_bit(3, enabled),
            Interrupts::Joypad => if_reg.set_bit(4, enabled),
        }
        self.write_ram(IF, if_reg);
    }

    fn trigger_irq(&mut self, irq: Interrupts) {
        self.halted = false;

        if self.irq_enabled {
            self.irq_enabled = false;
            let vector = irq.get_vector();
            self.push(self.pc);
            self.set_pc(vector);
            self.enable_irq_type(irq, false);
        }
    }
}

impl Cpu {
    pub fn load_rom(&mut self, rom: &[u8]) {
        self.bus.load_rom(rom);
    }

    pub fn render(&self) -> [u8; DISPLAY_BUFFER] {
        self.bus.render()
    }
}

impl Cpu {
    pub fn press_button(&mut self, button: Buttons, pressed: bool) {
        self.bus.press_button(button, pressed);
        self.enable_irq_type(Interrupts::Joypad, true);
    }
}

impl Cpu {
    pub fn get_title(&self) -> &str {
        self.bus.get_title()
    }

    pub fn get_audio_buffer(&mut self) -> &[(f32, f32)] {
        self.bus.get_audio_buffer()
    }

    pub fn clear_audio_buffer(&mut self) {
        self.bus.clear_audio_buffer();
    }
}

#[derive(Copy, Clone)]
pub enum Interrupts {
    Vblank,
    Stat,
    Timer,
    Serial,
    Joypad,
}

impl Interrupts {
    pub fn get_vector(&self) -> u16 {
        match *self {
            Interrupts::Vblank => 0x0040,
            Interrupts::Stat => 0x0048,
            Interrupts::Timer => 0x0050,
            Interrupts::Serial => 0x0058,
            Interrupts::Joypad => 0x0060,
        }
    }
}

const IRQ_PRIORITIES: [Interrupts; 5] = [
    Interrupts::Vblank,
    Interrupts::Stat,
    Interrupts::Timer,
    Interrupts::Serial,
    Interrupts::Joypad,
];
