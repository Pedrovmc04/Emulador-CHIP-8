use rand::Rng;
use rand::rngs::ThreadRng;

const START_ADDRESS: u16 = 0x200;
const FONT_START_ADDRESS: u16 = 0x50;
const FONT_SIZE: usize = 80;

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
            chip8.memory[FONT_START_ADDRESS + i as u16] = byte;
        }

        chip8
    }

    // Gera um byte aleatório entre 0 e 255
    pub fn random_byte(&mut self) -> u8 {
        self.rng.gen_range(0..=255)
    }

    // Carrega a ROM no chip8
    pub fn load_room(&mut self, path: &str) {
        let rom = std::fs::read(path).expect("Falha ao abrir a ROM");

        for (i, &byte) in rom.iter().enumerate() {
            self.memory[START_ADDRESS + i as u16] = byte;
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
}

