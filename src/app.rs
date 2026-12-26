pub struct App {
    pub user_string: String,
    pub target_string: String,
}

impl App {
    pub fn new() -> Self {
        let instance = Self {
            user_string = String::new();
            target_string = String::new();
        }
        instance.generate_target_string();
        instance
    }
    pub fn generate_target_string() {
        target_string = String::from("target string test yeeaaahhh")
    }
}
