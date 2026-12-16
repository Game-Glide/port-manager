pub fn draw_ui(frame: &mut ratatui::Frame, ports: Vec<i32>) {
    for port in ports {
        frame.render_widget(format!("Port {} is open", port), frame.area());
    }
}