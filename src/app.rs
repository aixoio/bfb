use ratatui::DefaultTerminal;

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
    path: Box<str>,
    files: Box<[Box<str>]>,
    folders: Box<[Box<str>]>,
    state: AppState,
}

impl App {
    getter!(running, bool);
    getter!(path, Box<str>);
    getter!(files, Box<[Box<str>]>);
    getter!(folders, Box<[Box<str>]>);
    getter!(state, AppState);

    pub fn build(path: Box<str>) -> Self {
        App {
            running: true,
            path,
            files: vec![].into_boxed_slice(),
            folders: vec![].into_boxed_slice(),
            state: AppState::Loading,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        unimplemented!()
    }
}
