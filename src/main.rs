use sfml::{graphics::{self, RenderTarget}, window};

fn main() -> anyhow::Result<()> {
    let mut window = graphics::RenderWindow::new(
        window::VideoMode::new(
            (1280u32, 720u32).into(),
            window::VideoMode::desktop_mode().bits_per_pixel,
        ),
        "Zeetris 2",
        window::Style::DEFAULT,
        window::window_enums::State::Windowed,
        &window::ContextSettings::default(),
    )?;

    window.set_framerate_limit(60);

    while window.is_open() {
        while let Some(event) = window.poll_event() {
            if event == window::Event::Closed {
                window.close();
            }
        }

        window.clear(graphics::Color::BLACK);
        window.display();
    }

    Ok(())
}
