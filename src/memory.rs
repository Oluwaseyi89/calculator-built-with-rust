pub struct Memory {
    value: Option<f64>,
}

impl Memory {
    pub fn new() -> Self {
        Memory { value: None }
    }
    
    pub fn store(&mut self, value: f64) {
        self.value = Some(value);
    }
    
    pub fn recall(&self) -> Option<f64> {
        self.value
    }
    
    pub fn clear(&mut self) {
        self.value = None;
    }
}