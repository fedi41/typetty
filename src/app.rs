use crossterm::event::{self, KeyCode};

use ratatui::{DefaultTerminal};
use ratatui::prelude::{Frame, Style, Span, Line};
use ratatui::widgets::{Block};
use ratatui::layout::{Constraint};

use color_eyre::Result;

use tui_big_text::{BigText, PixelSize};

use rand::seq::IndexedRandom;


const STRING_VIEW_WIDTH: usize = 30; // must be dividable by 2 
const WORDS: &str = include_str!("../wordlist.txt"); // include all the words!

pub struct App<'a> {
    pub user_string: String,
    pub target_string: String,
    pub words: Vec<&'a str>,
}

impl<'a> App<'_> {
    pub fn new() -> Self {
        let mut instance = Self {
            user_string : String::new(),
            target_string : String::new(),
            words : WORDS.lines().collect(),
        };
        instance.continue_target_string();
        instance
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
        self.continue_target_string();
    }
    fn delete_char(&mut self) {
        self.user_string.pop();
    }

    fn continue_target_string(&mut self) {
        let mut target_length = self.target_string.len();
        let mut user_length   = self.user_string  .len();
        while target_length - user_length < STRING_VIEW_WIDTH {
            self.add_word(); 
            target_length = self.target_string.len();
        }
    }

    fn add_word(&mut self) {
        self.target_string.push_str(self.words.choose(&mut rand::rng()).unwrap());
        self.target_string.push(' ');
    }


    fn render(&self, frame: &mut Frame) {
        let mut chars_user: Vec<char> = self.user_string.chars().collect();
        let mut chars_target: Vec<char> = self.target_string.chars().collect();

        let user_length = chars_user.len();

        chars_target.drain(0..(if user_length < STRING_VIEW_WIDTH / 2 { 0 } else { user_length - STRING_VIEW_WIDTH / 2 }));
        chars_user  .drain(0..(if user_length < STRING_VIEW_WIDTH / 2 { 0 } else { user_length - STRING_VIEW_WIDTH / 2 }));
        
        let target_length = chars_target.len();

        if target_length > STRING_VIEW_WIDTH {
            chars_target.drain((STRING_VIEW_WIDTH)..);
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
