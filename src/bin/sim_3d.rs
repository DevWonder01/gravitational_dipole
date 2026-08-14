use macroquad::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ParticleType {
    PositiveMass,
    NegativeMass,
    TestParticle,
    HeavyBody,
}

#[derive(Clone)]
pub struct Body3D {
    pub id: usize,
    pub pos: Vec3,
    pub vel: Vec3,
    pub acc: Vec3,
    pub mass: f32,
    pub radius: f32,
    pub p_type: ParticleType,
    pub trail: Vec<Vec3>,
    pub color: Color,
}

#[derive(Clone)]
pub struct Dipole3D {
    pub pos_idx: usize,
    pub neg_idx: usize,
    pub target_dist: f32,
    pub is_rigid: bool,
    pub stiffness: f32,
}

#[derive(Clone)]
pub struct Camera3DState {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
    pub fov: f32,
    pub is_dragging: bool,
    pub last_mouse_pos: Vec2,
}

impl Default for Camera3DState {
    fn default() -> Self {
        Self {
            yaw: 0.6,
            pitch: 0.4,
            distance: 120.0,
            target: Vec3::ZERO,
            fov: 45.0,
            is_dragging: false,
            last_mouse_pos: Vec2::ZERO,
        }
    }
}

pub struct SimConfig3D {
    pub g_const: f32,
    pub softening: f32,
    pub dt: f32,
    pub is_paused: bool,
    pub show_trails: bool,
    pub show_vectors: bool,
    pub show_field_grid: bool,
    pub show_bounding_box: bool,
    pub show_hud: bool,
    pub max_trail_len: usize,
    pub field_grid_res: usize,
}

impl Default for SimConfig3D {
    fn default() -> Self {
        Self {
            g_const: 1000.0,
            softening: 10.0,
            dt: 0.016,
            is_paused: false,
            show_trails: true,
            show_vectors: true,
            show_field_grid: false,
            show_bounding_box: true,
            show_hud: true,
            max_trail_len: 250,
            field_grid_res: 6,
        }
    }
}

pub struct World3D {
    pub bodies: Vec<Body3D>,
    pub dipoles: Vec<Dipole3D>,
    pub config: SimConfig3D,
    pub camera_state: Camera3DState,
    pub time: f32,
    pub selected_preset: usize,
    next_id: usize,
}

impl World3D {
    pub fn new() -> Self {
        let mut world = Self {
            bodies: Vec::new(),
            dipoles: Vec::new(),
            config: SimConfig3D::default(),
            camera_state: Camera3DState::default(),
            time: 0.0,
            selected_preset: 0,
            next_id: 1,
        };
        world.load_preset(0);
        world
    }

    pub fn load_preset(&mut self, index: usize) {
        self.bodies.clear();
        self.dipoles.clear();
        self.time = 0.0;
        self.selected_preset = index;

        match index {
            0 => {
                // 1. Full 3D Self-Accelerating Dipole Drive
                self.create_dipole(Vec3::new(-15.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 100.0, 25.0, true);
            }
            1 => {
                // 2. Spinning 3D Torsion Dipole
                let d_idx = self.create_dipole(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 120.0, 30.0, true);
                if let Some(dipole) = self.dipoles.get(d_idx) {
                    self.bodies[dipole.pos_idx].vel = Vec3::new(0.0, 0.0, 15.0);
                    self.bodies[dipole.neg_idx].vel = Vec3::new(0.0, 0.0, 15.0);
                }
            }
            2 => {
                // 3. Heavy Gravity Well Orbit
                self.add_body(Body3D {
                    id: self.next_id,
                    pos: Vec3::ZERO,
                    vel: Vec3::ZERO,
                    acc: Vec3::ZERO,
                    mass: 5000.0,
                    radius: 6.0,
                    p_type: ParticleType::HeavyBody,
                    trail: Vec::new(),
                    color: Color::new(1.0, 0.85, 0.2, 1.0),
                });
                self.next_id += 1;

                self.create_dipole(Vec3::new(45.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 80.0, 15.0, true);
                if let Some(dipole) = self.dipoles.last() {
                    let v_orbit = Vec3::new(0.0, 0.0, 12.0);
                    self.bodies[dipole.pos_idx].vel = v_orbit;
                    self.bodies[dipole.neg_idx].vel = v_orbit;
                }
            }
            3 => {
                // 4. Binary Dipole Collision in 3D
                self.create_dipole(Vec3::new(-45.0, -10.0, 0.0), Vec3::new(1.0, 0.0, 0.0), 100.0, 20.0, true);
                if let Some(dipole) = self.dipoles.last() {
                    self.bodies[dipole.pos_idx].vel = Vec3::new(8.0, 0.0, 0.0);
                    self.bodies[dipole.neg_idx].vel = Vec3::new(8.0, 0.0, 0.0);
                }

                self.create_dipole(Vec3::new(45.0, 10.0, 5.0), Vec3::new(-1.0, 0.0, 0.0), 100.0, 20.0, true);
                if let Some(dipole) = self.dipoles.last() {
                    self.bodies[dipole.pos_idx].vel = Vec3::new(-8.0, 0.0, 0.0);
                    self.bodies[dipole.neg_idx].vel = Vec3::new(-8.0, 0.0, 0.0);
                }
            }
            4 => {
                // 5. 3D Particle Swarm Cloud
                self.create_dipole(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), 150.0, 30.0, true);
                let num_particles = 40;
                for i in 0..num_particles {
                    let angle = (i as f32 / num_particles as f32) * TAU;
                    let rad = 35.0 + (i % 5) as f32 * 6.0;
                    let z_off = ((i as f32 * 1.7).sin()) * 20.0;
                    let px = rad * angle.cos();
                    let py = rad * angle.sin();
                    let pz = z_off;
                    let speed = (self.config.g_const * 150.0 / (rad + 10.0)).sqrt() * 0.4;
                    let vx = -speed * angle.sin();
                    let vy = speed * angle.cos();

                    self.add_body(Body3D {
                        id: self.next_id,
                        pos: Vec3::new(px, py, pz),
                        vel: Vec3::new(vx, vy, 0.0),
                        acc: Vec3::ZERO,
                        mass: 1.0,
                        radius: 1.2,
                        p_type: ParticleType::TestParticle,
                        trail: Vec::new(),
                        color: Color::new(0.7, 0.9, 1.0, 0.8),
                    });
                    self.next_id += 1;
                }
            }
            _ => {}
        }
    }

    pub fn add_body(&mut self, body: Body3D) -> usize {
        self.bodies.push(body);
        self.bodies.len() - 1
    }

    pub fn create_dipole(
        &mut self,
        center: Vec3,
        dir: Vec3,
        mass_val: f32,
        separation: f32,
        is_rigid: bool,
    ) -> usize {
        let dir_norm = if dir.length_squared() > 1e-5 { dir.normalize() } else { Vec3::X };
        let half_sep = dir_norm * (separation * 0.5);

        let pos_body = Body3D {
            id: self.next_id,
            pos: center + half_sep,
            vel: Vec3::ZERO,
            acc: Vec3::ZERO,
            mass: mass_val.abs(),
            radius: 3.5,
            p_type: ParticleType::PositiveMass,
            trail: Vec::new(),
            color: Color::new(1.0, 0.25, 0.25, 1.0),
        };
        self.next_id += 1;

        let neg_body = Body3D {
            id: self.next_id,
            pos: center - half_sep,
            vel: Vec3::ZERO,
            acc: Vec3::ZERO,
            mass: -mass_val.abs(),
            radius: 3.5,
            p_type: ParticleType::NegativeMass,
            trail: Vec::new(),
            color: Color::new(0.25, 0.65, 1.0, 1.0),
        };
        self.next_id += 1;

        let pos_idx = self.add_body(pos_body);
        let neg_idx = self.add_body(neg_body);

        let dipole = Dipole3D {
            pos_idx,
            neg_idx,
            target_dist: separation,
            is_rigid,
            stiffness: 1500.0,
        };
        self.dipoles.push(dipole);
        self.dipoles.len() - 1
    }

    pub fn update(&mut self) {
        if self.config.is_paused {
            return;
        }

        let dt = self.config.dt;
        let n = self.bodies.len();
        let mut forces = vec![Vec3::ZERO; n];

        // 1. Gravitational Forces between all body pairs
        for i in 0..n {
            for j in (i + 1)..n {
                let diff = self.bodies[j].pos - self.bodies[i].pos;
                let dist_sq = diff.length_squared() + self.config.softening * self.config.softening;
                let dist = dist_sq.sqrt();
                let dir = diff / dist;

                let f_mag = self.config.g_const * self.bodies[i].mass * self.bodies[j].mass / dist_sq;
                let force_ij = dir * f_mag;

                forces[i] += force_ij;
                forces[j] -= force_ij;
            }
        }

        // 2. Dipole Distance Constraint Forces
        for dipole in &self.dipoles {
            if dipole.pos_idx < n && dipole.neg_idx < n {
                let pos_p = self.bodies[dipole.pos_idx].pos;
                let pos_n = self.bodies[dipole.neg_idx].pos;
                let delta = pos_p - pos_n;
                let curr_dist = delta.length();

                if curr_dist > 1e-4 {
                    let dir = delta / curr_dist;
                    let error = curr_dist - dipole.target_dist;

                    if dipole.is_rigid {
                        let spring_f = dir * (error * dipole.stiffness);
                        forces[dipole.pos_idx] -= spring_f;
                        forces[dipole.neg_idx] += spring_f;
                    }
                }
            }
        }

        // 3. Acceleration & Velocity Integration
        for i in 0..n {
            let body = &mut self.bodies[i];
            body.acc = forces[i] / body.mass;
            body.vel += body.acc * dt;
            body.pos += body.vel * dt;

            // Update trails
            if self.config.show_trails {
                if body.trail.last().map_or(true, |last_p| (*last_p - body.pos).length_squared() > 1.0) {
                    body.trail.push(body.pos);
                    if body.trail.len() > self.config.max_trail_len {
                        body.trail.remove(0);
                    }
                }
            }
        }

        // Enforce rigid position constraints for high precision
        for dipole in &self.dipoles {
            if dipole.is_rigid && dipole.pos_idx < n && dipole.neg_idx < n {
                let p_pos = self.bodies[dipole.pos_idx].pos;
                let n_pos = self.bodies[dipole.neg_idx].pos;
                let center = (p_pos + n_pos) * 0.5;
                let delta = p_pos - n_pos;
                let len = delta.length();
                if len > 1e-4 {
                    let dir = delta / len;
                    let half_d = dir * (dipole.target_dist * 0.5);
                    self.bodies[dipole.pos_idx].pos = center + half_d;
                    self.bodies[dipole.neg_idx].pos = center - half_d;
                }
            }
        }

        self.time += dt;
    }

    pub fn handle_input(&mut self) {
        // Orbit camera rotation with mouse drag
        if is_mouse_button_down(MouseButton::Right) || (is_mouse_button_down(MouseButton::Left) && is_key_down(KeyCode::LeftShift)) {
            let mouse_pos = vec2(mouse_position().0, mouse_position().1);
            if self.camera_state.is_dragging {
                let delta = mouse_pos - self.camera_state.last_mouse_pos;
                self.camera_state.yaw -= delta.x * 0.008;
                self.camera_state.pitch = (self.camera_state.pitch + delta.y * 0.008).clamp(-1.5, 1.5);
            }
            self.camera_state.is_dragging = true;
            self.camera_state.last_mouse_pos = mouse_pos;
        } else {
            self.camera_state.is_dragging = false;
        }

        // Mouse wheel zoom
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.camera_state.distance = (self.camera_state.distance - wheel * 5.0).clamp(10.0, 500.0);
        }
    }

    pub fn get_camera_position(&self) -> Vec3 {
        let y_sin = self.camera_state.yaw.sin();
        let y_cos = self.camera_state.yaw.cos();
        let p_sin = self.camera_state.pitch.sin();
        let p_cos = self.camera_state.pitch.cos();

        let x = self.camera_state.target.x + self.camera_state.distance * p_cos * y_sin;
        let y = self.camera_state.target.y + self.camera_state.distance * p_sin;
        let z = self.camera_state.target.z + self.camera_state.distance * p_cos * y_cos;

        Vec3::new(x, y, z)
    }

    pub fn draw(&self) {
        clear_background(Color::new(0.04, 0.05, 0.08, 1.0));

        let cam_pos = self.get_camera_position();
        set_camera(&Camera3D {
            position: cam_pos,
            target: self.camera_state.target,
            up: Vec3::Y,
            fovy: self.camera_state.fov,
            aspect: None,
            projection: Projection::Perspective,
            render_target: None,
        });

        // 1. Draw 3D Bounding Grid Box
        if self.config.show_bounding_box {
            draw_cube_wires(Vec3::ZERO, Vec3::splat(120.0), Color::new(0.2, 0.35, 0.5, 0.4));
            draw_grid(20, 5.0);
        }

        // 2. Draw 3D Particle Trails
        if self.config.show_trails {
            for body in &self.bodies {
                if body.trail.len() > 1 {
                    for i in 0..(body.trail.len() - 1) {
                        let alpha = (i as f32 / body.trail.len() as f32) * 0.8;
                        let col = Color::new(body.color.r, body.color.g, body.color.b, alpha);
                        draw_line_3d(body.trail[i], body.trail[i + 1], col);
                    }
                }
            }
        }

        // 3. Draw Dipole Connecting Rods
        for dipole in &self.dipoles {
            if dipole.pos_idx < self.bodies.len() && dipole.neg_idx < self.bodies.len() {
                let p1 = self.bodies[dipole.pos_idx].pos;
                let p2 = self.bodies[dipole.neg_idx].pos;
                draw_line_3d(p1, p2, Color::new(0.9, 0.8, 0.3, 0.85));
            }
        }

        // 4. Draw 3D Particle Bodies & Vectors
        for body in &self.bodies {
            draw_sphere(body.pos, body.radius, None, body.color);

            if self.config.show_vectors {
                if body.vel.length_squared() > 0.1 {
                    let v_end = body.pos + body.vel * 0.5;
                    draw_line_3d(body.pos, v_end, Color::new(1.0, 0.9, 0.2, 1.0));
                }
                if body.acc.length_squared() > 0.1 {
                    let a_end = body.pos + body.acc * 0.2;
                    draw_line_3d(body.pos, a_end, Color::new(0.2, 1.0, 0.4, 1.0));
                }
            }
        }

        // 5. Draw 3D Gravitational Vector Field Arrows
        if self.config.show_field_grid {
            let res = self.config.field_grid_res as i32;
            let step = 80.0 / (res as f32);
            let start = -40.0;

            for ix in 0..res {
                for iy in 0..res {
                    for iz in 0..res {
                        let p = Vec3::new(
                            start + ix as f32 * step,
                            start + iy as f32 * step,
                            start + iz as f32 * step,
                        );

                        let mut g_field = Vec3::ZERO;
                        for body in &self.bodies {
                            let diff = body.pos - p;
                            let r_sq = diff.length_squared() + self.config.softening;
                            let r = r_sq.sqrt();
                            if r > 2.0 {
                                g_field += (diff / r) * (self.config.g_const * body.mass / r_sq);
                            }
                        }

                        let mag = g_field.length();
                        if mag > 0.1 {
                            let dir = g_field / mag;
                            let arrow_len = (mag * 0.05).clamp(1.0, step * 0.8);
                            let end_p = p + dir * arrow_len;
                            let col = if g_field.x > 0.0 {
                                Color::new(0.3, 0.7, 1.0, 0.4)
                            } else {
                                Color::new(1.0, 0.4, 0.3, 0.4)
                            };
                            draw_line_3d(p, end_p, col);
                        }
                    }
                }
            }
        }

        set_default_camera();
    }
}

#[macroquad::main("3D Gravitational Dipole Physics Simulation")]
async fn main() {
    let mut world = World3D::new();

    loop {
        world.handle_input();
        world.update();
        world.draw();

        // Native egui 2D UI overlay on top of 3D canvas
        egui_macroquad::ui(|egui_ctx: &egui::CtxRef| {
            // Telemetry HUD Window
            if world.config.show_hud {
                egui::Window::new("3D Telemetry HUD")
                    .default_pos(egui::pos2(screen_width() - 360.0, 20.0))
                    .default_width(340.0)
                    .resizable(true)
                    .collapsible(true)
                    .show(egui_ctx, |ui: &mut egui::Ui| {
                        ui.heading("Full 3D Dipole Kinematics");
                        ui.separator();

                        if let Some(dipole) = world.dipoles.first() {
                            if dipole.pos_idx < world.bodies.len() && dipole.neg_idx < world.bodies.len() {
                                let p_body = &world.bodies[dipole.pos_idx];
                                let n_body = &world.bodies[dipole.neg_idx];

                                let m = p_body.mass.abs();
                                let d = (p_body.pos - n_body.pos).length();
                                let a_theory = world.config.g_const * m / (d * d + 1e-4);
                                let p_m = m * d;

                                let rel_v = (p_body.vel + n_body.vel) * 0.5;
                                let v_mag = rel_v.length();

                                ui.label(format!("Mass m: {:.1} kg", m));
                                ui.label(format!("Separation d: {:.1} m", d));
                                ui.colored_label(egui::Color32::from_rgb(100, 200, 255), format!("Dipole Moment p_m = m d: {:.1} kg.m", p_m));
                                ui.colored_label(egui::Color32::from_rgb(100, 255, 100), format!("3D Self-Acc a = Gm/d^2: {:.2} m/s^2", a_theory));
                                ui.colored_label(egui::Color32::from_rgb(255, 230, 100), format!("3D Velocity v: {:.1} m/s", v_mag));
                                ui.colored_label(egui::Color32::from_rgb(255, 160, 100), "Inertial Force F_i = -m(-a) + m(a) = 0.0 N");
                                ui.label(format!("Sim Time: {:.2} s", world.time));
                                ui.colored_label(egui::Color32::from_rgb(50, 255, 100), "3D Disjunction Field Drive Active");
                            }
                        } else {
                            ui.label("No active 3D dipole in scene");
                        }
                    });
            }

            // Controls Window
            egui::Window::new("3D Dipole Simulation Controls")
                .default_pos(egui::pos2(20.0, 20.0))
                .default_width(320.0)
                .resizable(true)
                .collapsible(true)
                .show(egui_ctx, |ui: &mut egui::Ui| {
                    ui.heading("3D Presets");
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.selectable_label(world.selected_preset == 0, "1. Self-Acc Drive").clicked() {
                            world.load_preset(0);
                        }
                        if ui.selectable_label(world.selected_preset == 1, "2. 3D Torsion").clicked() {
                            world.load_preset(1);
                        }
                        if ui.selectable_label(world.selected_preset == 2, "3. Gravity Well").clicked() {
                            world.load_preset(2);
                        }
                    });
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.selectable_label(world.selected_preset == 3, "4. 3D Collision").clicked() {
                            world.load_preset(3);
                        }
                        if ui.selectable_label(world.selected_preset == 4, "5. 3D Swarm Cloud").clicked() {
                            world.load_preset(4);
                        }
                    });

                    ui.separator();
                    ui.heading("Physics Controls");
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.button(if world.config.is_paused { "Resume" } else { "Pause" }).clicked() {
                            world.config.is_paused = !world.config.is_paused;
                        }
                        if ui.button("Reset Preset").clicked() {
                            world.load_preset(world.selected_preset);
                        }
                    });

                    ui.add(egui::Slider::new(&mut world.config.g_const, 10.0..=5000.0).text("Gravitational G"));
                    ui.add(egui::Slider::new(&mut world.config.softening, 1.0..=50.0).text("Force Softening"));
                    ui.add(egui::Slider::new(&mut world.config.dt, 0.001..=0.05).text("Time Step dt"));

                    if let Some(dipole) = world.dipoles.first_mut() {
                        ui.separator();
                        ui.heading("3D Dipole Rod");
                        ui.checkbox(&mut dipole.is_rigid, "Rigid Distance Constraint");
                        ui.add(egui::Slider::new(&mut dipole.target_dist, 5.0..=150.0).text("Separation d"));
                        ui.add(egui::Slider::new(&mut dipole.stiffness, 100.0..=3000.0).text("Stiffness"));
                    }

                    ui.separator();
                    ui.heading("3D Orbit Camera Controls");
                    ui.label("Shift + Left Drag or Right Drag to Orbit Camera");
                    ui.add(egui::Slider::new(&mut world.camera_state.yaw, 0.0..=TAU).text("Yaw Angle"));
                    ui.add(egui::Slider::new(&mut world.camera_state.pitch, -1.5..=1.5).text("Pitch Angle"));
                    ui.add(egui::Slider::new(&mut world.camera_state.distance, 10.0..=300.0).text("Camera Distance"));

                    ui.separator();
                    ui.heading("3D Visual Layers");
                    ui.checkbox(&mut world.config.show_trails, "3D Motion Trails");
                    ui.checkbox(&mut world.config.show_vectors, "3D Velocity & Acceleration Vectors");
                    ui.checkbox(&mut world.config.show_field_grid, "3D Gravitational Field Arrows");
                    ui.checkbox(&mut world.config.show_bounding_box, "3D Wireframe Grid Box");
                    ui.checkbox(&mut world.config.show_hud, "3D Telemetry HUD Window");

                    ui.separator();
                    ui.heading("3D Particle Spawner");
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.button("Spawn +m Sphere").clicked() {
                            world.add_body(Body3D {
                                id: 0,
                                pos: Vec3::new(0.0, 10.0, 0.0),
                                vel: Vec3::ZERO,
                                acc: Vec3::ZERO,
                                mass: 100.0,
                                radius: 3.5,
                                p_type: ParticleType::PositiveMass,
                                trail: Vec::new(),
                                color: Color::new(1.0, 0.3, 0.3, 1.0),
                            });
                        }
                        if ui.button("Spawn -m Sphere").clicked() {
                            world.add_body(Body3D {
                                id: 0,
                                pos: Vec3::new(0.0, -10.0, 0.0),
                                vel: Vec3::ZERO,
                                acc: Vec3::ZERO,
                                mass: -100.0,
                                radius: 3.5,
                                p_type: ParticleType::NegativeMass,
                                trail: Vec::new(),
                                color: Color::new(0.3, 0.7, 1.0, 1.0),
                            });
                        }
                    });
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.button("Spawn 3D Dipole").clicked() {
                            world.create_dipole(Vec3::ZERO, Vec3::new(0.0, 1.0, 0.0), 100.0, 25.0, true);
                        }
                        if ui.button("Clear All").clicked() {
                            world.bodies.clear();
                            world.dipoles.clear();
                        }
                    });
                });
        });

        egui_macroquad::draw();
        next_frame().await;
    }
}
