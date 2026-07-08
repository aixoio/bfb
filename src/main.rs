use bfb::app::App;
use clap::Parser;

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut terminal = ratatui::init();
    let mut app = App::build(args.path);
    let res = app.run(&mut terminal);
    ratatui::restore();

    res
}

#[derive(Parser)]
struct Args {
    path: String,
}
