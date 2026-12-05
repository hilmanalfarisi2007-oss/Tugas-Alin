mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// Vektor gaya dorong Zona Angin: w = (wx, wy) dalam piksel per frame.
// Dipakai di update(): v = u + w saat pemain berada di tile 3.
const WIND_X: f32 = 0.6;
const WIND_Y: f32 = 0.0;

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Zona Angin
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 0, 0, 3, 3, 3, 3, 3, 3, 3, 1],
    [1, 0, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    spotted: bool,
    spotted_count: u32,
    in_wind: bool,
    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),
            trainer_pos: Vec2::new(176.0, 96.0),
            trainer_dir: Vec2::new(-1.0, 0.0),
            spotted: false,
            spotted_count: 0,
            in_wind: false,
            input_mask: 0,
        };
        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    /// Berapa kali pemain mulai terdeteksi Trainer (tidak terlihat -> terlihat).
    pub fn get_spotted_count(&self) -> u32 {
        self.spotted_count
    }

    /// Dipakai frontend untuk memulihkan nilai tersimpan setelah login.
    pub fn set_spotted_count(&mut self, count: u32) {
        self.spotted_count = count;
    }

    pub fn is_in_wind(&self) -> bool {
        self.in_wind
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);

        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);

        if tile == 2 {
            // Lantai es: kecepatan berubah secara bertahap sehingga terasa licin.
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self
                    .player_vel
                    .add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        // Zona Angin (tile 3): penjumlahan vektor v = u + w setiap frame.
        // Di luar es, u dihitung ulang setiap frame sehingga efek angin tidak menumpuk.
        self.in_wind = tile == 3;
        if self.in_wind {
            self.player_vel = self.player_vel.add(Vec2::new(WIND_X, WIND_Y));
        }

        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self
                .player_vel
                .slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        if self.hits_wall(next.x, next.y) {
            self.player_vel = self
                .player_vel
                .slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        let was_spotted = self.spotted;
        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            72.0,
            60.0,
        );

        // Hitung hanya saat status berubah dari tidak terlihat menjadi terlihat.
        if self.spotted && !was_spotted {
            self.spotted_count = self.spotted_count.saturating_add(1);
        }

        self.render();
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;
        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;
        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;

        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);

                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + (px as usize)) * 4;
                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    /// Gambar panah searah vektor angin w di pusat tile (cx, cy).
    /// Poros mengikuti w_hat, sedangkan kepala panah dibentuk dari rotasi +/-135 derajat.
    fn draw_wind_arrow(&mut self, cx: i32, cy: i32) {
        let dir = Vec2::new(WIND_X, WIND_Y).normalize();
        let tip = dir.scale(4.0);
        let color = [200, 150, 40, 255];

        // Poros panah dari -4 sampai +4 sepanjang arah vektor angin.
        let mut dots: Vec<Vec2> = (-4..=4).map(|t| dir.scale(t as f32)).collect();

        // Kepala panah: rotasi +/-135 derajat.
        let (c, s) = (-0.7071_f32, 0.7071_f32);
        for sign in [1.0_f32, -1.0] {
            let sn = s * sign;
            let head = Vec2::new(
                dir.x * c - dir.y * sn,
                dir.x * sn + dir.y * c,
            );

            for t in 1..=3 {
                dots.push(tip.add(head.scale(t as f32)));
            }
        }

        for p in dots {
            let (x, y) = (cx + p.x.round() as i32, cy + p.y.round() as i32);
            self.draw_rect(x, y, 2, 2, color);
        }
    }

    fn render(&mut self) {
        for ty in 0..10 {
            for tx in 0..15 {
                let color = match MAP[ty][tx] {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    3 => [240, 225, 150, 255],
                    _ => [130, 200, 100, 255],
                };

                self.draw_rect(tx as i32 * 16, ty as i32 * 16, 16, 16, color);

                if MAP[ty][tx] == 3 {
                    self.draw_wind_arrow(tx as i32 * 16 + 8, ty as i32 * 16 + 8);
                }
            }
        }

        let (tx, ty) = (self.trainer_pos.x as i32, self.trainer_pos.y as i32);
        self.draw_rect(tx + 2, ty + 2, 12, 12, [40, 80, 220, 255]);

        // Indikator arah hadap Trainer.
        let face_x = tx + 7 + (self.trainer_dir.x * 4.0) as i32;
        let face_y = ty + 7 + (self.trainer_dir.y * 4.0) as i32;
        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        if self.spotted {
            self.draw_rect(tx + 6, ty - 12, 4, 8, [255, 50, 50, 255]);
            self.draw_rect(tx + 6, ty - 2, 4, 2, [255, 50, 50, 255]);
        }

        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
    }
}
