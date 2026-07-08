use bfb::app::App;

fn main() -> anyhow::Result<()> {
    let mut terminal = ratatui::init();
    let mut app = App::build("./".to_string().into_boxed_str());
    let res = app.run(&mut terminal);
    ratatui::restore();

    res
}
