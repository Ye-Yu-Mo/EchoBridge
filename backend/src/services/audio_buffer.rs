pub struct AudioBuffer {
    buffer: Vec<u8>,
}

impl AudioBuffer {
    pub fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    pub fn append(&mut self, chunk: &[u8]) {
        self.buffer.extend_from_slice(chunk);
    }

    pub fn size(&self) -> usize {
        self.buffer.len()
    }

    pub fn take(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.buffer)
    }
}
