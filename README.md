# CHIP 8 emulator in Rust

## Components

- Memory = 4KB RAM
- Display = 64 x 32 px (monochrome)
- PC = A program counter which points to the current instruction in Memory
- I (16-bit index register) = Used to point at locations in Memory
- Stack (for 16-bit addresses) = To call subroutines/functions and return from them.
- Delay Timer = An 8-bit timer which is decremented at 60 Hz until it reaches 0
- Sound Timer = An 8-bit timer which functions like delay timer but beeps as long as its not 0
- 16 8-bit (1 byte) registers = General purpose registers numbered from 0 to F.
    - ie., 0 through 15 in decimal, ```V0``` through ```VF```
    - ```VF``` is also used as a flag register; many instructions will set it to either 0 or 1 based on some rule, for example, using it as a carry flag


