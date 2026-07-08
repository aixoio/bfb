use crossterm::event::{self, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    text::{Line, Span},
    widgets::{Block, BorderType, List, ListItem},
};

use crate::app::ui::path_widget::PathWidget;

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
        let path_widget = PathWidget::build(self.path());

        let master = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(3), Constraint::Min(2)])
            .split(frame.area());

        let files_block = Block::bordered().border_type(BorderType::Rounded);
        let mut files_list = Vec::<ListItem>::new();

        files_list.push(ListItem::new(Line::from(Span::raw(format!(
            "\u{f07b} {}",
            ".."
        )))));

        for folder in self.folders() {
            files_list.push(ListItem::new(Line::from(Span::raw(format!(
                "\u{f07b} {}",
                folder
            )))));
        }

        for file in self.files() {
            files_list.push(ListItem::new(Line::from(Span::raw(format!(
                "\u{f15b} {}",
                file
            )))));
        }

        let files = List::new(files_list).block(files_block);

        frame.render_widget(&path_widget, master[0]);
        frame.render_widget(&files, master[1]);
    }
}
