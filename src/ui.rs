use ratatui::{
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

pub fn render(_app: &mut App, frame: &mut Frame) {
    frame.render_widget(Paragraph::new(""),frame.area())
}