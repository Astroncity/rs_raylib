use raylib::prelude::*;

const SCREEN_W: i32 = 640;
const SCREEN_H: i32 = 360;

fn get_window_scale(width: i32, height: i32) -> f32 {
    (width as f32 / SCREEN_W as f32).min(height as f32 / SCREEN_H as f32)
}

fn draw_window(mut d: RaylibDrawHandle, s_width: i32, s_height: i32, target: &RenderTexture2D) {
    d.clear_background(Color::BLACK);
    let tw = target.texture.width as f32;
    let th = target.texture.height as f32;

    let rect1 = Rectangle::new(0.0, 0.0, tw, -th);
    let scale = get_window_scale(s_width, s_height);

    let sw = SCREEN_W as f32;
    let sh = SCREEN_H as f32;

    let x = (s_width as f32 - (sw * scale)) * 0.5;
    let y = (s_height as f32 - (sh * scale)) * 0.5;

    let rect2 = Rectangle::new(x, y, sw * scale, sh * scale);

    d.draw_texture_pro(
        target.texture(),
        rect1,
        rect2,
        Vector2::zero(),
        0.0,
        Color::WHITE,
    );
}

fn main_draw(rl: &mut RaylibHandle, thread: &RaylibThread, screen: &mut RenderTexture2D) {
   let mut t = rl.begin_texture_mode(&thread, screen); 
   t.draw_text("Cool text!", 100, 100, 12, Color::WHITE);
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_W, SCREEN_H)
        .title("Hello, World")
        .resizable()
        .build();


    let mut screen = rl.load_render_texture(&thread, SCREEN_W.try_into().unwrap(), SCREEN_H.try_into().unwrap()).unwrap();

    while !rl.window_should_close() {
        let w = rl.get_screen_width();
        let h = rl.get_screen_height();
        main_draw(&mut rl, &thread, &mut screen);
        rl.draw(&thread, |x| draw_window(x, w, h, &screen));
    }
}
