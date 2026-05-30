use std::io;
use russula::RussulaApp;

fn main() -> io::Result<()> {
    let mut app = RussulaApp::new();
    ratatui::run(|terminal| app.run(terminal))
}
