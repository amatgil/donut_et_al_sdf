//! Raymarched donut, using sdfs
//! Result is a grid from [-1..1]^2 that animates on a terminal

use std::{
    f32::consts::TAU,
    thread::sleep,
    time::{Duration, SystemTime},
};

// row major always
type Mat = [[f32; 3]; 3];
type V = [f32; 3];

// ==== Parameters, yippee ====
/// In characters
const H: usize = 30;
/// In characters
const W: usize = 80;
/// In, uh, Frames Per Second
const FPS: u64 = 20;
/// In Radians Per Frame
const ANGLE_PER_FRAME: f32 = TAU / (3. * FPS as f32);
/// Must be normalized !!
const LIGHT_DIRECTION: V = [0.0, 1.0, 0.0];
/// Ratio of terminal character height/width
const CHAR_PROP: f32 = 2.0;
const BACKGROUND: char = ' ';
const EPSILON: f32 = 0.001;
const FROSTING_THRESHOLD: f32 = TAU / 3.0;
const COMPUTE_TIME_AVG_N: u32 = 100;

/// Object is assumed to exist "centered at" the origin
/// Returns distance to object
fn _sphere_sdf([x, y, z]: V) -> f32 {
    const R: f32 = 0.4;
    magnitude([x, y, z]) - R
}

/// Object is assumed to exist "centered at" the origin
/// Returns distance to object
fn donut_sdf([x, y, z]: V) -> f32 {
    const R: f32 = 0.7;
    const T: f32 = 0.5; // Distance between inner and outer radii
    let xy_d = (x * x + y * y).sqrt() - R;
    let d = (xy_d * xy_d + z * z).sqrt();

    d - T / 2.0
}

fn mat_mul(a: Mat, b: Mat) -> Mat {
    let mut res = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                res[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    res
}

fn normal_of(sdf: impl Fn(V) -> f32, [x, y, z]: V) -> [f32; 3] {
    const E: f32 = 0.001; // epsilon
    let nx = sdf([x + E, y, z]) - sdf([x - E, y, z]);
    let ny = sdf([x, y + E, z]) - sdf([x, y - E, z]);
    let nz = sdf([x, y, z + E]) - sdf([x, y, z - E]);
    let mag = magnitude([nx, ny, nz]);

    [nx / mag, ny / mag, nz / mag]
}

fn rotate(x: f32, y: f32, z: f32, theta: f32) -> [f32; 3] {
    // Through the magic of wikipedia
    // The thetas are slightly different to seem more random and unpredictable
    let tx = theta; // theta x
    let ty = theta * 1.1; // theta y
    let tz = theta * 1.05; // theta z
    let rot_x = [
        [1.0, 0.0, 0.0],
        [0.0, tx.cos(), -tx.sin()],
        [0.0, tx.sin(), tx.cos()],
    ];
    let rot_y = [
        [ty.cos(), 0.0, ty.sin()],
        [0.0, 1.0, 0.0],
        [-ty.sin(), 0.0, ty.cos()],
    ];
    let rot_z = [
        [tz.cos(), -tz.sin(), 0.0],
        [tz.sin(), tz.cos(), 0.0],
        [0.0, 0.0, 1.0],
    ];
    let rot = mat_mul(rot_x, mat_mul(rot_y, rot_z));

    let rx = x * rot[0][0] + y * rot[0][1] + z * rot[0][2];
    let ry = x * rot[1][0] + y * rot[1][1] + z * rot[1][2];
    let rz = x * rot[2][0] + y * rot[2][1] + z * rot[2][2];

    [rx, ry, rz]
}

fn angle_between(u: V, v: V) -> f32 {
    // thank you wikipedia: θ = cos⁻¹ [ (a · b) / (|a| |b|) ].
    let dot: f32 = u.iter().zip(v).map(|(a, b)| a * b).sum();
    let mag = magnitude(u) * magnitude(v);

    (dot / mag).acos()
}

fn magnitude(v: V) -> f32 {
    v.iter().map(|i| i * i).sum::<f32>().sqrt()
}

fn value_at(input_x: f32, input_y: f32, t: u32, sdf: impl Fn(V) -> f32) -> char {
    const MAX_ITERS: u8 = 30;
    let mut z = -10.0;

    for _ in 0..MAX_ITERS {
        let t = rotate(input_x, input_y, z, t as f32 * ANGLE_PER_FRAME);
        let min_dist = sdf(t);

        if min_dist < 0.0 || min_dist < EPSILON {
            if angle_between(LIGHT_DIRECTION, normal_of(sdf, t)) < FROSTING_THRESHOLD {
                return '·';
            } else {
                return 'o';
            }
        } else if min_dist > 10000. {
            return BACKGROUND;
        } else {
            z += min_dist;
        }
    }
    BACKGROUND
}

fn main() {
    let mut b = [[BACKGROUND; W]; H];

    let x_ran = 3.0; // x axis will span -3..3
    let y_ran = 3.0; // y axis will span -3..3

    let mut t = 0;

    let mut last_ran = SystemTime::now();
    let mut compute_time_avg = 0.0;
    loop {
        let delta_time = last_ran.elapsed().unwrap();
        if delta_time.as_micros() < 1_000_000 / FPS as u128 {
            sleep(
                (Duration::from_secs(1) / FPS as u32).saturating_sub(last_ran.elapsed().unwrap()),
            );
            continue;
        }
        // think-y part
        let before_thinking = SystemTime::now();
        for (grid_y, row) in b.iter_mut().enumerate() {
            for (grid_x, elem) in row.iter_mut().enumerate() {
                let y = (grid_y as f32 / H as f32 - 0.5) * y_ran * H as f32 / W as f32 * CHAR_PROP;
                let x = (grid_x as f32 / W as f32 - 0.5) * x_ran;
                *elem = value_at(x, y, t, donut_sdf);
            }
        }
        let after_thinking = SystemTime::now();
        t += 1;
        // print-y part
        let compute_time = after_thinking
            .duration_since(before_thinking)
            .unwrap()
            .as_secs_f32();
        print!("{}[2J", 27 as char);
        print!(
            "Computation framerate: {:07.2}FPS ({}s)",
            1. / compute_time_avg,
            compute_time_avg
        );
        compute_time_avg = compute_time_avg * (COMPUTE_TIME_AVG_N as f32 - 1.)
            / COMPUTE_TIME_AVG_N as f32
            + compute_time / COMPUTE_TIME_AVG_N as f32;
        for row in b {
            for elem in row {
                print!("{elem}");
            }
            println!();
        }
        last_ran = SystemTime::now();
    }
}
