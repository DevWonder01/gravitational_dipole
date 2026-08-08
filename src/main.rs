use macroquad::prelude::*;
use egui;

#[derive(Clone, Copy, Debug, PartialEq)]
enum ParticleType {
    PositiveMass,
    NegativeMass,
    TestParticle,
    HeavyBody,
}

#[derive(Clone, Debug)]
struct Body {
    id: usize,
    pos: Vec2,
    vel: Vec2,
    acc: Vec2,
    mass: f32,
    radius: f32,
    p_type: ParticleType,
    trail: Vec<Vec2>,
    color: Color,
    _dipole_id: Option<usize>,
}

#[derive(Clone, Debug)]
struct Dipole {
    _id: usize,
    pos_idx: usize, // index of +m body
    neg_idx: usize, // index of -m body
    target_dist: f32,
    is_rigid: bool,
    stiffness: f32,
    damping: f32,
}

#[derive(Clone, Debug)]
struct SimConfig {
    g_const: f32,
    dt: f32,
    substeps: usize,
    softening: f32,
    is_paused: bool,
    trail_length: usize,
    show_trails: bool,
    show_vectors: bool,
    show_field_lines: bool,
    show_potential_heatmap: bool,
    show_3d_potential: bool,
    show_equations_overlay: bool,
    field_grid_res: usize,
    three_d_grid_res: usize,
    three_d_height_scale: f32,
    three_d_rot_angle: f32,
    _mu_g: f32,
    _c_speed: f32,
}

impl Default for SimConfig {
    fn default() -> Self {
        Self {
            g_const: 1000.0,
            dt: 0.016,
            substeps: 4,
            softening: 15.0,
            is_paused: false,
            trail_length: 120,
            show_trails: true,
            show_vectors: true,
            show_field_lines: true,
            show_potential_heatmap: false,
            show_3d_potential: true,
            show_equations_overlay: true,
            field_grid_res: 24,
            three_d_grid_res: 28,
            three_d_height_scale: 0.05,
            three_d_rot_angle: 0.6,
            _mu_g: 1.0,
            _c_speed: 300.0,
        }
    }
}

struct World {
    bodies: Vec<Body>,
    dipoles: Vec<Dipole>,
    config: SimConfig,
    next_id: usize,
    selected_preset: usize,
    time: f32,
}

impl World {
    fn new() -> Self {
        let mut world = Self {
            bodies: Vec::new(),
            dipoles: Vec::new(),
            config: SimConfig::default(),
            next_id: 0,
            selected_preset: 0,
            time: 0.0,
        };
        world.load_preset(0);
        world
    }

    fn add_body(&mut self, mut body: Body) -> usize {
        body.id = self.next_id;
        self.next_id += 1;
        self.bodies.push(body);
        self.bodies.len() - 1
    }

    fn create_dipole(&mut self, pos: Vec2, dir: Vec2, mass: f32, distance: f32, is_rigid: bool) {
        let n_dir = if dir.length_squared() > 1e-6 { dir.normalize() } else { vec2(1.0, 0.0) };
        let pos_pos = pos + n_dir * (distance * 0.5);
        let neg_pos = pos - n_dir * (distance * 0.5);

        let d_id = self.dipoles.len();

        let pos_idx = self.add_body(Body {
            id: 0,
            pos: pos_pos,
            vel: Vec2::ZERO,
            acc: Vec2::ZERO,
            mass,
            radius: 12.0,
            p_type: ParticleType::PositiveMass,
            trail: Vec::new(),
            color: Color::new(1.0, 0.25, 0.25, 1.0),
            _dipole_id: Some(d_id),
        });

        let neg_idx = self.add_body(Body {
            id: 0,
            pos: neg_pos,
            vel: Vec2::ZERO,
            acc: Vec2::ZERO,
            mass: -mass,
            radius: 12.0,
            p_type: ParticleType::NegativeMass,
            trail: Vec::new(),
            color: Color::new(0.2, 0.6, 1.0, 1.0),
            _dipole_id: Some(d_id),
        });

        self.dipoles.push(Dipole {
            _id: d_id,
            pos_idx,
            neg_idx,
            target_dist: distance,
            is_rigid,
            stiffness: 800.0,
            damping: 10.0,
        });
    }

    fn load_preset(&mut self, index: usize) {
        self.bodies.clear();
        self.dipoles.clear();
        self.selected_preset = index;
        self.time = 0.0;

        let center = vec2(screen_width() * 0.5, screen_height() * 0.5);

        match index {
            0 => {
                // Standard Self-Accelerating Gravitational Dipole
                self.create_dipole(center - vec2(200.0, 0.0), vec2(1.0, 0.0), 100.0, 80.0, true);
                
                // Add test particles to show flow around the dipole
                for i in 0..16 {
                    let angle = i as f32 * (std::f32::consts::TAU / 16.0);
                    let radius = 180.0;
                    let p = center - vec2(200.0, 0.0) + vec2(angle.cos(), angle.sin()) * radius;
                    self.add_body(Body {
                        id: 0,
                        pos: p,
                        vel: Vec2::ZERO,
                        acc: Vec2::ZERO,
                        mass: 0.1,
                        radius: 4.0,
                        p_type: ParticleType::TestParticle,
                        trail: Vec::new(),
                        color: Color::new(0.8, 0.8, 0.8, 0.6),
                        _dipole_id: None,
                    });
                }
            }
            1 => {
                // Spinning Dipole (Torsion & Gravitomagnetic Waves)
                let d_center = center;
                let d_dist = 90.0;
                let mass = 120.0;
                let n_dir = vec2(1.0, 0.0);
                
                let d_id = self.dipoles.len();
                let pos_idx = self.add_body(Body {
                    id: 0,
                    pos: d_center + n_dir * (d_dist * 0.5),
                    vel: vec2(0.0, 120.0),
                    acc: Vec2::ZERO,
                    mass,
                    radius: 14.0,
                    p_type: ParticleType::PositiveMass,
                    trail: Vec::new(),
                    color: Color::new(1.0, 0.3, 0.3, 1.0),
                    _dipole_id: Some(d_id),
                });

                let neg_idx = self.add_body(Body {
                    id: 0,
                    pos: d_center - n_dir * (d_dist * 0.5),
                    vel: vec2(0.0, -120.0),
                    acc: Vec2::ZERO,
                    mass: -mass,
                    radius: 14.0,
                    p_type: ParticleType::NegativeMass,
                    trail: Vec::new(),
                    color: Color::new(0.3, 0.7, 1.0, 1.0),
                    _dipole_id: Some(d_id),
                });

                self.dipoles.push(Dipole {
                    _id: d_id,
                    pos_idx,
                    neg_idx,
                    target_dist: d_dist,
                    is_rigid: true,
                    stiffness: 1000.0,
                    damping: 12.0,
                });
            }
            2 => {
                // Dipole interacting with Heavy Mass (Gravitational Slingshot)
                let heavy_pos = center;
                self.add_body(Body {
                    id: 0,
                    pos: heavy_pos,
                    vel: Vec2::ZERO,
                    acc: Vec2::ZERO,
                    mass: 500.0,
                    radius: 24.0,
                    p_type: ParticleType::HeavyBody,
                    trail: Vec::new(),
                    color: Color::new(1.0, 0.85, 0.2, 1.0),
                    _dipole_id: None,
                });

                self.create_dipole(center - vec2(350.0, 150.0), vec2(1.0, 0.4), 80.0, 60.0, true);
            }
            3 => {
                // Two Opposing Dipoles Collision / Array
                self.create_dipole(center - vec2(250.0, 60.0), vec2(1.0, 0.0), 90.0, 70.0, true);
                self.create_dipole(center + vec2(250.0, 60.0), vec2(-1.0, 0.0), 90.0, 70.0, true);
            }
            4 => {
                // Dipole Field Grid with Test Particle Swarm
                self.create_dipole(center, vec2(1.0, 0.0), 150.0, 100.0, true);

                let grid_n = 8;
                for i in 0..grid_n {
                    for j in 0..grid_n {
                        let px = center.x - 300.0 + (i as f32) * 80.0;
                        let py = center.y - 300.0 + (j as f32) * 80.0;
                        if (vec2(px, py) - center).length() > 60.0 {
                            self.add_body(Body {
                                id: 0,
                                pos: vec2(px, py),
                                vel: Vec2::ZERO,
                                acc: Vec2::ZERO,
                                mass: 0.01,
                                radius: 3.5,
                                p_type: ParticleType::TestParticle,
                                trail: Vec::new(),
                                color: Color::new(0.6, 1.0, 0.6, 0.7),
                                _dipole_id: None,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn update(&mut self) {
        if self.config.is_paused {
            return;
        }

        let dt_sub = self.config.dt / (self.config.substeps as f32);
        let g = self.config.g_const;
        let eps_sq = self.config.softening * self.config.softening;

        for _ in 0..self.config.substeps {
            self.time += dt_sub;

            // Reset accelerations
            for body in &mut self.bodies {
                body.acc = Vec2::ZERO;
            }

            // Calculate pairwise N-body gravitational forces
            let n = self.bodies.len();
            for i in 0..n {
                for j in 0..n {
                    if i == j { continue; }

                    let pos_i = self.bodies[i].pos;
                    let pos_j = self.bodies[j].pos;
                    let mass_j = self.bodies[j].mass;

                    let r_vec = pos_j - pos_i;
                    let dist_sq = r_vec.length_squared() + eps_sq;
                    let dist = dist_sq.sqrt();
                    let dist_cube = dist * dist_sq;

                    // Acceleration of body i due to mass j: a_i = G * m_j * r_vec / dist^3
                    // Notice m_i cancels out! Sign of m_j dictates attraction/repulsion.
                    let a_ij = r_vec * (g * mass_j / dist_cube);
                    self.bodies[i].acc += a_ij;
                }
            }

            // Enforce dipole rigid/spring constraint forces
            for dipole in &self.dipoles {
                let p_idx = dipole.pos_idx;
                let n_idx = dipole.neg_idx;
                if p_idx < self.bodies.len() && n_idx < self.bodies.len() {
                    let delta = self.bodies[n_idx].pos - self.bodies[p_idx].pos;
                    let curr_dist = delta.length();
                    if curr_dist > 1e-4 {
                        let dir = delta / curr_dist;
                        let dist_err = curr_dist - dipole.target_dist;

                        if dipole.is_rigid {
                            // Exact distance constraint correction
                            let rel_vel = self.bodies[n_idx].vel - self.bodies[p_idx].vel;
                            let v_rel_proj = rel_vel.dot(dir);
                            
                            // Spring + damper constraint force
                            let f_spring = dir * (dist_err * dipole.stiffness + v_rel_proj * dipole.damping);
                            
                            // Acceleration on pos (+m) and neg (-m):
                            // F = m a => a_pos = F / (+m), a_neg = -F / (-m) = F / m
                            let m_pos = self.bodies[p_idx].mass.abs();
                            let m_neg = self.bodies[n_idx].mass.abs();
                            
                            self.bodies[p_idx].acc += f_spring / m_pos;
                            self.bodies[n_idx].acc -= f_spring / m_neg;
                        }
                    }
                }
            }

            // Numerical integration (Euler / Verlet step)
            for body in &mut self.bodies {
                if body.p_type == ParticleType::HeavyBody {
                    continue; // Stationary heavy central body
                }
                body.vel += body.acc * dt_sub;
                body.pos += body.vel * dt_sub;
            }
        }

        // Record trails
        let max_trail = self.config.trail_length;
        for body in &mut self.bodies {
            body.trail.push(body.pos);
            if body.trail.len() > max_trail {
                body.trail.remove(0);
            }
        }
    }

    fn get_potential_at(&self, p: Vec2) -> f32 {
        let mut phi = 0.0;
        let g = self.config.g_const;
        let eps = self.config.softening;

        for body in &self.bodies {
            let r = (p - body.pos).length() + eps;
            // Potential phi_g = -G * m / r
            phi += -g * body.mass / r;
        }
        phi
    }

    fn get_grav_field_at(&self, p: Vec2) -> Vec2 {
        let mut field = Vec2::ZERO;
        let g = self.config.g_const;
        let eps_sq = self.config.softening * self.config.softening;

        for body in &self.bodies {
            let r_vec = body.pos - p;
            let dist_sq = r_vec.length_squared() + eps_sq;
            let dist = dist_sq.sqrt();
            let dist_cube = dist * dist_sq;

            // g = G * m * r_vec / dist^3
            field += r_vec * (g * body.mass / dist_cube);
        }
        field
    }

    fn draw(&self) {
        clear_background(Color::new(0.05, 0.06, 0.09, 1.0));

        // 1. Render Potential Heatmap background
        if self.config.show_potential_heatmap {
            let res = self.config.field_grid_res;
            let step_x = screen_width() / (res as f32);
            let step_y = screen_height() / (res as f32);

            for i in 0..res {
                for j in 0..res {
                    let px = (i as f32 + 0.5) * step_x;
                    let py = (j as f32 + 0.5) * step_y;
                    let phi = self.get_potential_at(vec2(px, py));

                    // Color mapping: Positive potential (hill from -m) -> Red/Orange
                    // Neutral -> Dark blue/grey, Negative potential (well from +m) -> Cyan/Teal
                    let val = (phi / 2000.0).clamp(-1.0, 1.0);
                    let col = if val > 0.0 {
                        Color::new(val * 0.8, val * 0.2, 0.1, val * 0.35)
                    } else {
                        let neg = -val;
                        Color::new(0.0, neg * 0.5, neg * 0.8, neg * 0.35)
                    };

                    draw_rectangle(i as f32 * step_x, j as f32 * step_y, step_x + 1.0, step_y + 1.0, col);
                }
            }
        }

        // 2. Render Field Lines / Vector Arrows
        if self.config.show_field_lines {
            let res = self.config.field_grid_res;
            let step_x = screen_width() / (res as f32);
            let step_y = screen_height() / (res as f32);

            for i in 0..res {
                for j in 0..res {
                    let px = (i as f32 + 0.5) * step_x;
                    let py = (j as f32 + 0.5) * step_y;
                    let p = vec2(px, py);

                    let g_vec = self.get_grav_field_at(p);
                    let len = g_vec.length();
                    if len > 0.1 {
                        let dir = g_vec / len;
                        let arrow_len = (len * 0.15).clamp(6.0, step_x * 0.7);
                        let p_end = p + dir * arrow_len;

                        let alpha = (len * 0.05).clamp(0.2, 0.7);
                        let col = Color::new(0.4, 0.8, 0.9, alpha);

                        draw_line(p.x, p.y, p_end.x, p_end.y, 1.5, col);
                        
                        // Arrowhead
                        let side = vec2(-dir.y, dir.x) * (arrow_len * 0.25);
                        let head_base = p_end - dir * (arrow_len * 0.3);
                        draw_line(p_end.x, p_end.y, head_base.x + side.x, head_base.y + side.y, 1.2, col);
                        draw_line(p_end.x, p_end.y, head_base.x - side.x, head_base.y - side.y, 1.2, col);
                    }
                }
            }
        }

        // 3. Render 3D Gravitational Potential Surface Wireframe Overlay
        if self.config.show_3d_potential {
            self.draw_3d_potential_surface();
        }

        // 4. Render Dipole Connecting Rods & Torsion Loops
        for dipole in &self.dipoles {
            if dipole.pos_idx < self.bodies.len() && dipole.neg_idx < self.bodies.len() {
                let p_pos = self.bodies[dipole.pos_idx].pos;
                let n_pos = self.bodies[dipole.neg_idx].pos;

                // Connecting rod line
                draw_line(p_pos.x, p_pos.y, n_pos.x, n_pos.y, 3.0, Color::new(1.0, 1.0, 1.0, 0.4));
                
                // Direction arrow (disjunction drive direction)
                let mid = (p_pos + n_pos) * 0.5;
                let dir = (p_pos - n_pos).normalize_or_zero();
                let arrow_tip = mid + dir * 25.0;
                draw_line(mid.x, mid.y, arrow_tip.x, arrow_tip.y, 3.0, Color::new(0.2, 1.0, 0.4, 0.9));
                draw_circle(mid.x, mid.y, 4.0, Color::new(0.2, 1.0, 0.4, 1.0));

                // Gravitomagnetic torsion field loops (curved field lines around dipole axis)
                let axis = p_pos - n_pos;
                let perp = vec2(-axis.y, axis.x).normalize_or_zero();
                let dist = axis.length();
                for mult in &[-1.0, 1.0] {
                    let curve_offset = perp * (dist * 0.6 * mult);
                    let ctrl = mid + curve_offset;
                    
                    // Render quadratic curve segments
                    let mut prev = n_pos;
                    for step in 1..=12 {
                        let t = step as f32 / 12.0;
                        let pt = (1.0 - t) * (1.0 - t) * n_pos + 2.0 * (1.0 - t) * t * ctrl + t * t * p_pos;
                        draw_line(prev.x, prev.y, pt.x, pt.y, 1.2, Color::new(0.3, 0.9, 0.5, 0.4));
                        prev = pt;
                    }
                }
            }
        }

        // 5. Render Particle Trails
        if self.config.show_trails {
            for body in &self.bodies {
                if body.trail.len() > 1 {
                    for i in 0..(body.trail.len() - 1) {
                        let alpha = (i as f32) / (body.trail.len() as f32);
                        let mut c = body.color;
                        c.a = alpha * 0.6;
                        draw_line(
                            body.trail[i].x, body.trail[i].y,
                            body.trail[i+1].x, body.trail[i+1].y,
                            2.0, c
                        );
                    }
                }
            }
        }

        // 6. Render Particle Bodies & Vectors
        for body in &self.bodies {
            // Glow halo
            let halo_col = Color::new(body.color.r, body.color.g, body.color.b, 0.25);
            draw_circle(body.pos.x, body.pos.y, body.radius * 1.8, halo_col);
            
            // Solid body core
            draw_circle(body.pos.x, body.pos.y, body.radius, body.color);
            draw_circle_lines(body.pos.x, body.pos.y, body.radius, 1.5, WHITE);

            // Label sign (+m / -m)
            let label = match body.p_type {
                ParticleType::PositiveMass => "+m",
                ParticleType::NegativeMass => "-m",
                ParticleType::TestParticle => "t",
                ParticleType::HeavyBody => "M",
            };
            draw_text(label, body.pos.x - 7.0, body.pos.y + 4.0, 16.0, WHITE);

            // Acceleration & Velocity vectors
            if self.config.show_vectors {
                if body.vel.length_squared() > 1.0 {
                    let v_end = body.pos + body.vel * 0.4;
                    draw_line(body.pos.x, body.pos.y, v_end.x, v_end.y, 2.0, YELLOW);
                }
                if body.acc.length_squared() > 0.1 {
                    let a_end = body.pos + body.acc * 0.2;
                    draw_line(body.pos.x, body.pos.y, a_end.x, a_end.y, 2.0, GREEN);
                }
            }
        }

        // 7. Equations & Diagram HUD Overlay
        if self.config.show_equations_overlay {
            self.draw_diagram_hud();
        }
    }

    fn draw_3d_potential_surface(&self) {
        let res = self.config.three_d_grid_res;
        let bounds_x = screen_width() * 0.45;
        let bounds_y = screen_height() * 0.45;
        let center = vec2(screen_width() * 0.5, screen_height() * 0.55);

        let angle = self.config.three_d_rot_angle;
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let scale_z = self.config.three_d_height_scale;

        let project_3d = |world_pos: Vec2| -> Vec2 {
            let rel = world_pos - center;
            // Isometric projection
            let iso_x = (rel.x * cos_a - rel.y * sin_a) * 0.7;
            let iso_y = (rel.x * sin_a + rel.y * cos_a) * 0.35;
            
            let phi = self.get_potential_at(world_pos);
            let z = phi * scale_z;
            
            vec2(center.x + iso_x, center.y + iso_y - z)
        };

        // Grid mesh
        let min_x = center.x - bounds_x;
        let max_x = center.x + bounds_x;
        let min_y = center.y - bounds_y;
        let max_y = center.y + bounds_y;

        let step_x = (max_x - min_x) / (res as f32);
        let step_y = (max_y - min_y) / (res as f32);

        for i in 0..res {
            for j in 0..res {
                let p0 = vec2(min_x + (i as f32) * step_x, min_y + (j as f32) * step_y);
                let p1 = vec2(min_x + ((i + 1) as f32) * step_x, min_y + (j as f32) * step_y);
                let p2 = vec2(min_x + (i as f32) * step_x, min_y + ((j + 1) as f32) * step_y);

                let s0 = project_3d(p0);
                let s1 = project_3d(p1);
                let s2 = project_3d(p2);

                let phi0 = self.get_potential_at(p0);
                let col = if phi0 > 50.0 {
                    Color::new(1.0, 0.4, 0.2, 0.45)
                } else if phi0 < -50.0 {
                    Color::new(0.2, 0.6, 1.0, 0.45)
                } else {
                    Color::new(0.3, 0.8, 0.5, 0.25)
                };

                if i < res - 1 {
                    draw_line(s0.x, s0.y, s1.x, s1.y, 1.0, col);
                }
                if j < res - 1 {
                    draw_line(s0.x, s0.y, s2.x, s2.y, 1.0, col);
                }
            }
        }
    }

    fn draw_diagram_hud(&self) {
        let margin = 15.0;
        let hud_w = 340.0;
        let hud_h = 240.0;
        let x = screen_width() - hud_w - margin;
        let y = margin;

        draw_rectangle(x, y, hud_w, hud_h, Color::new(0.08, 0.1, 0.14, 0.85));
        draw_rectangle_lines(x, y, hud_w, hud_h, 1.5, Color::new(0.3, 0.7, 0.9, 0.8));

        let mut ty = y + 22.0;
        let tx = x + 15.0;

        draw_text("Gravitational Dipole Physics", tx, ty, 18.0, GOLD);
        ty += 22.0;

        if let Some(dipole) = self.dipoles.first() {
            if dipole.pos_idx < self.bodies.len() && dipole.neg_idx < self.bodies.len() {
                let p_body = &self.bodies[dipole.pos_idx];
                let n_body = &self.bodies[dipole.neg_idx];

                let m = p_body.mass.abs();
                let d = (p_body.pos - n_body.pos).length();
                let a_theory = self.config.g_const * m / (d * d + 1e-4);
                let p_m = m * d;

                let rel_v = (p_body.vel + n_body.vel) * 0.5;
                let v_mag = rel_v.length();

                let f_i = 0.0; // Theoretical sum of inertial forces F_i = -m(-a) + m(a) = 0 N

                draw_text(&format!("Mass m: {:.1} kg", m), tx, ty, 15.0, WHITE); ty += 18.0;
                draw_text(&format!("Separation d: {:.1} m", d), tx, ty, 15.0, WHITE); ty += 18.0;
                draw_text(&format!("Dipole Moment p_m = m d: {:.1} kg.m", p_m), tx, ty, 15.0, SKYBLUE); ty += 18.0;
                draw_text(&format!("Theoretical Self-Acc a = Gm/d^2: {:.2} m/s^2", a_theory), tx, ty, 15.0, GREEN); ty += 18.0;
                draw_text(&format!("Current Velocity v: {:.1} m/s", v_mag), tx, ty, 15.0, YELLOW); ty += 18.0;
                draw_text(&format!("Inertial Force F_i = -m(-a) + m(a) = {:.1} N", f_i), tx, ty, 15.0, ORANGE); ty += 18.0;
                draw_text(&format!("Sim Time: {:.2} s", self.time), tx, ty, 15.0, LIGHTGRAY); ty += 18.0;
                draw_text("Disjunction Field Drive Active", tx, ty, 14.0, Color::new(0.2, 1.0, 0.4, 1.0));
            }
        } else {
            draw_text("No active dipole in scene", tx, ty, 15.0, GRAY);
        }
    }
}

#[macroquad::main("Gravitational Dipole Self-Induced Motion")]
async fn main() {
    let mut world = World::new();

    loop {
        world.update();
        world.draw();

        // egui UI floating control panel
        egui_macroquad::ui(|egui_ctx: &egui::CtxRef| {
            egui::Window::new("Gravitational Dipole Controls")
                .resizable(true)
                .collapsible(true)
                .default_pos(egui::pos2(20.0, 20.0))
                .default_width(320.0)
                .show(egui_ctx, |ui: &mut egui::Ui| {
                    ui.heading("Simulation Presets");
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.selectable_label(world.selected_preset == 0, "1. Self-Acc Drive").clicked() {
                            world.load_preset(0);
                        }
                        if ui.selectable_label(world.selected_preset == 1, "2. Spinning Torsion").clicked() {
                            world.load_preset(1);
                        }
                        if ui.selectable_label(world.selected_preset == 2, "3. Heavy Gravity Well").clicked() {
                            world.load_preset(2);
                        }
                    });
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.selectable_label(world.selected_preset == 3, "4. Dipole Collision").clicked() {
                            world.load_preset(3);
                        }
                        if ui.selectable_label(world.selected_preset == 4, "5. Particle Swarm").clicked() {
                            world.load_preset(4);
                        }
                    });

                    ui.separator();
                    ui.heading("Physics Parameters");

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
                        ui.heading("Dipole Configuration");
                        ui.checkbox(&mut dipole.is_rigid, "Rigid Distance Constraint");
                        ui.add(egui::Slider::new(&mut dipole.target_dist, 20.0..=250.0).text("Separation d"));
                        ui.add(egui::Slider::new(&mut dipole.stiffness, 100.0..=3000.0).text("Rod Stiffness"));
                    }

                    ui.separator();
                    ui.heading("Visualizations & Layers");
                    ui.checkbox(&mut world.config.show_trails, "Particle Trails");
                    ui.checkbox(&mut world.config.show_vectors, "Velocity & Acceleration Vectors");
                    ui.checkbox(&mut world.config.show_field_lines, "Gravitational Vector Arrows");
                    ui.checkbox(&mut world.config.show_potential_heatmap, "2D Potential Heatmap");
                    ui.checkbox(&mut world.config.show_3d_potential, "3D Potential Surface Grid");
                    ui.checkbox(&mut world.config.show_equations_overlay, "Equations HUD Card");

                    if world.config.show_3d_potential {
                        ui.add(egui::Slider::new(&mut world.config.three_d_height_scale, 0.01..=0.2).text("3D Height Scale"));
                        ui.add(egui::Slider::new(&mut world.config.three_d_rot_angle, 0.0..=std::f32::consts::TAU).text("3D Rotation Angle"));
                    }

                    ui.separator();
                    ui.heading("Interactive Particle Spawner");
                    ui.label("Click in open space to spawn particles:");
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.button("Spawn +m Body").clicked() {
                            let mouse_p = vec2(mouse_position().0, mouse_position().1);
                            world.add_body(Body {
                                id: 0,
                                pos: mouse_p,
                                vel: Vec2::ZERO,
                                acc: Vec2::ZERO,
                                mass: 100.0,
                                radius: 12.0,
                                p_type: ParticleType::PositiveMass,
                                trail: Vec::new(),
                                color: Color::new(1.0, 0.3, 0.3, 1.0),
                                _dipole_id: None,
                            });
                        }
                        if ui.button("Spawn -m Body").clicked() {
                            let mouse_p = vec2(mouse_position().0, mouse_position().1);
                            world.add_body(Body {
                                id: 0,
                                pos: mouse_p,
                                vel: Vec2::ZERO,
                                acc: Vec2::ZERO,
                                mass: -100.0,
                                radius: 12.0,
                                p_type: ParticleType::NegativeMass,
                                trail: Vec::new(),
                                color: Color::new(0.3, 0.7, 1.0, 1.0),
                                _dipole_id: None,
                            });
                        }
                    });
                    ui.horizontal(|ui: &mut egui::Ui| {
                        if ui.button("Spawn Dipole at Mouse").clicked() {
                            let mouse_p = vec2(mouse_position().0, mouse_position().1);
                            world.create_dipole(mouse_p, vec2(1.0, 0.0), 100.0, 80.0, true);
                        }
                        if ui.button("Clear All Bodies").clicked() {
                            world.bodies.clear();
                            world.dipoles.clear();
                        }
                    });
                });
        });

        // Render egui UI on top of macroquad canvas
        egui_macroquad::draw();

        next_frame().await;
    }
}
