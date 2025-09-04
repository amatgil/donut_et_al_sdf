//! Raymarched donut, using sdfs
//! Result is a grid from [-1..1]^2 that animates on a terminal

use std::{f32::consts::TAU, thread::sleep, time::Duration};

// row major
type Board<const H: usize, const W: usize> = [[char; W]; H];

const H: usize = 30;
const W: usize = 80;
const FPS: u64 = 15;
const ANGLE_PER_FRAME: f32 = TAU / (1.35 * FPS as f32);

/// Ratio between character height/width (in terminal)
const CHAR_PROP: f32 = 2.0;

const BACKGROUND: char = '.';
const EPSILON: f32 = 0.001;

fn print_board<const H: usize, const W: usize>(b: &Board<H, W>) {
    print!("{}[2J", 27 as char);
    for row in b {
        for elem in row {
            print!("{elem}");
        }
        println!();
    }
}

/// Square, beacuse both x*x and x.powi(2) are ugly
fn sq(x: f32) -> f32 {
    x * x
}

/// Object is assumed to exist "centered at" the origin
/// Returns distance to object
fn sphere_sdf(x: f32, y: f32, z: f32) -> f32 {
    const R: f32 = 0.4;
    (sq(x) + sq(y) + sq(z)).sqrt() - R
}

/// Object is assumed to exist "centered at" the origin
/// Returns distance to object
fn donut_sdf(x: f32, y: f32, z: f32) -> f32 {
    const R: f32 = 0.4;
    const T: f32 = 0.3; // Distance between inner and outer radii
    let xy_d = (sq(x) + sq(y)).sqrt() - R;
    let d = (sq(xy_d) + sq(z)).sqrt();

    d - T / 2.0
}

fn rotate(x: f32, y: f32, z: f32, theta: f32) -> (f32, f32, f32) {
    // Through the magic of wolfram alpha!
    // This is (x,y,z)*Rz(theta)*Rx(theta)
    let (s, c) = theta.sin_cos();
    let rx = x * c - z * s;
    let rz = x * s + z * c;
    (rx, y, rz)
}

fn value_at(x: f32, y: f32, t: u32, sdf: impl Fn(f32, f32, f32) -> f32) -> char {
    const MAX_ITERS: u8 = 30;
    let mut z = -10.0;

    for _ in 0..MAX_ITERS {
        let (tx, ty, tz) = rotate(x, y, z, t as f32 * ANGLE_PER_FRAME);
        let min_dist = sdf(tx, ty, tz);

        if min_dist < 0.0 || min_dist < EPSILON {
            return '#';
        } else if min_dist > 10000. {
            return BACKGROUND;
        } else {
            z += min_dist;
        }
    }
    return BACKGROUND;
}

fn main() {
    let mut b = [[BACKGROUND; W]; H];

    let x_range = 3.0; // x axis will span -3..3
    let y_range = 3.0; // y axis will span -3..3

    let mut t = 0;

    loop {
        for (grid_y, row) in b.iter_mut().enumerate() {
            for (grid_x, elem) in row.iter_mut().enumerate() {
                let y =
                    (grid_y as f32 / H as f32 - 0.5) * y_range * H as f32 / W as f32 * CHAR_PROP;
                let x = (grid_x as f32 / W as f32 - 0.5) * x_range;
                *elem = value_at(x, y, t, donut_sdf);
            }
        }
        t += 1;
        print_board(&b);
        sleep(Duration::from_millis(1000 / FPS));
    }
}
