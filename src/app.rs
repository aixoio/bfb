use crossterm::event::{self, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Style, Stylize},
    text::Text,
    widgets::{Block, BorderType, Borders, Paragraph, Widget},
};

mod ui;

#[macro_export]
macro_rules! getter {
    ($name:ident, $type:ty) => {
        pub fn $name(&self) -> &$type {
            &self.$name
        }
    };
}

pub enum AppState {
    Browsing,
    ExitConfirm,
    Loading,
}

pub struct App {
    running: bool,
    path: String,
    files: Vec<String>,
    folders: Vec<String>,
    state: AppState,
}

impl App {
    getter!(running, bool);
    getter!(path, String);
    getter!(files, Vec<String>);
    getter!(folders, Vec<String>);
    getter!(state, AppState);

    pub fn build(path: String) -> Self {
        App {
            running: true,
            path,
            files: vec![],
            folders: vec![],
            state: AppState::Loading,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> anyhow::Result<()> {
        match event::read()? {
            event::Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                if key_event.code == KeyCode::Char('c')
                    && key_event.modifiers.contains(KeyModifiers::CONTROL)
                {
                    self.exit();
                    return Ok(());
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.running = false
    }

    fn draw(&self, frame: &mut Frame) {
        let path_widget = Paragraph::new(format!("path: {}", self.path()).magenta()).block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title("Path"),
        );

        let master = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(1), Constraint::Min(2)])
            .margin(1)
            .split(frame.area());

        frame.render_widget(path_widget.clone(), master[0]);
        frame.render_widget(path_widget, master[1]);
    }
}
