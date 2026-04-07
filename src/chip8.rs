use rand::Rng;
use rand::rngs::ThreadRng;

const START_ADDRESS: u16 = 0x200;
const FONT_START_ADDRESS: u16 = 0x50;
const FONT_SIZE: usize = 80;
pub const VIDEO_WIDTH: usize = 64;
pub const VIDEO_HEIGHT: usize = 32;

/// Tipo equivalente a `typedef void (Chip8::*Chip8Func)();` no C++.
type Chip8Op = fn(&mut Chip8);


// Tabela de instruções para o grupo 0
const TABLE0: [Chip8Op; 0xE + 1] = [
    Chip8::OP_00E0,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::OP_00EE,
];

// Tabela de instruções para o grupo 8
const TABLE8: [Chip8Op; 0xE + 1] = [
    Chip8::OP_8XY0,
    Chip8::OP_8XY1,
    Chip8::OP_8XY2,
    Chip8::OP_8XY3,
    Chip8::OP_8XY4,
    Chip8::OP_8XY5,
    Chip8::OP_8XY6,
    Chip8::OP_8XY7,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::OP_8XYE,
];

// Tabela de instruções para o grupo E
const TABLEE: [Chip8Op; 0xE + 1] = [
    Chip8::op_null,
    Chip8::OP_EXA1,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::op_null,
    Chip8::OP_EX9E,
];

const fn table_f_init() -> [Chip8Op; 0x65 + 1] {
    let mut t: [Chip8Op; 0x65 + 1] = [Chip8::op_null as Chip8Op; 0x65 + 1];
    t[0x07] = Chip8::OP_FX07 as Chip8Op;
    t[0x0A] = Chip8::OP_FX0A as Chip8Op;
    t[0x15] = Chip8::OP_FX15 as Chip8Op;
    t[0x18] = Chip8::OP_FX18 as Chip8Op;
    t[0x1E] = Chip8::OP_FX1E as Chip8Op;
    t[0x29] = Chip8::OP_FX29 as Chip8Op;
    t[0x33] = Chip8::OP_FX33 as Chip8Op;
    t[0x55] = Chip8::OP_FX55 as Chip8Op;
    t[0x65] = Chip8::OP_FX65 as Chip8Op;
    t
}

// Tabela de instruções para o grupo F
const TABLEF: [Chip8Op; 0x65 + 1] = table_f_init();

// Tabela de instruções
const TABLE: [Chip8Op; 0xF + 1] = [
    Chip8::table0,
    Chip8::OP_1NNN,
    Chip8::OP_2NNN,
    Chip8::OP_3XKK,
    Chip8::OP_4XKK,
    Chip8::OP_5XY0,
    Chip8::OP_6XKK,
    Chip8::OP_7XKK,
    Chip8::table8,
    Chip8::OP_9XY0,
    Chip8::OP_ANNN,
    Chip8::OP_BNNN,
    Chip8::OP_CXKK,
    Chip8::OP_DXYN,
    Chip8::table_e,
    Chip8::table_f,
];

const FONTSET: [u8; FONT_SIZE] = [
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


pub struct Chip8 {
    pub registers: [u8; 16],
    pub memory: [u8; 4096],
    pub index: u16,
    pub pc: u16,
    pub stack: [u16; 16],
    pub sp: u8,
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub keypad: [u8; 16],
    pub video: [u32; 64 * 32],
    pub opcode: u16,
    rng: ThreadRng,
}

impl Chip8 {
    // Inicializa o chip8
    pub fn new() -> Self {
        let mut chip8 = Self {
            registers: [0; 16],
            memory: [0; 4096],
            index: 0,
            pc: START_ADDRESS,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
            keypad: [0; 16],
            video: [0; 64 * 32],
            opcode: 0,
            rng: rand::thread_rng(),
        };

        for (i, &byte) in FONTSET.iter().enumerate() {
            chip8.memory[FONT_START_ADDRESS as usize + i] = byte;
        }

        chip8
    }

    // Executa uma instrução
    pub fn cycle(&mut self) {
        self.opcode = (self.memory[self.pc as usize] as u16) << 8
            | self.memory[self.pc as usize + 1] as u16;
        self.pc += 2;
        let idx = ((self.opcode & 0xF000) >> 12) as usize;
        TABLE[idx](self);

        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
    }

    // Executa a instrução do grupo 0
    fn table0(&mut self) {
        let idx = (self.opcode & 0x000F) as usize;
        TABLE0[idx](self);
    }

    // Executa a instrução do grupo 8
    fn table8(&mut self) {
        let idx = (self.opcode & 0x000F) as usize;
        TABLE8[idx](self);
    }

    // Executa a instrução do grupo E
    fn table_e(&mut self) {
        let idx = (self.opcode & 0x000F) as usize;
        TABLEE[idx](self);
    }

    // Executa a instrução do grupo F
    fn table_f(&mut self) {
        let idx = (self.opcode & 0x00FF) as usize;
        if idx < TABLEF.len() {
            TABLEF[idx](self);
        }
    }

    // Executa a instrução nula
    fn op_null(&mut self) {}

    // Gera um byte aleatório entre 0 e 255
    pub fn random_byte(&mut self) -> u8 {
        self.rng.gen_range(0..=255)
    }

    // Carrega a ROM no chip8
    pub fn load_room(&mut self, path: &str) {
        let rom = std::fs::read(path).expect("Falha ao abrir a ROM");

        for (i, &byte) in rom.iter().enumerate() {
            self.memory[START_ADDRESS as usize + i] = byte;
        }
    }

    // Limpa a tela
    pub fn OP_00E0(&mut self) {
        for i in 0..64 * 32 {
            self.video[i] = 0;
        }
    }

    // Retorna da sub-rotina
    pub fn OP_00EE(&mut self) {
        self.sp -= 1;
        self.pc = self.stack[self.sp as usize];
    }

    // Salta para o endereço NNN
    pub fn OP_1NNN(&mut self) {
        let address = self.opcode & 0x0FFF_u16;
        self.pc = address;
    }

    // Chama uma sub-rotina
    pub fn OP_2NNN(&mut self) {
        let address = self.opcode & 0x0FFF_u16;
        self.stack[self.sp as usize] = self.pc;
        self.sp += 1;
        self.pc = address;
    }

    // Se Vx == kk, pula a próxima instrução
    pub fn OP_3XKK (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let byte = (self.opcode & 0x00FF_u16) as u8;
        
        if self.registers[Vx as usize] == byte {
            self.pc += 2;
        }
    }

    // Se Vx != kk, pula a próxima instrução
    pub fn OP_4XKK (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let byte = (self.opcode & 0x00FF_u16) as u8;
        
        if self.registers[Vx as usize] != byte {
            self.pc += 2;
        }
    }

    // Se Vx = Vy, pula a próxima instrução
    pub fn OP_5XY0 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        if self.registers[Vx as usize] == self.registers[Vy as usize] {
            self.pc += 2;
        }
    }

    // Define Vx = kk
    pub fn OP_6XKK (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let byte = (self.opcode & 0x00FF_u16) as u8;
        
        self.registers[Vx as usize] = byte;
    }

    // Define Vx = Vx + kk
    pub fn OP_7XKK (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let byte = (self.opcode & 0x00FF_u16) as u8;
        
        self.registers[Vx as usize] += byte;
    }
    
    // Define Vx = Vy
    pub fn OP_8XY0 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        self.registers[Vx as usize] = self.registers[Vy as usize];
    }

    // Define Vx = Vx | Vy
    pub fn OP_8XY1 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        self.registers[Vx as usize] |= self.registers[Vy as usize];
    }

    // Define Vx = Vx & Vy
    pub fn OP_8XY2 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        self.registers[Vx as usize] &= self.registers[Vy as usize];
    }

    // Define Vx = Vx ^ Vy
    pub fn OP_8XY3 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        self.registers[Vx as usize] ^= self.registers[Vy as usize];
    }

    // Define Vx = Vx + Vy
    pub fn OP_8XY4 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        let sum = self.registers[Vx as usize] as u16 + self.registers[Vy as usize] as u16;

        if sum > 255 {
            self.registers[0xF] = 1;
        } else {
            self.registers[0xF] = 0;
        }

        self.registers[Vx as usize] = sum as u8 & 0xFF_u8;
    }
    
    // Define Vx = Vx - Vy
    pub fn OP_8XY5 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        if self.registers[Vx as usize] > self.registers[Vy as usize] {
            self.registers[0xF] = 1;
        } else {
            self.registers[0xF] = 0;
        }

        self.registers[Vx as usize] -= self.registers[Vy as usize];
    }

    // Define Vx = Vx >> 1
    pub fn OP_8XY6 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;

        self.registers[0xF] = self.registers[Vx as usize] & 0x01_u8;

        self.registers[Vx as usize] >>= 1;
    }

    // Define Vx = Vy - Vx
    pub fn OP_8XY7 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        if self.registers[Vy as usize] > self.registers[Vx as usize] {
            self.registers[0xF] = 1;
        } else {
            self.registers[0xF] = 0;
        }
        
        self.registers[Vx as usize] = self.registers[Vy as usize] - self.registers[Vx as usize];
    }

    // Define Vx = Vx << 1
    pub fn OP_8XYE (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;

        self.registers[0xF] = self.registers[Vx as usize] & 0x80_u8 >> 7_u8;

        self.registers[Vx as usize] <<= 1;
    }

    // Se Vx != Vy, pula a próxima instrução
    pub fn OP_9XY0 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        
        if self.registers[Vx as usize] != self.registers[Vy as usize] {
            self.pc += 2;
        }
    }

    // Define I = NNN
    pub fn OP_ANNN (&mut self) {
        let address = self.opcode & 0x0FFF_u16;
        self.index = address;
    }

    // Jump to NNN + V0
    pub fn OP_BNNN (&mut self) {
        let address = self.opcode & 0x0FFF_u16;
        self.pc = address + self.registers[0] as u16;
    }

    // Define Vx = random byte AND kk
    pub fn OP_CXKK (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let byte = (self.opcode & 0x00FF_u16) as u8;
        
        let random_byte = self.random_byte();
        self.registers[Vx as usize] = random_byte & byte;
    }

    // Draw a sprite at (Vx, Vy) with height N
    pub fn OP_DXYN (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let Vy = (self.opcode & 0x00F0_u16) >> 4_u8;
        let height = (self.opcode & 0x000F_u16) as u8;
        
        let mut xPos = self.registers[Vx as usize] as usize % VIDEO_WIDTH;
        let mut yPos = self.registers[Vy as usize] as usize % VIDEO_HEIGHT;
        
        self.registers[0xF] = 0;

        for row in 0..height {
            let spriteByte = self.memory[self.index as usize + row as usize];

            for col in 0..8 {
                let spritePixel = spriteByte & (0x80_u8 >> col as u8);
                let idx = (yPos + row as usize) * VIDEO_WIDTH + (xPos + col);
                let screenPixel = &mut self.video[idx];

                if spritePixel != 0 {
                    if *screenPixel == 0xFFFFFFFF_u32 {
                        self.registers[0xF] = 1;
                    }

                    *screenPixel ^= 0xFFFFFFFF_u32;
                }
            }
        }
    }

    // Se a tecla Vx é pressionada, pula a próxima instrução
    pub fn OP_EX9E (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let key = self.registers[Vx as usize] as usize;

        if self.keypad[key] != 0 {
            self.pc += 2;
        }
    }

    // Se a tecla Vx não é pressionada, pula a próxima instrução
    pub fn OP_EXA1 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let key = self.registers[Vx as usize] as usize;

        if self.keypad[key] == 0 {
            self.pc += 2;
        }
    }

    // Define Vx = delay timer value
    pub fn OP_FX07 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        self.registers[Vx as usize] = self.delay_timer;
    }

    // Define Vx = tecla pressionada
    pub fn OP_FX0A (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        
        if self.keypad[0] != 0 {
            self.registers[Vx as usize] = 0;
        } else if self.keypad[1] != 0 {
            self.registers[Vx as usize] = 1;
        } else if self.keypad[2] != 0 {
            self.registers[Vx as usize] = 2;
        } else if self.keypad[3] != 0 {
            self.registers[Vx as usize] = 3;
        } else if self.keypad[4] != 0 {
            self.registers[Vx as usize] = 4;
        } else if self.keypad[5] != 0 {
            self.registers[Vx as usize] = 5;
        } else if self.keypad[6] != 0 {
            self.registers[Vx as usize] = 6;
        } else if self.keypad[7] != 0 {
            self.registers[Vx as usize] = 7;
        } else if self.keypad[8] != 0 {
            self.registers[Vx as usize] = 8;
        } else if self.keypad[9] != 0 {
            self.registers[Vx as usize] = 9;
        } else if self.keypad[10] != 0 {
            self.registers[Vx as usize] = 10;
        } else if self.keypad[11] != 0 {
            self.registers[Vx as usize] = 11;
        } else if self.keypad[12] != 0 {
            self.registers[Vx as usize] = 12;
        } else if self.keypad[13] != 0 {
            self.registers[Vx as usize] = 13;
        } else if self.keypad[14] != 0 {
            self.registers[Vx as usize] = 14;
        } else if self.keypad[15] != 0 {
            self.registers[Vx as usize] = 15;
        } else {
            self.pc -= 2;
        }
    }

    // Define delay timer = Vx
    pub fn OP_FX15 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        self.delay_timer = self.registers[Vx as usize];
    }

    // Define sound timer = Vx
    pub fn OP_FX18 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        self.sound_timer = self.registers[Vx as usize];
    }

    // Define I = I + Vx
    pub fn OP_FX1E (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        self.index += self.registers[Vx as usize] as u16;
    }

    // Define I = font address for digit Vx
    pub fn OP_FX29 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let digit = self.registers[Vx as usize] as usize;
        
        self.index = FONT_START_ADDRESS + (digit * 5) as u16;
    }

    // Store BCD representation of Vx in memory locations I, I+1, and I+2
    pub fn OP_FX33 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;
        let mut value = self.registers[Vx as usize];

        self.memory[self.index as usize + 2] = value % 10;
        value /= 10;

        self.memory[self.index as usize + 1] = value % 10;
        value /= 10;

        self.memory[self.index as usize] = value % 10;
    }

    // Store registers V0 to Vx in memory locations I, I+1, ..., I+x
    pub fn OP_FX55 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;

        for i in 0..=Vx as usize {
            self.memory[self.index as usize + i] = self.registers[i];
        }
    }

    // Fill registers V0 to Vx with values from memory locations I, I+1, ..., I+x
    pub fn OP_FX65 (&mut self) {
        let Vx = (self.opcode & 0x0F00_u16) >> 8_u8;

        for i in 0..=Vx as usize {
            self.registers[i] = self.memory[self.index as usize + i];
        }
    }
}