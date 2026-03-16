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
        
        match (self.n, self.l) {
            (1, 0) => (-r).exp(),
            (2, 0) => (1.0 - 0.5 * r) * (-0.5 * r).exp(),
            (2, 1) => r * (-0.5 * r).exp(),
            (3, 0) => (1.0 - 2.0/3.0 * r + 2.0/27.0 * r * r) * (-r/3.0).exp(),
            (3, 1) => r * (1.0 - r/6.0) * (-r/3.0).exp(),
            (3, 2) => r * r * (-r/3.0).exp(),
            _ => (-r / n).exp() * r.powf(l),
        }
    }

    fn angular_part(&self, theta: f32, phi: f32) -> f32 {
        match (self.l, self.m) {
            (0, 0) => 1.0,
            (1, 0) => theta.cos(),
            (1, 1) => theta.sin() * phi.cos(),
            (1, -1) => theta.sin() * phi.sin(),
            (2, 0) => 3.0 * theta.cos().powi(2) - 1.0,
            (2, 1) => theta.sin() * theta.cos() * phi.cos(),
            (2, -1) => theta.sin() * theta.cos() * phi.sin(),
            (2, 2) => theta.sin().powi(2) * (2.0 * phi).cos(),
            (2, -2) => theta.sin().powi(2) * (2.0 * phi).sin(),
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
        
        if rng.random_range(0.0..1.0) < prob * 10.0 {
            let x = r * theta.sin() * phi.cos();
            let y = r * theta.sin() * phi.sin();
            let z = r * theta.cos();
            points.push((vec3(x, y, z), prob));
        }
    }
    points
}

#[macroquad::main("Mouse Controlled Electron Orbitals")]
async fn main() {
    let mut n = 1;
    let mut l = 0;
    let mut m = 0;
    let count = 2000;
    
    let mut orbital = Orbital::new(n, l, m);
    let mut points = generate_points(&orbital, count);
    
    let mut angle_x: f32 = 0.0;
    let mut angle_y: f32 = 0.0;
    let mut last_mouse_pos = mouse_position();

    loop {
        if is_key_pressed(KeyCode::Key1) { n = 1; l = 0; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key2) { n = 2; l = 0; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key3) { n = 2; l = 1; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key4) { n = 3; l = 0; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key5) { n = 3; l = 1; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }
        if is_key_pressed(KeyCode::Key6) { n = 3; l = 2; m = 0; orbital = Orbital::new(n, l, m); points = generate_points(&orbital, count); }

        let mouse_pos = mouse_position();
        if is_mouse_button_down(MouseButton::Left) {
            let dx = mouse_pos.0 - last_mouse_pos.0;
            let dy = mouse_pos.1 - last_mouse_pos.1;
            angle_y += dx * 0.01;
            angle_x += dy * 0.01;
        }
        last_mouse_pos = mouse_pos;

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
        draw_text("Keys 1-6: Change orbitals | Left Click + Drag: Rotate", 10.0, 40.0, 20.0, WHITE);

        next_frame().await
    }
}
