use std::fs;
use std::vec;

pub struct Memory {
    pub data: [u8; 4096],
}

impl Memory {
    pub fn new() -> Self {
        Memory { data: [0; 4096 ]}
    }

    pub fn load_rom(&mut self, path: &str) -> Result<usize, std::io::Error> {
        let ch8_data: Vec<u8> = fs::read(path)?;
        let ch8_datalen = ch8_data.len();

        if ch8_datalen > (4096 - 0x200) {
            return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "The length of data is more than the allocated 4KB memory"
            ));
        }

        self.data[0x200..0x200 + ch8_data.len()].copy_from_slice(&ch8_data);
        Ok(ch8_datalen)
    }


    pub fn read(&self, address: u16) -> u8 {
        return self.data[address as usize];
    }

    pub fn write(&mut self, address: u16, value: u8) {
        self.data[address as usize] = value;
    }

    pub fn debug_print(&self, from: usize, to: usize) {
        for i in from..to {
            print!("{:02X}", self.data[i]);
            if (i + 1) % 16 == 0  {
                println!();
            }
        }
    }
}
