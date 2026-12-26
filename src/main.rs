//! Draws ui/example.slint with Slint's software renderer, saves the picture, and fails when the selected text is not white.
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize, PlatformError, Rgb8Pixel};
use std::rc::Rc;

slint::include_modules!();

const WIDTH: u32 = 300;
const HEIGHT: u32 = 60;

struct Headless(Rc<MinimalSoftwareWindow>);

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

fn main() {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(window.clone()))).unwrap();
    let example = Example::new().unwrap();
    window.set_size(PhysicalSize::new(WIDTH, HEIGHT));
    example.show().unwrap();
    slint::platform::update_timers_and_animations();
    let mut pixels = vec![Rgb8Pixel::default(); (WIDTH * HEIGHT) as usize];
    window.request_redraw();
    window.draw_if_needed(|renderer| {
        renderer.render(&mut pixels, WIDTH as usize);
    });

    let bytes: Vec<u8> = pixels.iter().flat_map(|pixel| [pixel.r, pixel.g, pixel.b]).collect();
    image::save_buffer("selected-text.png", &bytes, WIDTH, HEIGHT, image::ColorType::Rgb8).unwrap();

    let blue = pixels.iter().filter(|p| p.r < 9 && (112..=128).contains(&p.g) && p.b > 200).count();
    let black = pixels.iter().filter(|p| p.r < 9 && p.g < 9 && p.b < 9).count();
    let white = pixels.iter().filter(|p| p.r > 230 && p.g > 230 && p.b > 230).count();
    println!("pixels: selection blue {blue}, black {black}, white {white}");
    assert!(blue > 0, "the selection was not drawn");
    assert!(white > 0, "the selected text is not white");
}
