use macroquad::prelude::*;
use std::f32::consts::PI;

struct Orbital {
    n: i32,
    l: i32,
    m: i32,
}

impl Orbital {
    fn new(n: i32, l: i32, m: i32) -> Self {
        Self { n, l, m }
    }

    fn radial_part(&self, r: f32) -> f32 {
        let n = self.n as f32;
        let l = self.l as f32;
        
        // Very simplified radial part for visualization
        match (self.n, self.l) {
            (1, 0) => (-r).exp(), // 1s
            (2, 0) => (1.0 - 0.5 * r) * (-0.5 * r).exp(), // 2s
            (2, 1) => r * (-0.5 * r).exp(), // 2p
            (3, 0) => (1.0 - 2.0/3.0 * r + 2.0/27.0 * r * r) * (-r/3.0).exp(), // 3s
            (3, 1) => r * (1.0 - r/6.0) * (-r/3.0).exp(), // 3p
            (3, 2) => r * r * (-r/3.0).exp(), // 3d
            _ => (-r / n).exp() * r.powf(l),
        }
    }

    fn angular_part(&self, theta: f32, phi: f32) -> f32 {
        // Simplified spherical harmonics (real parts)
        match (self.l, self.m) {
            (0, 0) => 1.0, // s orbital
            (1, 0) => theta.cos(), // pz
            (1, 1) => theta.sin() * phi.cos(), // px
            (1, -1) => theta.sin() * phi.sin(), // py
            (2, 0) => 3.0 * theta.cos().powi(2) - 1.0, // dz^2
            (2, 1) => theta.sin() * theta.cos() * phi.cos(), // dxz
            (2, -1) => theta.sin() * theta.cos() * phi.sin(), // dyz
            (2, 2) => theta.sin().powi(2) * (2.0 * phi).cos(), // dx^2-y^2
            (2, -2) => theta.sin().powi(2) * (2.0 * phi).sin(), // dxy
            _ => 1.0,
        }
    }

    fn psi(&self, r: f32, theta: f32, phi: f32) -> f32 {
        self.radial_part(r) * self.angular_part(theta, phi)
    }

    fn probability_density(&self, r: f32, theta: f32, phi: f32) -> f32 {
        let p = self.psi(r, theta, phi);
        p * p
    }
}

fn generate_points(orbital: &Orbital, count: usize) -> Vec<(Vec3, f32)> {
    let mut points = Vec::new();
    let mut rng = ::rand::rng();
    use ::rand::RngExt;

    while points.len() < count {
        let r = rng.random_range(0.0..20.0);
        let theta = rng.random_range(0.0..PI);
        let phi = rng.random_range(0.0..2.0 * PI);
        
        let prob = orbital.probability_density(r, theta, phi);
        
        // Acceptance-rejection method
        if rng.random_range(0.0..1.0) < prob * 10.0 { // Scale prob for visualization
            let x = r * theta.sin() * phi.cos();
            let y = r * theta.sin() * phi.sin();
            let z = r * theta.cos();
            points.push((vec3(x, y, z), prob));
        }
    }
    points
}

#[macroquad::main("Electron Orbitals")]
async fn main() {
    let mut n = 1;
    let mut l = 0;
    let mut m = 0;
    let count = 1000;
    
    let mut orbital = Orbital::new(n, l, m);
    let mut points = generate_points(&orbital, count);
    
    let mut angle_x: f32 = 0.0;
    let mut angle_y: f32 = 0.0;

    loop {
        if is_key_pressed(KeyCode::Key1) { n = 1; l = 0; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key2) { n = 2; l = 0; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key3) { n = 2; l = 1; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key4) { n = 3; l = 0; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key5) { n = 3; l = 1; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key6) { n = 3; l = 2; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }

        if is_key_down(KeyCode::Left) { angle_y -= 0.05; }
        if is_key_down(KeyCode::Right) { angle_y += 0.05; }
        if is_key_down(KeyCode::Up) { angle_x -= 0.05; }
        if is_key_down(KeyCode::Down) { angle_x += 0.05; }

        clear_background(BLACK);

        set_camera(&Camera3D {
            position: vec3(angle_y.sin() * 20.0, angle_x.sin() * 20.0, angle_y.cos() * 20.0),
            up: vec3(0.0, 1.0, 0.0),
            target: vec3(0.0, 0.0, 0.0),
            ..Default::default()
        });

        draw_grid(20, 1.0, GRAY, DARKGRAY);

        for (pos, prob) in &points {
            let color = Color::from_rgba(
                (255.0 * (*prob * 2.0).min(1.0)) as u8,
                (255.0 * (1.0 - *prob * 2.0).max(0.0)) as u8,
                255,
                200
            );
            draw_sphere(*pos, 0.1, None, color);
        }

        set_default_camera();
        draw_text(&format!("Orbital: n={}, l={}, m={}", n, l, m), 10.0, 20.0, 20.0, WHITE);
        draw_text("Keys 1-6 to change orbitals, Arrows to rotate", 10.0, 40.0, 20.0, WHITE);

        next_frame().await
    }
}
