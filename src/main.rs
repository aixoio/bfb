use std::process::ExitCode;

use bfb::app::App;
use clap::Parser;
use owo_colors::OwoColorize;

fn main() -> ExitCode {
    let args = Args::parse();

    let mut terminal = ratatui::init();
    let mut app = App::build(args.path);
    let res = app.run(&mut terminal);
    ratatui::restore();

    if let Err(err) = res {
        eprintln!("{} {}", "error:".bright_red().bold(), err.bold());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[derive(Parser)]
struct Args {
    path: String,
}
