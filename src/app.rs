use crossterm::event::{self, KeyCode};

use std::time::{Duration, Instant};

use ratatui::{DefaultTerminal};
use ratatui::prelude::{Frame, Style, Span, Line, Stylize};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::layout::{Layout, Constraint, Direction};

use color_eyre::Result;

use tui_big_text::{BigText, PixelSize};

use rand::seq::IndexedRandom;



pub enum CurrentScreen {
    MainScreen,
    TypingScreen,
    ResultScreen,
}

const STRING_VIEW_WIDTH: usize = 40; // must be dividable by 2 
const WORDS: &str = include_str!("../wordlist.txt"); // include all the words!

pub struct App<'a> {
    pub current_screen: CurrentScreen,

    pub user_string: String,
    pub target_string: String,
    pub words: Vec<&'a str>,
    pub test_duration: Duration,
    pub start: Instant,
    pub running_test: bool,
    pub last_wpm: f64,
}

impl<'a> App<'_> {
    pub fn new() -> Self {
        let mut instance = Self {
            current_screen: CurrentScreen::MainScreen,
            user_string : String::new(),
            target_string : String::new(),
            words : WORDS.lines().collect(),
            test_duration: Duration::from_secs(0),
            start: Instant::now(),
            running_test: false,
            last_wpm: 0.0,
        };
        instance.continue_target_string();
        instance
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        // start of looooop
        loop {
            if let CurrentScreen::TypingScreen = self.current_screen {
                self.last_wpm = self.compute_wpm(&(Instant::now() - self.start));
                if Instant::now() - self.start >= self.test_duration && self.running_test { 
                    self.end_test();
                }
            }

            terminal.draw(|frame| self.render(frame))?;


            // handle keys
            if let Some(key) = event::read()?.as_key_press_event() {
                match self.current_screen {
                    CurrentScreen::TypingScreen => {
                        match key.code {
                            KeyCode::Esc => {
                                self.current_screen = CurrentScreen::MainScreen
                            },
                            KeyCode::Backspace       => self.delete_char(),
                            KeyCode::Char(to_insert) => self.enter_char(to_insert),
                            _ => {},
                        }
                    },
                    CurrentScreen::ResultScreen => {
                        match key.code {
                            KeyCode::Enter => {
                                self.current_screen = CurrentScreen::MainScreen
                            },
                            KeyCode::Esc => {
                                self.current_screen = CurrentScreen::MainScreen
                            },
                            _ => {},
                        }
                    },
                    CurrentScreen::MainScreen => {
                        match key.code {
                            KeyCode::Enter => {
                                self.open_typing_screen();
                            },
                            KeyCode::Char('q') => return Ok(()),
                            _ => {},
                        }
                    }
                }
            }
        }
    }

    fn open_typing_screen(&mut self) {
        self.current_screen = CurrentScreen::TypingScreen;
        self.running_test   = false;
        self.user_string    = String::new();
        self.target_string  = String::new();
        self.continue_target_string();
    }

    fn start_test(&mut self, seconds: u64) {
        self.test_duration = Duration::from_secs(seconds);  
        self.start = Instant::now();
        self.running_test = true;

        self.current_screen = CurrentScreen::TypingScreen;
    }

    fn end_test(&mut self) {
        self.last_wpm = self.compute_wpm(&self.test_duration);
        self.running_test = false;
        self.target_string = String::new();
        self.user_string   = String::new();

        self.current_screen = CurrentScreen::ResultScreen;

        //println!("test ended:");
        //println!("wpm - {}", self.last_wpm);
    }

    fn compute_wpm(&self, duration: &Duration) -> f64 {
        let correct_word_count = self.count_correct_words();

        let wpm = (correct_word_count as f64) / ((duration.as_millis() as f64)/60000.0);
        wpm
    }

    fn count_correct_words(&self) -> u32 {
        let chars_user: Vec<char> = self.user_string.chars().collect();
        let chars_target: Vec<char> = self.target_string.chars().collect();

        let mut correct_word_count = 0;
        let mut word_correct = true;
        for (i, c) in chars_target.iter().enumerate() {
            if chars_user.get(i) == Some(c) {
                if *c == ' ' {
                    if word_correct {
                        correct_word_count += 1;
                    }
                    word_correct = true; //reset the word
                }
            } else {
                word_correct = false;
            }
        }
        correct_word_count
    }

    fn enter_char(&mut self, c: char) {
        if !self.running_test {
            self.start_test(30);
        }

        self.user_string.push(c);
        self.continue_target_string();
    }
    fn delete_char(&mut self) {
        self.user_string.pop();
    }

    fn continue_target_string(&mut self) {
        let mut target_length = self.target_string.len();
        let user_length       = self.user_string  .len();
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
        match self.current_screen {
        CurrentScreen::TypingScreen => {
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
                .map(|(i, mut c)| {
                    if chars_user.get(i) == Some(c) {
                        if *c == ' ' {
                            c = &'·';
                        }
                        Span::styled(c.to_string(), Style::new().green())
                    } else if chars_user.get(i).is_none() 
                    {
                        if *c == ' ' {
                            c = &'·';
                        }
                        Span::styled(c.to_string(), Style::new().white())
                    } 
                    else 
                    {
                        if *c == ' ' {
                            c = &'·';
                        }
                        Span::styled(c.to_string(), Style::new().red())
                    }
                })
                .collect();

            let wpm = self.last_wpm;

            // --> RENDERING <-- //

            let outher_layout = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints(vec![
                    Constraint::Percentage(50),
                    Constraint::Percentage(50)
                ])
                .split(frame.area());

            let string_block = Block::new().bold();//.borders(Borders::ALL);

            let input_string = BigText::builder()
                .pixel_size(PixelSize::Octant)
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
                    },
                    (if wpm.is_nan() {"start typing".to_string()} else {format!("{wpm:.2}")}).yellow().into(),
                ])
                .centered()
                .block(string_block)
                .build();


            frame.render_widget(
                input_string, 
                outher_layout[0]
                );
            //frame.render_widget((Instant::now() - self.start).as_secs().to_string(), frame.area());
        },
        CurrentScreen::ResultScreen => {

            frame.render_widget("result", frame.area())
        },
        CurrentScreen::MainScreen => {
            let heading = BigText::builder()
                .pixel_size(PixelSize::HalfHeight)
                .lines(vec!["typetty".red().into()])
                .centered()
                .build();

            frame.render_widget(heading, frame.area())
        },
        }
    }
}
