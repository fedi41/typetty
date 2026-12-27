use crossterm::event::{self, KeyCode};
use color_eyre::Result;
use ratatui::prelude::{Frame, Style, Span, Line};
use ratatui::widgets::{Block};
use tui_big_text::{BigText, PixelSize};
use ratatui::{DefaultTerminal};
use ratatui::layout::{Constraint};


const string_view_width: usize = 30; // must be dividable by 2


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
        let mut target_string = String::from("target string");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string.push_str("test ");
        target_string // we dont need to return a pointer, we can give this variable to other parts
                      // of the programm, without leaving it here! :)
    }


    fn render(&self, frame: &mut Frame) {
        let mut chars_user: Vec<char> = self.user_string.chars().collect();
        let mut chars_target: Vec<char> = self.target_string.chars().collect();

        let user_length = chars_user.len();

        chars_target.drain(0..(if user_length < string_view_width / 2 { 0 } else { user_length - string_view_width / 2 }));
        chars_user  .drain(0..(if user_length < string_view_width / 2 { 0 } else { user_length - string_view_width / 2 }));
        
        let target_length = chars_target.len();

        if target_length > string_view_width {
            chars_target.drain((string_view_width)..);
        }


        let user_length = chars_user.len();
        let target_length = chars_target.len();
        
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

        
        let string_block = Block::new();

        let big_string = BigText::builder()
            .pixel_size(PixelSize::Sextant)
            .lines(vec![
                Line::from(spans),
                {
                    let mut res = String::new();
                    for i in 0..target_length {
                        if i == user_length {
                            res.push('-');
                        } else {
                            res.push(' ');
                        }
                    }
                    res.into()
                }
            ])
            .centered()
            .block(string_block)
            .build();

        frame.render_widget(big_string, frame
            .area()
            //.centered(
            //Constraint::Length(big_string.width()),
            //Constraint::Length(10),)
            );
    }
}
