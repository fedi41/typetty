use crossterm::event;
use ratatui::prelude::{Frame, Style, Stylize};
use tui_big_text::{BigText, PixelSize};



fn main() -> std::io::Result<()> {
    ratatui::run(|mut terminal| {
        loop {
            terminal.draw(render)?;
            if event::read()?.is_key_press() {
                break Ok(());
            }
        }
    })
}

fn render(frame: &mut Frame) {
    let big_text = BigText::builder()
        .pixel_size(PixelSize::Full)
        .style(Style::new().blue())
        .lines(vec![
            "green a the current very lively general book".white().into(),
        ])
        .left_aligned()
        .build();
    frame.render_widget(big_text, frame.size());
}
