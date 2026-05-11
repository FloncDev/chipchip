const STACK_SIZE: usize = 8;

// TODO: Put at 0x050 - 0x09F
const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

pub struct ChipChip {
    ram: [u8; 4096],
    display: [bool; 64 * 32],
    pc: u16,
    index: u16,
    stack: [u16; STACK_SIZE],
    stack_pointer: u8,
    delay_timer: u8,
    sound_timer: u8,
    registers: [u8; 16],
}

impl ChipChip {
    pub fn new() -> Self {
        let mut emulator = ChipChip {
            ram: [0; 4096],
            display: [false; 64 * 32],
            pc: 0x200,
            index: 0,
            stack: [0; STACK_SIZE],
            stack_pointer: 0,
            delay_timer: 0,
            sound_timer: 0,
            registers: [0; 16],
        };

        emulator.ram[0x050..0x09F].copy_from_slice(&FONT);

        emulator
    }

    pub fn read(&self, address: u16) -> u8 {
        self.ram[address as usize]
    }

    pub fn fetch(&mut self) -> u16 {
        let first_byte = self.read(self.pc);
        let second_byte = self.read(self.pc + 1);

        self.pc += 2;

        ((first_byte << 8) as u16) | second_byte as u16
    }

    pub fn execute(&mut self, instruction: u16) {
        // Nibbles 1 to 4
        let n1 = (instruction & 0xF000) >> 12;
        let n2 = (instruction & 0x0F00) >> 8;
        let n3 = (instruction & 0x00F0) >> 4;
        let n4 = instruction & 0x000F;

        let nn = (instruction & 0x00FF) as u8;
        let nnn = instruction & 0x0FFF;

        match (n1, n2, n3, n4) {
            // Clear Screen
            (0, 0, 0xE, 0) => self.display = [false; 64 * 32],
            // Jump
            (1, _, _, _) => self.pc = instruction & 0x0FFF,
            // Set
            (6, x, _, _) => self.registers[x as usize] = nn,
            // Add
            (7, x, _, _) => self.registers[x as usize] += nn,
            // Set Index
            (0xA, _, _, _) => self.index = nnn,
            // Draw
            (0xD, x, y, _) => {
                // Fetch the x and y coordinates from the registers, wrapping them if needed
                let x = self.registers[x as usize] % 64;
                let y = self.registers[y as usize] % 32;

                // Set the overflow register to false (0) as a default
                self.registers[0xF] = 0;

                for i in 0..n4 {
                    if y as u16 + i > 31 {
                        break;
                    }

                    let data = self.read(self.index + i);

                    for pixel in 7..0 {
                        if x + (7 - pixel) > 63 {
                            break;
                        }

                        let location = (i * 32 + (7 - pixel as u16)) as usize;
                        let new_value = ((data & (2_u8.pow(pixel as u32))) >> pixel) == 0;
                        let old_value = self.display[location];

                        if new_value & old_value == true {
                            self.display[location] = false;
                            self.registers[0xF] = 1;
                        } else if new_value == true {
                            self.display[location] = true;
                        }
                    }
                }
            }
            (_, _, _, _) => todo!(),
        }
    }
}
