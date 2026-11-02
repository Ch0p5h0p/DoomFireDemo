# DoomFireDemo

An implementation of DOOM's fire algorithm (sorta)

## The Algorithm
To initialize, set a fuel row to be constantly set to the maximum value

For every cell, the step looks like this:
```Rust
let index = y * self.width + x;
let below = self.get2d(x, y - 1);

let decay: u8 = rand::random_range(0..=1);
let heat = below.saturating_sub(decay);

let destination = index.saturating_sub(decay as usize);
self.set2d(destination % self.width, destination / self.width, heat);
```

Colors are generated according to a little math:
```Rust
let heat = self.get2d(x, self.height - 1 - y) as f64;
let t = heat / 15.0;

let r = (255.0 * (1.0 - (-8.0 * t).exp())) as u32;
let g = (255.0 * (1.0 - (-2.0 * t).exp())) as u32;
let b = (255.0 * (8.0 * t).exp_m1() / 8.0_f64.exp_m1()) as u32;
```

and then `r`, `g`, and `b` are packed into a single `u32` in the form `0x00RRGGBB` to be displayed by `minifb`
