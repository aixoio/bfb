use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Direction, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, List, ListItem, ListState, Padding},
};

use crate::{app::ui::path_widget::PathWidget, files};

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
    Loading,
}

pub struct App {
    running: bool,
    path: String,
    files: Vec<String>,
    folders: Vec<String>,
    state: AppState,
    list_state: ListState,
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
            list_state: ListState::default().with_selected(Some(0)),
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        while self.running {
            match self.state() {
                AppState::Browsing => {
                    terminal.draw(|frame| self.draw(frame))?;
                    self.handle_events()?;
                }
                AppState::Loading => {
                    self.load()?;
                    self.state = AppState::Browsing;
                }
            }
        }
        Ok(())
    }

    fn enter(&mut self) -> anyhow::Result<()> {
        let path = &self.files_vec()[self.list_state.selected().unwrap_or(0)];
        self.path = format!("{}{}/", self.path, path);

        self.list_state.select(Some(0));

        self.load()
    }

    fn load(&mut self) -> anyhow::Result<()> {
        self.folders = files::folders(self.path())?;
        self.files = files::files(self.path())?;

        Ok(())
    }

    fn handle_events(&mut self) -> anyhow::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                if key_event.code == KeyCode::Char('c')
                    && key_event.modifiers.contains(KeyModifiers::CONTROL)
                {
                    self.exit();
                    return Ok(());
                }

                match key_event.code {
                    KeyCode::Up => self.list_state.select_previous(),
                    KeyCode::Down => self.list_state.select_next(),
                    KeyCode::Enter => self.enter()?,

                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.running = false
    }

    fn draw(&mut self, frame: &mut Frame) {
        let path_widget = PathWidget::build(self.path());

        let master = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(3), Constraint::Min(2)])
            .split(frame.area());

        let files_block = Block::bordered()
            .padding(Padding::horizontal(1))
            .border_type(BorderType::Rounded);
        let mut files_list = Vec::<ListItem>::new();

        files_list.push(ListItem::new(Line::from(Span::styled(
            format!("\u{f07b} {}", ".."),
            Style::default().gray(),
        ))));

        for folder in self.folders() {
            if folder.starts_with('.') {
                files_list.push(ListItem::new(Line::from(Span::styled(
                    format!("\u{f07b} {}", folder),
                    Style::default().gray(),
                ))));
            } else {
                files_list.push(ListItem::new(Line::from(Span::raw(format!(
                    "\u{f07b} {}",
                    folder
                )))));
            }
        }

        for file in self.files() {
            if file.starts_with('.') {
                files_list.push(ListItem::new(Line::from(Span::styled(
                    format!("\u{f15b} {}", file),
                    Style::default().gray(),
                ))));
            } else {
                files_list.push(ListItem::new(Line::from(Span::raw(format!(
                    "\u{f15b} {}",
                    file
                )))));
            }
        }

        let files = List::new(files_list)
            .block(files_block)
            .highlight_style(Style::new().on_blue().black());

        frame.render_widget(&path_widget, master[0]);
        frame.render_stateful_widget(&files, master[1], &mut self.list_state);
    }

    fn files_vec(&self) -> Vec<&str> {
        let mut files = vec![".."];

        files.extend(self.folders().iter().map(String::as_str));
        files.extend(self.files().iter().map(String::as_str));

        files
    }
}
