use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Widget},
};

pub struct PathWidget<'a> {
    path: &'a str,
}

impl<'a> PathWidget<'a> {
    pub fn build(path: &'a str) -> Self {
        PathWidget { path }
    }
}

impl<'a> Widget for &PathWidget<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let path_widget = Paragraph::new(Line::from(vec![
            Span::styled("path:", Style::default().blue().bold()),
            Span::raw(format!(" {}", self.path)),
        ]))
        .block(Block::bordered().border_type(BorderType::Rounded));

        path_widget.render(area, buf);
    }
}
