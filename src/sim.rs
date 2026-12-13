use bevy::{prelude::*, window::PrimaryWindow};
use std::f32::consts::TAU;

use crate::water::{OffscreenCamera, UnitAssets};

pub const ARENA_HALF_W: f32 = 620.0;
pub const ARENA_HALF_H: f32 = 340.0;
pub const DEFAULT_UNIT_RADIUS: f32 = 4.0;
pub const MIN_UNIT_RADIUS: f32 = 1.5;
pub const MAX_UNIT_RADIUS: f32 = 10.0;

pub const DEFAULT_GRAVITY_STRENGTH: f32 = 520.0;
pub const MIN_GRAVITY_STRENGTH: f32 = 100.0;
pub const MAX_GRAVITY_STRENGTH: f32 = 1500.0;

pub const DEFAULT_SPAWN_AMOUNT: usize = 10;
pub const MIN_SPAWN_AMOUNT: usize = 1;
pub const MAX_SPAWN_AMOUNT: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContainerShape {
    #[default]
    Rectangle,
    Circle,
    Hexagon,
    Triangle,
}

impl ContainerShape {
    pub const ALL: [Self; 4] = [Self::Rectangle, Self::Circle, Self::Hexagon, Self::Triangle];

    pub fn name(self) -> &'static str {
        match self {
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Hexagon => "Hexagon",
            Self::Triangle => "Triangle",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn contains(self, pos: Vec2, radius: f32) -> bool {
        match self {
            Self::Rectangle => {
                pos.x.abs() <= ARENA_HALF_W - radius && pos.y.abs() <= ARENA_HALF_H - radius
            }
            Self::Circle => {
                let max_r = ARENA_HALF_H - radius;
                pos.length_squared() <= max_r * max_r
            }
            Self::Hexagon => Self::polygon_contains(pos, radius, 6),
            Self::Triangle => Self::polygon_contains(pos, radius, 3),
        }
    }

    fn polygon_contains(pos: Vec2, radius: f32, sides: usize) -> bool {
        let step = TAU / sides as f32;
        let apothem = ARENA_HALF_H * (std::f32::consts::PI / sides as f32).cos() - radius;
        for k in 0..sides {
            let angle = std::f32::consts::FRAC_PI_2 + (k as f32 + 0.5) * step;
            let normal = Vec2::new(angle.cos(), angle.sin());
            if pos.dot(normal) > apothem {
                return false;
            }
        }
        true
    }

    pub fn random_point(self, state: &mut SimState, radius: f32) -> Vec2 {
        match self {
            Self::Rectangle => {
                let x = (state.next_f32() * 2.0 - 1.0) * (ARENA_HALF_W - radius);
                let y = (state.next_f32() * 2.0 - 1.0) * (ARENA_HALF_H - radius);
                Vec2::new(x, y)
            }
            Self::Circle | Self::Hexagon | Self::Triangle => {
                let bound = (ARENA_HALF_H - radius).max(1.0);
                for _ in 0..24 {
                    let x = (state.next_f32() * 2.0 - 1.0) * bound;
                    let y = (state.next_f32() * 2.0 - 1.0) * bound;
                    let p = Vec2::new(x, y);
                    if self.contains(p, radius) {
                        return p;
                    }
                }
                Vec2::ZERO
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GravityDirection {
    #[default]
    South,
    SouthEast,
    East,
    NorthEast,
    North,
    NorthWest,
    West,
    SouthWest,
    Center,
}

impl GravityDirection {
    pub const ALL: [Self; 9] = [
        Self::South,
        Self::SouthEast,
        Self::East,
        Self::NorthEast,
        Self::North,
        Self::NorthWest,
        Self::West,
        Self::SouthWest,
        Self::Center,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::South => "S",
            Self::SouthEast => "SE",
            Self::East => "E",
            Self::NorthEast => "NE",
            Self::North => "N",
            Self::NorthWest => "NW",
            Self::West => "W",
            Self::SouthWest => "SW",
            Self::Center => "Center",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&d| d == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&d| d == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    #[inline]
    pub fn dir_at(self, pos: Vec2) -> Vec2 {
        const DIAG: f32 = std::f32::consts::FRAC_1_SQRT_2;
        match self {
            Self::South => Vec2::new(0.0, -1.0),
            Self::SouthEast => Vec2::new(DIAG, -DIAG),
            Self::East => Vec2::new(1.0, 0.0),
            Self::NorthEast => Vec2::new(DIAG, DIAG),
            Self::North => Vec2::new(0.0, 1.0),
            Self::NorthWest => Vec2::new(-DIAG, DIAG),
            Self::West => Vec2::new(-1.0, 0.0),
            Self::SouthWest => Vec2::new(-DIAG, -DIAG),
            Self::Center => {
                if pos.length_squared() > 1.0 {
                    -pos.normalize()
                } else {
                    Vec2::ZERO
                }
            }
        }
    }
}
pub const INITIAL_UNITS: usize = 4000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MotionMode {
    #[default]
    Fluid,
    LavaLamp,
    Swirl,
    ZeroG,
}

impl MotionMode {
    pub const ALL: [Self; 4] = [Self::Fluid, Self::LavaLamp, Self::Swirl, Self::ZeroG];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fluid => "Fluid",
            Self::LavaLamp => "Lava Lamp",
            Self::Swirl => "Swirl",
            Self::ZeroG => "Zero-G",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorMode {
    #[default]
    Force,
    Spawn,
}

impl CursorMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Force => "Force",
            Self::Spawn => "Add/Del",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Force => Self::Spawn,
            Self::Spawn => Self::Force,
        }
    }
}

#[inline]
pub fn grid_cell_size(unit_radius: f32) -> f32 {
    (unit_radius * 3.0).max(12.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParticleGradientMode {
    #[default]
    Speed,
    Height,
    Density,
    Radial,
    Flow,
}

impl ParticleGradientMode {
    pub const ALL: [Self; 5] = [Self::Speed, Self::Height, Self::Density, Self::Radial, Self::Flow];

    pub fn name(self) -> &'static str {
        match self {
            Self::Speed => "Speed",
            Self::Height => "Height",
            Self::Density => "Density",
            Self::Radial => "Radial",
            Self::Flow => "Flow",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParticleColorRamp {
    #[default]
    Rainbow,
    Pastel,
    Iridescent,
    Ocean,
    Sunset,
    Neon,
    Ember,
    Aurora,
    Biolume,
    Plasma,
    Solar,
    Cyber,
}

impl ParticleColorRamp {
    pub const ALL: [Self; 12] = [
        Self::Rainbow,
        Self::Pastel,
        Self::Iridescent,
        Self::Ocean,
        Self::Sunset,
        Self::Neon,
        Self::Ember,
        Self::Aurora,
        Self::Biolume,
        Self::Plasma,
        Self::Solar,
        Self::Cyber,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Rainbow => "Rainbow",
            Self::Pastel => "Pastel",
            Self::Iridescent => "Iridescent",
            Self::Ocean => "Ocean",
            Self::Sunset => "Sunset",
            Self::Neon => "Neon",
            Self::Ember => "Ember",
            Self::Aurora => "Aurora",
            Self::Biolume => "Biolume",
            Self::Plasma => "Plasma",
            Self::Solar => "Solar",
            Self::Cyber => "Cyber",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&r| r == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let idx = Self::ALL.iter().position(|&r| r == self).unwrap_or(0);
        Self::ALL[(idx + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub fn stops(self) -> (Vec3, Vec3, Vec3) {
        match self {
            Self::Rainbow | Self::Pastel | Self::Iridescent | Self::Ocean => (
                Vec3::new(0.05, 0.16, 0.45),
                Vec3::new(0.10, 0.68, 0.90),
                Vec3::new(0.78, 0.98, 1.00),
            ),
            Self::Sunset => (
                Vec3::new(0.20, 0.06, 0.32),
                Vec3::new(0.90, 0.25, 0.48),
                Vec3::new(1.00, 0.82, 0.36),
            ),
            Self::Neon => (
                Vec3::new(0.16, 0.08, 0.66),
                Vec3::new(0.96, 0.16, 0.74),
                Vec3::new(0.22, 0.98, 0.92),
            ),
            Self::Ember => (
                Vec3::new(0.20, 0.04, 0.04),
                Vec3::new(0.96, 0.34, 0.06),
                Vec3::new(1.00, 0.92, 0.48),
            ),
            Self::Aurora => (
                Vec3::new(0.04, 0.18, 0.28),
                Vec3::new(0.12, 0.82, 0.48),
                Vec3::new(0.76, 0.44, 0.98),
            ),
            Self::Biolume => (
                Vec3::new(0.02, 0.04, 0.16),
                Vec3::new(0.04, 0.52, 0.78),
                Vec3::new(0.38, 1.00, 0.86),
            ),
            Self::Plasma => (
                Vec3::new(0.12, 0.02, 0.34),
                Vec3::new(0.86, 0.12, 0.54),
                Vec3::new(1.00, 0.92, 0.72),
            ),
            Self::Solar => (
                Vec3::new(0.10, 0.06, 0.08),
                Vec3::new(0.88, 0.56, 0.12),
                Vec3::new(1.00, 0.98, 0.82),
            ),
            Self::Cyber => (
                Vec3::new(0.05, 0.08, 0.14),
                Vec3::new(0.08, 0.88, 0.42),
                Vec3::new(0.82, 1.00, 0.36),
            ),
        }
    }

    #[inline]
    pub fn sample(self, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let (c0, c1, c2) = self.stops();
        let rgb = if t < 0.5 {
            let u = t * 2.0;
            let s = u * u * (3.0 - 2.0 * u);
            c0.lerp(c1, s)
        } else {
            let u = (t - 0.5) * 2.0;
            let s = u * u * (3.0 - 2.0 * u);
            c1.lerp(c2, s)
        };
        Color::srgb(rgb.x, rgb.y, rgb.z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RenderMode {
    #[default]
    Water,
    Particles,
}

impl RenderMode {
    pub const ALL: [Self; 2] = [Self::Water, Self::Particles];

    pub fn name(self) -> &'static str {
        match self {
            Self::Water => "Water",
            Self::Particles => "Particles",
        }
    }

    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|&mode| mode == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

#[derive(Resource)]
pub struct SimState {
    pub paused: bool,
    pub render_mode: RenderMode,
    pub gravity_enabled: bool,
    pub gravity_strength: f32,
    pub gravity_direction: GravityDirection,
    pub motion_mode: MotionMode,
    pub cursor_mode: CursorMode,
    pub container_shape: ContainerShape,
    pub force_strength: f32,
    pub spawn_amount: usize,
    pub unit_radius: f32,
    pub gradient_mode: ParticleGradientMode,
    pub gradient_reversed: bool,
    pub color_ramp: ParticleColorRamp,
    pub unit_count: usize,
    pub low_fps: bool,
    pub rng_seed: u64,
}

impl Default for SimState {
    fn default() -> Self {
        Self {
            paused: false,
            render_mode: RenderMode::default(),
            gravity_enabled: false,
            gravity_strength: DEFAULT_GRAVITY_STRENGTH,
            gravity_direction: GravityDirection::default(),
            motion_mode: MotionMode::default(),
            cursor_mode: CursorMode::default(),
            container_shape: ContainerShape::default(),
            force_strength: 900.0,
            spawn_amount: DEFAULT_SPAWN_AMOUNT,
            unit_radius: DEFAULT_UNIT_RADIUS,
            gradient_mode: ParticleGradientMode::default(),
            gradient_reversed: false,
            color_ramp: ParticleColorRamp::default(),
            unit_count: 0,
            low_fps: false,
            rng_seed: 0x1234_5678_9abc_def0,
        }
    }
}

impl SimState {
    pub fn next_f32(&mut self) -> f32 {
        let mut x = self.rng_seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_seed = x;
        ((x >> 40) as f32) / ((1u64 << 24) as f32)
    }

    #[inline]
    pub fn unit_sprite_size(&self) -> Vec2 {
        let scale = match self.render_mode {
            RenderMode::Water => 9.5,
            RenderMode::Particles => 2.0,
        };
        Vec2::splat(self.unit_radius * scale)
    }

    pub fn uses_standard_particle_colors(&self) -> bool {
        self.render_mode == RenderMode::Particles
            && self.gradient_mode != ParticleGradientMode::Density
    }
}

#[inline]
pub fn particle_color(pos: Vec2, vel: Vec2, base_hue: f32, state: &SimState) -> Color {
    let t = match state.gradient_mode {
        ParticleGradientMode::Speed => {
            let max_speed = if matches!(
                state.color_ramp,
                ParticleColorRamp::Rainbow
                    | ParticleColorRamp::Pastel
                    | ParticleColorRamp::Iridescent
            ) {
                220.0
            } else {
                280.0
            };
            (vel.length() / max_speed).clamp(0.0, 1.0)
        }
        ParticleGradientMode::Height => {
            ((pos.y + ARENA_HALF_H) / (2.0 * ARENA_HALF_H)).clamp(0.0, 1.0)
        }
        // Density colors are computed together in update_density_colors.
        ParticleGradientMode::Density => 0.0,
        ParticleGradientMode::Radial => {
            let max_r = ARENA_HALF_W.hypot(ARENA_HALF_H) * 0.85;
            (pos.length() / max_r).clamp(0.0, 1.0)
        }
        ParticleGradientMode::Flow => (vel.y.atan2(vel.x) / TAU + 0.5).clamp(0.0, 1.0),
    };
    color_for_gradient(t, base_hue, state)
}

#[inline]
fn color_for_gradient(t: f32, base_hue: f32, state: &SimState) -> Color {
    let t = if state.gradient_reversed { 1.0 - t } else { t };
    match state.color_ramp {
        ParticleColorRamp::Rainbow => Color::hsl(base_hue, 0.85, 0.48 + t * 0.25),
        ParticleColorRamp::Pastel => Color::hsl(base_hue, 0.65, 0.66 + t * 0.18),
        ParticleColorRamp::Iridescent => {
            Color::hsl((base_hue + t * 140.0) % 360.0, 0.90, 0.48 + t * 0.24)
        }
        ramp => ramp.sample(t),
    }
}

#[derive(Component)]
pub struct Unit {
    pub pos: Vec2,
    pub vel: Vec2,
    pub base_hue: f32,
    pub heat: f32,
}

#[derive(Resource)]
pub struct SpatialGrid {
    pub cols: usize,
    pub rows: usize,
    pub cell_size: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub cells: Vec<Vec<usize>>,
}

impl SpatialGrid {
    pub fn new(half_w: f32, half_h: f32, cell_size: f32) -> Self {
        let cols = ((half_w * 2.0) / cell_size).ceil() as usize + 2;
        let rows = ((half_h * 2.0) / cell_size).ceil() as usize + 2;
        Self {
            cols,
            rows,
            cell_size,
            origin_x: -half_w - cell_size,
            origin_y: -half_h - cell_size,
            cells: vec![Vec::with_capacity(8); cols * rows],
        }
    }

    pub fn clear(&mut self) {
        for cell in &mut self.cells {
            cell.clear();
        }
    }

    pub fn rebuild(&mut self, half_w: f32, half_h: f32, cell_size: f32) {
        let cols = ((half_w * 2.0) / cell_size).ceil() as usize + 2;
        let rows = ((half_h * 2.0) / cell_size).ceil() as usize + 2;
        self.cols = cols;
        self.rows = rows;
        self.cell_size = cell_size;
        self.origin_x = -half_w - cell_size;
        self.origin_y = -half_h - cell_size;
        let needed = cols * rows;
        if self.cells.len() < needed {
            self.cells.resize_with(needed, || Vec::with_capacity(8));
        } else {
            self.cells.truncate(needed);
        }
    }

    #[inline]
    pub fn cell_coords(&self, pos: Vec2) -> (isize, isize) {
        let cx = ((pos.x - self.origin_x) / self.cell_size).floor() as isize;
        let cy = ((pos.y - self.origin_y) / self.cell_size).floor() as isize;
        (
            cx.clamp(0, self.cols as isize - 1),
            cy.clamp(0, self.rows as isize - 1),
        )
    }

    #[inline]
    pub fn insert(&mut self, idx: usize, pos: Vec2) {
        let (cx, cy) = self.cell_coords(pos);
        self.cells[cy as usize * self.cols + cx as usize].push(idx);
    }
}

#[inline]
fn density_samples(pos: Vec2, grid: &SpatialGrid) -> [(usize, f32); 4] {
    // Interpolate between cell centers so colors don't jump at cell boundaries.
    let origin = Vec2::new(grid.origin_x, grid.origin_y);
    let last_center = Vec2::new((grid.cols - 1) as f32, (grid.rows - 1) as f32);
    let coords = ((pos - origin) / grid.cell_size - Vec2::splat(0.5))
        .clamp(Vec2::ZERO, last_center);
    let x = (coords.x as usize).min(grid.cols - 2);
    let y = (coords.y as usize).min(grid.rows - 2);
    let tx = coords.x - x as f32;
    let ty = coords.y - y as f32;
    let cell = y * grid.cols + x;
    [
        (cell, (1.0 - tx) * (1.0 - ty)),
        (cell + 1, tx * (1.0 - ty)),
        (cell + grid.cols, (1.0 - tx) * ty),
        (cell + grid.cols + 1, tx * ty),
    ]
}

pub fn update_density_colors(
    state: Res<SimState>,
    grid: Res<SpatialGrid>,
    changed_units: Query<(), Changed<Unit>>,
    mut units: Query<(&Unit, &mut Sprite)>,
    mut occupancy: Local<Vec<f32>>,
    mut previous_settings: Local<Option<(usize, f32, ParticleColorRamp, bool)>>,
) {
    if state.render_mode != RenderMode::Particles
        || state.gradient_mode != ParticleGradientMode::Density
    {
        *previous_settings = None;
        return;
    }

    let settings = (
        state.unit_count,
        grid.cell_size,
        state.color_ramp,
        state.gradient_reversed,
    );
    if *previous_settings == Some(settings) && changed_units.is_empty() {
        return;
    }
    *previous_settings = Some(settings);

    occupancy.resize(grid.cols * grid.rows, 0.0);
    occupancy.fill(0.0);
    for (unit, _) in &units {
        for (cell, weight) in density_samples(unit.pos, &grid) {
            occupancy[cell] += weight;
        }
    }

    // Roughly eight neighbors in a circle one cell wide in radius is 2.5 per cell area.
    const FULL_DENSITY: f32 = 2.5;
    for (unit, mut sprite) in &mut units {
        let mut neighbors = 0.0;
        for (cell, weight) in density_samples(unit.pos, &grid) {
            // Exclude the particle's own contribution so isolated particles stay at the low end.
            neighbors += (occupancy[cell] - weight) * weight;
        }
        let density = (neighbors / FULL_DENSITY).clamp(0.0, 1.0);
        sprite.color = color_for_gradient(density, unit.base_hue, &state);
    }
}

pub fn spawn_units(
    commands: &mut Commands,
    assets: &UnitAssets,
    state: &mut SimState,
    count: usize,
) {
    let size = state.unit_sprite_size();
    let (texture, layer) = assets.unit_render_assets(state.render_mode);

    let radius = state.unit_radius;
    let shape = state.container_shape;
    let mut batch = Vec::with_capacity(count);
    for _ in 0..count {
        let pos = shape.random_point(state, radius);
        let angle = state.next_f32() * TAU;
        let speed = 55.0 + state.next_f32() * 65.0;
        let base_hue = state.next_f32() * 360.0;
        let vel = Vec2::new(angle.cos() * speed, angle.sin() * speed);
        let heat = state.next_f32();

        let color = if state.uses_standard_particle_colors() {
            particle_color(pos, vel, base_hue, state)
        } else {
            Color::WHITE
        };

        batch.push((
            Sprite {
                image: texture.clone(),
                color,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 0.0),
            layer.clone(),
            Unit {
                pos,
                vel,
                base_hue,
                heat,
            },
        ));
    }

    commands.spawn_batch(batch);
    state.unit_count += count;
}

pub fn spawn_units_at(
    commands: &mut Commands,
    assets: &UnitAssets,
    state: &mut SimState,
    center: Vec2,
    count: usize,
    spread: f32,
) {
    let size = state.unit_sprite_size();
    let (texture, layer) = assets.unit_render_assets(state.render_mode);

    let radius = state.unit_radius;
    let shape = state.container_shape;
    let mut batch = Vec::with_capacity(count);
    for _ in 0..count {
        let jitter_a = state.next_f32() * TAU;
        let jitter_r = state.next_f32().sqrt() * spread;
        let candidate = center + Vec2::new(jitter_a.cos() * jitter_r, jitter_a.sin() * jitter_r);
        let pos = if shape.contains(candidate, radius) {
            candidate
        } else if shape.contains(center, radius) {
            center
        } else {
            continue;
        };

        let angle = state.next_f32() * TAU;
        let speed = 15.0 + state.next_f32() * 35.0;
        let base_hue = state.next_f32() * 360.0;
        let vel = Vec2::new(angle.cos() * speed, angle.sin() * speed);
        let heat = state.next_f32();

        let color = if state.uses_standard_particle_colors() {
            particle_color(pos, vel, base_hue, state)
        } else {
            Color::WHITE
        };

        batch.push((
            Sprite {
                image: texture.clone(),
                color,
                custom_size: Some(size),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 0.0),
            layer.clone(),
            Unit {
                pos,
                vel,
                base_hue,
                heat,
            },
        ));
    }

    let spawned = batch.len();
    if spawned > 0 {
        commands.spawn_batch(batch);
        state.unit_count += spawned;
    }
}

pub fn step_simulation(
    state: Res<SimState>,
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform), Without<OffscreenCamera>>,
    ui_interactions: Query<&Interaction>,
    mut grid: ResMut<SpatialGrid>,
    mut query: Query<(&mut Unit, &mut Transform, &mut Sprite)>,
) {
    if state.paused {
        return;
    }

    let dt = time.delta_secs().min(0.033);
    if dt <= 1e-5 {
        return;
    }

    let over_ui = ui_interactions.iter().any(|i| *i != Interaction::None);
    let cursor_force = if state.cursor_mode == CursorMode::Force
        && !over_ui
        && (buttons.pressed(MouseButton::Left) || buttons.pressed(MouseButton::Right))
    {
        let attract = buttons.pressed(MouseButton::Right);
        windows
            .single()
            .ok()
            .and_then(|w| w.cursor_position())
            .and_then(|cursor_pos| {
                camera_q
                    .single()
                    .ok()
                    .and_then(|(cam, cam_tf)| cam.viewport_to_world_2d(cam_tf, cursor_pos).ok())
            })
            .map(|world_pos| (world_pos, if attract { 1.0_f32 } else { -1.0_f32 }))
    } else {
        None
    };

    let mut data: Vec<(Vec2, Vec2, f32)> = Vec::with_capacity(state.unit_count);
    for (unit, _, _) in &query {
        data.push((unit.pos, unit.vel, unit.heat));
    }

    let n = data.len();
    if n == 0 {
        return;
    }

    let radius = state.unit_radius;
    let min_x = -ARENA_HALF_W + radius;
    let max_x = ARENA_HALF_W - radius;
    let min_y = -ARENA_HALF_H + radius;
    let max_y = ARENA_HALF_H - radius;
    let circle_max_r = (ARENA_HALF_H - radius).max(1.0);

    let gravity_enabled = state.gravity_enabled;
    let gravity_strength = state.gravity_strength;
    let gravity_direction = state.gravity_direction;
    let motion_mode = state.motion_mode;
    let container_shape = state.container_shape;
    let elapsed = time.elapsed_secs();

    #[inline]
    fn resolve_wall(
        pos: &mut Vec2,
        vel: &mut Vec2,
        outward_normal: Vec2,
        penetration: f32,
        gravity_enabled: bool,
        g_dir: Vec2,
        default_bounce: f32,
    ) {
        *pos -= outward_normal * penetration;
        let vn = vel.dot(outward_normal);
        if vn > 0.0 {
            let is_floor = gravity_enabled && g_dir.dot(outward_normal) > 0.25;
            let bounce = if is_floor { 0.30 } else { default_bounce };
            let mut tangent = *vel - outward_normal * vn;
            if is_floor {
                tangent *= 0.985;
            }
            *vel = tangent - outward_normal * (vn * bounce);
        }
    }

    for (pos, vel, heat) in &mut data {
        let mut g_dir = Vec2::ZERO;
        match motion_mode {
            MotionMode::Fluid => {
                if gravity_enabled {
                    g_dir = gravity_direction.dir_at(*pos);
                    *vel += g_dir * gravity_strength * dt;
                }
            }
            MotionMode::LavaLamp => {
                let (up_dir, h) = if gravity_enabled && gravity_direction == GravityDirection::Center
                {
                    let up = if pos.length_squared() > 1.0 {
                        pos.normalize()
                    } else {
                        Vec2::Y
                    };
                    let norm_h = (1.0 - pos.length() / ARENA_HALF_H).clamp(0.0, 1.0);
                    (up, norm_h)
                } else {
                    let down = if gravity_enabled {
                        gravity_direction.dir_at(*pos)
                    } else {
                        Vec2::NEG_Y
                    };
                    let up = -down;
                    let norm_h = ((pos.dot(up) + ARENA_HALF_H) / (2.0 * ARENA_HALF_H)).clamp(0.0, 1.0);
                    (up, norm_h)
                };
                g_dir = -up_dir;

                if h < 0.24 {
                    *heat = (*heat + (1.0 - h / 0.24) * 0.55 * dt).min(1.0);
                } else if h > 0.76 {
                    *heat = (*heat - ((h - 0.76) / 0.24) * 0.55 * dt).max(0.0);
                }

                let buoyancy = (*heat - 0.50) * 340.0;
                let perp = Vec2::new(-up_dir.y, up_dir.x);
                let plume = (pos.dot(perp) * 0.015 + elapsed * 0.45 + *heat * 3.0).sin() * 45.0;
                *vel += up_dir * buoyancy * dt + perp * plume * dt;
                *vel *= (1.0 - 2.4 * dt).max(0.0);
            }
            MotionMode::Swirl => {
                if gravity_enabled {
                    g_dir = gravity_direction.dir_at(*pos);
                    *vel += g_dir * gravity_strength * dt;
                }
                let r_sq = pos.length_squared();
                if r_sq > 4.0 {
                    let r = r_sq.sqrt();
                    let radial = *pos / r;
                    let tangent = Vec2::new(-radial.y, radial.x);
                    *vel += (tangent * 280.0 - radial * 95.0) * dt;
                }
            }
            MotionMode::ZeroG => {
                let drift_x = (pos.y * 0.012 + elapsed * 0.6).sin() * 24.0;
                let drift_y = (pos.x * 0.012 - elapsed * 0.5).cos() * 24.0;
                *vel += Vec2::new(drift_x, drift_y) * dt;
                *vel *= (1.0 - 0.15 * dt).max(0.0);
            }
        }

        if let Some((target, dir)) = cursor_force {
            let delta = target - *pos;
            let dist_sq = delta.length_squared();
            if dist_sq > 1.0 && dist_sq < 220.0 * 220.0 {
                let dist = dist_sq.sqrt();
                let strength = (1.0 - dist / 220.0) * state.force_strength * dir;
                *vel += (delta / dist) * strength * dt;
            }
        }

        let speed = vel.length();
        let base_max: f32 = match motion_mode {
            MotionMode::LavaLamp => 150.0,
            MotionMode::ZeroG => 220.0,
            MotionMode::Fluid | MotionMode::Swirl => {
                if gravity_enabled {
                    460.0_f32.max(gravity_strength * 0.9)
                } else {
                    260.0
                }
            }
        };
        let max_speed = base_max.max(state.force_strength * 0.45);
        if speed > max_speed {
            *vel *= max_speed / speed;
        } else if motion_mode == MotionMode::Fluid && !gravity_enabled && speed > 1.0 && speed < 50.0
        {
            *vel *= (speed + 40.0 * dt) / speed;
        }

        *pos += *vel * dt;

        let default_bounce = match motion_mode {
            MotionMode::LavaLamp => 0.25,
            MotionMode::ZeroG => 0.95,
            MotionMode::Fluid | MotionMode::Swirl => {
                if gravity_enabled {
                    0.45
                } else {
                    1.0
                }
            }
        };
        let wall_gravity =
            motion_mode == MotionMode::LavaLamp || (gravity_enabled && motion_mode != MotionMode::ZeroG);
        match container_shape {
            ContainerShape::Rectangle => {
                if pos.x < min_x {
                    resolve_wall(pos, vel, Vec2::NEG_X, min_x - pos.x, wall_gravity, g_dir, default_bounce);
                } else if pos.x > max_x {
                    resolve_wall(pos, vel, Vec2::X, pos.x - max_x, wall_gravity, g_dir, default_bounce);
                }
                if pos.y < min_y {
                    resolve_wall(pos, vel, Vec2::NEG_Y, min_y - pos.y, wall_gravity, g_dir, default_bounce);
                } else if pos.y > max_y {
                    resolve_wall(pos, vel, Vec2::Y, pos.y - max_y, wall_gravity, g_dir, default_bounce);
                }
            }
            ContainerShape::Circle => {
                let dist_sq = pos.length_squared();
                if dist_sq > circle_max_r * circle_max_r {
                    let dist = dist_sq.sqrt();
                    let normal = *pos / dist;
                    resolve_wall(pos, vel, normal, dist - circle_max_r, wall_gravity, g_dir, default_bounce);
                }
            }
            ContainerShape::Hexagon | ContainerShape::Triangle => {
                let sides: usize = if container_shape == ContainerShape::Hexagon { 6 } else { 3 };
                let step = TAU / sides as f32;
                let apothem = (ARENA_HALF_H * (std::f32::consts::PI / sides as f32).cos() - radius).max(1.0);
                let passes = if sides == 3 { 2 } else { 1 };
                for _ in 0..passes {
                    for k in 0..sides {
                        let angle = std::f32::consts::FRAC_PI_2 + (k as f32 + 0.5) * step;
                        let normal = Vec2::new(angle.cos(), angle.sin());
                        let pen = pos.dot(normal) - apothem;
                        if pen > 0.0 {
                            resolve_wall(pos, vel, normal, pen, wall_gravity, g_dir, default_bounce);
                        }
                    }
                }
            }
        }
    }

    let target_cell_size = grid_cell_size(radius);
    if (grid.cell_size - target_cell_size).abs() > 0.01 {
        grid.rebuild(ARENA_HALF_W, ARENA_HALF_H, target_cell_size);
    }

    grid.clear();
    for (i, (pos, _, _)) in data.iter().enumerate() {
        grid.insert(i, *pos);
    }

    let min_dist = radius * 2.0;
    let min_dist_sq = min_dist * min_dist;
    let diffuse_heat = motion_mode == MotionMode::LavaLamp;

    let cols = grid.cols as isize;
    let rows = grid.rows as isize;

    for i in 0..n {
        let pos_i = data[i].0;
        let (cx, cy) = grid.cell_coords(pos_i);

        for ny in (cy - 1).max(0)..=(cy + 1).min(rows - 1) {
            for nx in (cx - 1).max(0)..=(cx + 1).min(cols - 1) {
                let cell_idx = ny as usize * grid.cols + nx as usize;
                for &j in &grid.cells[cell_idx] {
                    if j <= i {
                        continue;
                    }
                    let delta = data[j].0 - data[i].0;
                    let dist_sq = delta.length_squared();
                    if dist_sq < min_dist_sq && dist_sq > 1e-6 {
                        let dist = dist_sq.sqrt();
                        let normal = delta / dist;
                        let overlap = 0.5 * (min_dist - dist);

                        data[i].0 -= normal * overlap;
                        data[j].0 += normal * overlap;

                        let rel_vel = data[j].1 - data[i].1;
                        let vel_along_normal = rel_vel.dot(normal);
                        if vel_along_normal < 0.0 {
                            let impulse = normal * vel_along_normal * 0.92;
                            data[i].1 += impulse;
                            data[j].1 -= impulse;
                        }

                        if diffuse_heat {
                            let avg = 0.5 * (data[i].2 + data[j].2);
                            data[i].2 += (avg - data[i].2) * 0.12;
                            data[j].2 += (avg - data[j].2) * 0.12;
                        }
                    }
                }
            }
        }
    }

    let update_colors = state.uses_standard_particle_colors();
    for ((mut unit, mut transform, mut sprite), (pos, vel, heat)) in query.iter_mut().zip(data) {
        unit.pos = pos;
        unit.vel = vel;
        unit.heat = heat;
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;

        if update_colors {
            sprite.color = particle_color(pos, vel, unit.base_hue, &state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_colors_follow_particle_edits_while_paused() {
        let mut app = App::new();
        app.insert_resource(SimState {
            paused: true,
            render_mode: RenderMode::Particles,
            gradient_mode: ParticleGradientMode::Density,
            color_ramp: ParticleColorRamp::Ocean,
            unit_count: 2,
            ..default()
        })
        .insert_resource(SpatialGrid::new(ARENA_HALF_W, ARENA_HALF_H, 12.0))
        .add_systems(Update, update_density_colors);

        let mut spawn = |pos| {
            app.world_mut()
                .spawn((
                    Unit {
                        pos,
                        vel: Vec2::ZERO,
                        base_hue: 0.0,
                        heat: 0.0,
                    },
                    Sprite::default(),
                ))
                .id()
        };
        let first = spawn(Vec2::ZERO);
        let second = spawn(Vec2::new(100.0, 0.0));

        app.update();
        let sparse = ParticleColorRamp::Ocean.sample(0.0);
        let color = |app: &App| app.world().get::<Sprite>(first).unwrap().color;
        assert_eq!(color(&app), sparse);

        app.world_mut().get_mut::<Unit>(second).unwrap().pos = Vec2::new(8.0, 0.0);
        app.update();
        assert_ne!(color(&app), sparse);

        app.world_mut().despawn(second);
        app.world_mut().resource_mut::<SimState>().unit_count -= 1;
        app.update();
        assert_eq!(color(&app), sparse);

        app.world_mut().resource_mut::<SimState>().gradient_reversed = true;
        app.update();
        assert_eq!(color(&app), ParticleColorRamp::Ocean.sample(1.0));
    }
}
