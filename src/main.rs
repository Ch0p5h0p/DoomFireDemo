use minifb::{Window, WindowOptions, Scale, Key};

#[cfg(test)]
mod tests;
mod fire;

fn main() {
    let width = 320;
    let height = 200;

    let mut fire_fb = fire::FireFrameBuffer::new(width, height);
    fire_fb.set_row(0, 15);

    let mut window = Window::new(
        "Doom Fire Demo",
        width,
        height,
        WindowOptions {
            scale: Scale::X2,
            ..WindowOptions::default()
        },
    ).unwrap();

    window.set_target_fps(35);

    let mut buffer = vec![0x000000u32; width * height];

    while window.is_open() {
        if window.is_key_pressed(Key::Space, minifb::KeyRepeat::No) {
            if fire_fb.get2d(0, 0) == 15 {
                fire_fb.set_row(0, 0);
            } else {
                fire_fb.set_row(0, 15);
            }
        }

        if window.is_key_pressed(Key::Q, minifb::KeyRepeat::No) {
            break;
        }

        fire_fb.step(0);
        buffer = fire_fb.create_rgb_buf();
        window.update_with_buffer(&buffer, width, height).unwrap();
    }
}
