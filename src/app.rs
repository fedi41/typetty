use crossterm::event::{self, KeyCode, KeyEventKind};
use color_eyre::Result;
use ratatui::prelude::{Frame, Style, Stylize};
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
                    KeyCode::Char(to_insert) => self.enter_char(to_insert),
                    _ => {},
                }
            }
        }
    }

    fn enter_char(&mut self, c: char) {
        self.user_string.push(c);
    }

    fn generate_target_string() -> String {
        let target_string = String::from("target string test yeeaaahhh");
        target_string // we dont need to return a pointer, we can give this variable to other parts
                      // of the programm, without leaving it here! :)
                      //
    }

    fn render(&self, frame: &mut Frame) {
        let text = self.user_string.clone();
        let big_text = BigText::builder()
            .pixel_size(PixelSize::Full)
            .style(Style::new().blue())
            .lines(vec![
                text.white().into(),
            ])
            .left_aligned()
            .build();
        frame.render_widget(big_text, frame.size());
    }
}
