#[inline(always)]
pub fn pack(high: u8, low: u8) -> u8 {
    // this assumes that high is still within 0x0F,
    // not that it's already shifted into the high
    // position. So this packs two 00001110 bytes
    // into 11101110, or two 0x0E into 0xEE
    debug_assert!(high <= 15, "High out of range: {high}");
    debug_assert!(low <= 15, "Low out of range: {low}");
    ((high & 0x0F) << 4) | (low & 0x0F)
}

#[inline(always)]
pub fn unpack(packed: u8) -> (u8, u8) {
    (
        packed >> 4,    // high
        packed & 0x0F   // low
    )
}

pub struct FireFrameBuffer {
    width: usize,
    height: usize,
    buffer: Vec<u8>
}

impl FireFrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        // each lateral index is two values, not one, so we
        // divide the width by two
        let size = height * width.div_ceil(2);
        let buffer = vec![0u8; size];
        Self { width, height, buffer }
    }

    pub fn get2d(&self, x: usize, y: usize) -> u8 {
        let index = y * self.width.div_ceil(2) + (x / 2);
        let (high, low) = unpack(self.buffer[index]);
        if x%2 == 0 {
            high
        } else {
            low
        }
    }

    pub fn set2d(&mut self, x: usize, y: usize, val: u8) { 
        let index = y * self.width.div_ceil(2) + (x / 2);
        let (high, low) = unpack(self.buffer[index]);
        if x%2 == 0 {
            self.buffer[index] = pack(val, low);
        } else {
            self.buffer[index] = pack(high, val);
        }
    }

    pub fn set_row(&mut self, y: usize, val: u8) {
        let packed = pack(val, val);
        let start = y * self.width.div_ceil(2);
        let end = start + self.width.div_ceil(2);

        self.buffer[start..end].fill(packed);
    }

    pub fn step(&mut self, start_row: usize) {
        for y in (start_row + 1)..self.height - 1 {
            for x in 0..self.width {
                let index = y * self.width + x;
                let below = self.get2d(x, y - 1);

                let decay: u8 = rand::random_range(0..=1);
                let heat = below.saturating_sub(decay);

                let destination = index.saturating_sub(decay as usize);
                self.set2d(destination % self.width, destination / self.width, heat);
            }
        }
    }

    pub fn create_rgb_buf(&self) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::with_capacity(self.width * self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let heat = self.get2d(x, self.height - 1 - y) as f64;

                let t = heat / 15.0;
                let r = (255.0 * (1.0 - (-8.0 * t).exp())) as u32;
                let g = (255.0 * (1.0 - (-2.0 * t).exp())) as u32;
                let b = (255.0 * (8.0 * t).exp_m1() / 8.0_f64.exp_m1()) as u32;

                // Format: 0x00RRGGBB
                let rgb: u32 = (r << 16) | (g << 8) | b;

                out.push(rgb);
            }
        }
        out
    }
}
