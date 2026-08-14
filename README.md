# Gravitational Dipole Physics & Disjunction Field Drive Simulator

A high-performance interactive physics engine and visualizer built in pure Rust with **Macroquad** and **egui**. 

This simulation models Newtonian N-body dynamics under signed mass regimes ($+m$ and $-m$). It demonstrates self-induced acceleration, gravitational dipole propulsion (Disjunction Field Drive), conservation laws under negative mass, and 3D potential field surfaces.

<img width="1854" height="1111" alt="image" src="https://github.com/user-attachments/assets/1fb8d408-5571-482f-b3bd-37cf243cce54" />

<img width="1854" height="1111" alt="image" src="https://github.com/user-attachments/assets/4172e2f8-c24c-42e4-a65d-5a05ffb8017f" />

---

## Mathematical Physics Foundations

### 1. Fundamental Force and Acceleration Equations

Consider two point masses $m_1$ and $m_2$ separated by displacement vector $\vec{r}_{12} = \vec{r}_2 - \vec{r}_1$ of distance $r = \|\vec{r}_{12}\|$.

The gravitational force exerted on $m_1$ by $m_2$ is:

$$\vec{F}_{12} = G \frac{m_1 m_2}{r^2} \hat{r}_{12}$$

Applying Newton's second law $\vec{F} = m \vec{a}$, the accelerations of each particle are:

$$\vec{a}_1 = \frac{\vec{F}_{12}}{m_1} = G \frac{m_2}{r^2} \hat{r}_{12}$$

$$\vec{a}_2 = \frac{\vec{F}_{21}}{m_2} = G \frac{m_1}{r^2} \hat{r}_{21}$$

#### The Dipole Paradox (Self-Accelerating Pair):
Let $m_1 = +m$ (positive mass) and $m_2 = -m$ (negative mass):

1. **Acceleration of $+m$**:
   $$\vec{a}_+ = G \frac{(-m)}{r^2} \hat{r}_{+-} = - G \frac{m}{r^2} \hat{r}_{+-}$$
   *(The positive mass $+m$ is repelled away from $-m$.)*

2. **Acceleration of $-m$**:
   $$\vec{a}_- = G \frac{(+m)}{r^2} \hat{r}_{-+} = - G \frac{m}{r^2} \hat{r}_{+-}$$
   *(The negative mass $-m$ is attracted toward $+m$.)*

Because $\vec{a}_+ = \vec{a}_-$, **both particles accelerate continuously in the same direction** along their mutual vector axis at magnitude:

$$a_{\text{dipole}} = \frac{G \cdot |m|}{d^2}$$

---

### 2. Conservation Theorems

Despite constant self-induced acceleration, signed-mass gravitational dipoles obey classical conservation laws:

#### Net System Mass
$$M_{\text{total}} = m_+ + m_- = (+m) + (-m) = 0$$

#### Linear Momentum Conservation
$$\vec{P}_{\text{total}} = m_+ \vec{v}_+ + m_- \vec{v}_- = (+m)\vec{v} + (-m)\vec{v} = \vec{0}$$
*Net system momentum remains identically zero for all velocities $\vec{v}$.*

#### Kinetic Energy Conservation
$$K_{\text{total}} = \frac{1}{2} m_+ v^2 + \frac{1}{2} m_- v^2 = \frac{1}{2}(+m)v^2 + \frac{1}{2}(-m)v^2 = 0$$
*Total kinetic energy remains identically zero at all times.*

#### Gravitational Potential Energy
$$U(r) = - \frac{G m_+ m_-}{r} = - \frac{G (+m)(-m)}{r} = + \frac{G m^2}{r} > 0$$
*Decreasing separation $r$ increases potential energy, balancing work done.*

---

### 3. Gravitational Potential Field Formulation

The scalar gravitational potential $\Phi(\vec{r})$ at any spatial coordinate $\vec{r} = (x, y)$ is computed by summing contributions over all $N$ bodies:

$$\Phi(\vec{r}) = - \sum_{i=1}^{N} \frac{G m_i}{\|\vec{r} - \vec{r}_i\| + \epsilon}$$

Where:
- $m_i > 0$ generates a **gravitational potential well** ($\Phi < 0$).
- $m_i < 0$ generates a **gravitational potential hill** ($\Phi > 0$).
- $\epsilon$ is the force softening factor preventing numerical singularities.

#### Dipole Far-Field Approximation:
For a dipole with moment $\vec{p}_m = m \vec{d}$ separated by distance $d$:

$$\Phi(\vec{r}) \approx - \frac{G (\vec{p}_m \cdot \hat{r})}{r^2}$$

---

### 4. Gravitomagnetic Torsion Field (GEM Analogy)

In analogy to Maxwellian electromagnetism, moving gravitational charges generate a gravitomagnetic vector potential $\vec{A}_g$ and field $\vec{B}_g$:

$$\vec{A}_g(\vec{r}) = \frac{G}{c^2} \sum_{i=1}^{N} \frac{m_i \vec{v}_i}{\|\vec{r} - \vec{r}_i\|}$$

$$\vec{B}_g = \nabla \times \vec{A}_g$$

Spinning dipoles produce frame-dragging torsion loops visualized as field vectors on the simulation canvas.

---

## Features & Visualization Layers

- **2D/3D Hybrid Visualizer**:
  - **2D Canvas**: Real-time particle integration and velocity vectors.
  - **3D Potential Surface Grid**: Isometric wireframe surface projecting scalar potential $\Phi(x, y)$ as height $z$.
  - **2D Potential Heatmap**: Color mapping where cyan indicates gravity wells ($+m$) and orange/red indicates potential hills ($-m$).
  - **Vector Force Arrows**: Vector field mapping local gravitational acceleration $\vec{g} = -\nabla \Phi$.
- **Floating Control Panel (`egui`)**:
  - Floating, draggable, collapsible UI overlay.
  - Controls for $G$, softening distance $\epsilon$, integration step $dt$, rod stiffness, and visual toggles.
  - Interactive particle spawner: Add $+m$, $-m$, or linked dipoles at mouse position.
- **Simulation Presets**:
  1. **Self-Accelerating Drive**: Linear self-propulsion through particle fields.
  2. **Spinning Torsion**: Rotating dipole generating gravitational torsion loops.
  3. **Heavy Mass Well**: Dipole slingshot and orbit around a massive central body.
  4. **Dipole Collision**: Interaction and scattering of head-on dipoles.
  5. **Particle Swarm**: High-density signed mass N-body swarm.

---

## Quickstart & Build Instructions

### Prerequisites
Rust toolchain (1.70+):
```bash
rustc --version
```

Linux System Dependencies (X11 & OpenGL):
```bash
sudo apt update
sudo apt install libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
```

### Running Native Desktop App
```bash
cargo run --release
```

### WebAssembly (WASM) Deployment
```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
```

---

## Controls Reference

| Control | Function |
| :--- | :--- |
| **Left Click + Drag** | Reposition floating egui control panel |
| **Preset Buttons (1 - 5)** | Switch active simulation scenario |
| **Spawn Buttons** | Create $+m$, $-m$, or dipoles at mouse coordinates |
| **Pause / Resume** | Toggle simulation physics updates |
| **Clear All** | Reset canvas particles |
