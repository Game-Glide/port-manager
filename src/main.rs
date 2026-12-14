use ratatui::crossterm;

use crate::ui::draw;

mod ui;
mod backend;

#[tokio::main]
async fn main() {
    let blocking_task = tokio::task::spawn_blocking(|| {
        ratatui::run(|mut terminal| {
            loop {
                terminal.draw(draw::draw_ui);
                if crossterm::event::read().unwrap().is_key_press() {
                    break;
                }
            }
        })
    });

    blocking_task.await.unwrap();
}