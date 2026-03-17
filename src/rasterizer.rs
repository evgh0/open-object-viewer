use pixels::Pixels;


fn set_pixel(pixels: &mut Pixels, x: i32, y: i32) {
    let width = pixels.texture().width() as usize;
    let height = pixels.texture().height() as usize;

    if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
        return;
    }

    let index = (y as usize * width + x as usize) * 4;
    let frame = pixels.frame_mut();

    if index + 3 < frame.len() {
        frame[index] = 255;
        frame[index + 1] = 0;
        frame[index + 2] = 0;
        frame[index + 3] = 255;
    }
}


pub fn line(pixels: &mut Pixels, x1: i32, y1: i32, x2: i32, y2: i32) {
    let dx = (x2 - x1).abs();
    let dy = -(y2 - y1).abs();
    let sx = if x1 < x2 { 1 } else { -1 };
    let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx + dy;

    let mut x = x1;
    let mut y = y1;

    loop {
        set_pixel(pixels, x, y);
        if x == x2 && y == y2 { break; }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}