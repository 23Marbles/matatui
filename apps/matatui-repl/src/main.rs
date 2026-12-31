use crate::app::App;

mod app;

fn main() -> anyhow::Result<()> {
    let mut app = App::new();

    ratatui::run(|terminal| app.run(terminal))
}
