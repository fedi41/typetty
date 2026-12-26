use crossterm::event::{self, KeyCode};
use color_eyre::Result;
use ratatui::prelude::{Frame, Style, Span, Line};
use tui_big_text::{BigText, PixelSize};
use ratatui::{DefaultTerminal};


pub struct App {
    pub user_string: String,
    pub target_string: String,
}

impl App {
    pub fn new() -> Self {
        Self {
            user_string : String::new(),
            target_string : App::generate_target_string(),
        }
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        loop {
            terminal.draw(|frame| self.render(frame))?;

            if let Some(key) = event::read()?.as_key_press_event() {
                match key.code {
                    KeyCode::Esc => {
                        return Ok(());
                    },
                    KeyCode::Backspace => self.delete_char(),
                    KeyCode::Char(to_insert) => self.enter_char(to_insert),
                    _ => {},
                }
            }
        }
    }

    fn enter_char(&mut self, c: char) {
        self.user_string.push(c);
    }
    fn delete_char(&mut self) {
        self.user_string.pop();
    }

    fn generate_target_string() -> String {
        let target_string = String::from("target string test yeeaaahhh");
        target_string // we dont need to return a pointer, we can give this variable to other parts
                      // of the programm, without leaving it here! :)
    }


    fn render(&self, frame: &mut Frame) {
        let user_string = self.user_string.clone();
        let target_string = self.target_string.clone();

        let chars_user: Vec<char> = user_string.chars().collect();
        let chars_target: Vec<char> = target_string.chars().collect();
        
        let spans: Vec<Span> = chars_target 
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if chars_user.get(i) == Some(c) {
                    Span::styled(c.to_string(), Style::new().green())
                } else if chars_user.get(i).is_none() 
                {
                    Span::styled(c.to_string(), Style::new().white())
                } 
                else 
                {
                    Span::styled(c.to_string(), Style::new().red())
                }
            })
            .collect();
        
        let big_user_string = BigText::builder()
            .pixel_size(PixelSize::Full)
            .lines(vec![Line::from(spans)])
            .left_aligned()
            .build();

        frame.render_widget(big_user_string,   frame.area());
    }
}
