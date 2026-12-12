
pub struct App {
    pub quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self{
            quit: false,
        }
    }

    pub fn quit(&mut self) {
        self.quit = true;
    }

    pub fn tick(&mut self){}
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}