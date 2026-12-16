use ratatui::crossterm;
use ratatui::{DefaultTerminal, Frame};

use crate::{backend::ports::find_ports, ui::draw::{self, draw_ui}};

mod ui;
mod backend;

static mut PORTS: Vec<i32> = vec![];

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let open_ports = find_ports().await;
    unsafe {
        PORTS = open_ports;
    }
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    unsafe {
        for port in &PORTS {
            frame.render_widget(format!("Port {} is Open", port), frame.area());
        }
    }
}