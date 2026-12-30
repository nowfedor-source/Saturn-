#![no_std]
#![no_main]

// 2D pixel solar system: the crown flips planets, the crown press exits.
use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME};

cmf_wp2_app::entry!(main);

const S: i32 = 8; // size of one "pixel"
type Rgb = (u32, u32, u32);

// Sun, Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus, Neptune
const R: [i32; 9] = [21, 10, 16, 17, 13, 22, 13, 16, 16];
const COUNT: i32 = 9;

fn inside(x: i32, y: i32, cx: i32, cy: i32, r: i32) -> bool {
    (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r + r
}

fn any(x: i32, y: i32, spots: &[(i32, i32, i32)]) -> bool {
    spots.iter().any(|&(a, b, r)| inside(x, y, a, b, r))
}

fn surface(p: i32, x: i32, y: i32) -> Rgb {
    let noise = (x * 7 + y * 13 + x * y).rem_euclid(11);
    match p {
        0 => {
            if inside(x, y, 0, 0, 13) && noise > 2 { (255, 232, 90) }
            else if noise < 3 { (255, 130, 20) }
            else { (255, 180, 30) }
        }
        1 => {
            if any(x, y, &[(-3, -4, 2), (4, 1, 2), (-2, 5, 1), (3, -6, 1)]) { (105, 100, 96) }
            else if noise == 0 { (190, 184, 176) }
            else { (156, 150, 142) }
        }
        2 => match (y + (x * x) / 40 + 40) % 7 {
            0 | 1 => (240, 208, 140),
            2 => (200, 140, 70),
            _ => (224, 172, 96),
        },
        3 => {
            if y.abs() > 14 { (240, 248, 255) }
            else if any(x, y, &[(-8, -7, 4), (-5, -4, 3), (-4, 4, 3), (-3, 8, 2),
                                (7, -6, 4), (11, -5, 3), (6, 0, 3), (7, 4, 2), (11, 8, 2)]) {
                if noise < 4 { (44, 120, 52) } else { (72, 164, 70) }
            }
            else if any(x, y, &[(1, -10, 2), (3, -10, 1), (-11, 2, 1), (-1, 12, 2)]) { (225, 235, 245) }
            else { (30, 100, 205) }
        }
        4 => {
            if y < -10 { (240, 236, 230) }
            else if any(x, y, &[(-4, 1, 3), (-1, 2, 2), (2, 2, 2), (6, -3, 2)]) { (140, 62, 40) }
            else if noise == 0 { (225, 125, 75) }
            else { (198, 90, 50) }
        }
        5 => {
            if inside(x, y * 2, 7, 16, 5) { (185, 72, 48) }
            else {
                let w = y + if (x + 40) % 9 < 4 { 1 } else { 0 };
                match (w + 40) / 4 % 4 {
                    0 => (232, 214, 182),
                    1 => (190, 138, 96),
                    2 => (214, 180, 138),
                    _ => (160, 110, 80),
                }
            }
        }
        6 => match (y + 40) / 3 % 3 {
            0 => (236, 214, 150),
            1 => (214, 180, 112),
            _ => (190, 154, 96),
        },
        7 => {
            if (y + 40) % 10 < 2 { (132, 206, 214) } else { (156, 228, 232) }
        }
        _ => {
            if inside(x, y * 2, -5, 6, 4) { (30, 48, 130) }
            else if y == -5 && x > -2 && x < 10 { (170, 200, 255) }
            else { (58, 98, 220) }
        }
    }
}

fn cell(api: &Api, x: i32, y: i32, c: Rgb, light: u32) {
    let (r, g, b) = (c.0 * light / 100, c.1 * light / 100, c.2 * light / 100);
    let rgb = ((r >> 3) << 11 | (g >> 2) << 5 | b >> 3) as u16;
    api.rect((233 + x * S - S / 2) as i16, (233 + y * S - S / 2) as i16, S as u16, S as u16, rgb);
}

// Saturn's ring: a tilted ellipse band
fn ring(x: i32, y: i32) -> Option<(i32, Rgb)> {
    let v = y + x / 6;
    let within = |a: i32, b: i32| x * x * b * b + v * v * a * a <= a * a * b * b;
    if !within(27, 8) || within(17, 4) {
        return None;
    }
    let c = if !within(24, 7) { (170, 148, 112) }
        else if within(22, 6) { (226, 206, 160) }
        else { (90, 76, 56) };
    Some((v, c))
}

fn draw(api: &Api, p: i32) {
    api.rect(0, 0, api.width, api.height, 0x0000);
    let r = R[p as usize];
    for y in -28..=28 {
        for x in -28..=28 {
            let body = inside(x, y, 0, 0, r);
            if body {
                let d = x * 2 + y + ((x + y) & 1) * 2;
                let light = if p == 0 || d < r { 100 } else if d < r * 2 { 70 } else { 42 };
                cell(api, x, y, surface(p, x, y), light);
            } else if p == 0 && inside(x, y, 0, 0, r + 4)
                && (x == 0 || y == 0 || x.abs() == y.abs()) {
                cell(api, x, y, (255, 120, 0), 100);
            }
            if p == 6 {
                if let Some((v, c)) = ring(x, y) {
                    if v > 0 || !body {
                        cell(api, x, y, c, 100);
                    }
                }
            }
        }
    }
    api.show();
}

fn main(api: &'static Api) -> i32 {
    let mut planet = 0;
    draw(api, planet);
    loop {
        let Some(e) = api.event(u32::MAX) else { continue };
        match e.kind {
            BUTTON => return 0,
            CROWN => {
                planet = (planet + e.delta as i32).rem_euclid(COUNT);
                draw(api, planet);
            }
            PAUSE => loop {
                match api.event(u32::MAX).map(|e| e.kind) {
                    Some(RESUME) => break,
                    Some(BUTTON) => return 0,
                    _ => {}
                }
            },
            _ => {}
        }
    }
}
