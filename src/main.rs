use bevy::prelude::*;
use bevy_blog_widget::{BlogWidgetPlugin, SimState};

const NUM_BOIDS: usize = 80;
const SPEED: f32 = 300.0;
const COHERENCE: f32 = 0.02;
const SEPARATION: f32 = 30.0;
const SEPARATION_MULTIPLIER: f32 = 25.0;
const ALIGNMENT: f32 = 0.15;
const VISUAL_RANGE: f32 = 100.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Boids".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(BlogWidgetPlugin::default())
        .add_systems(OnEnter(SimState::Running), setup)
        .add_systems(Update, fly.run_if(in_state(SimState::Running)))
        // .add_systems(Startup, setup)
        // .add_systems(Update, fly)
        .run();
}

#[derive(Component)]
struct Boid {
    vel: Vec2,
}

fn setup(mut commands: Commands, window: Query<&Window>) {
    let window = window.single().unwrap();

    commands.spawn(Camera2d::default());

    let mut rng = Rng(12345);
    for _ in 0..NUM_BOIDS {
        let spawn_x = (window.width() / 2.0).min(300.0);
        let spawn_y = (window.height() / 2.0).min(300.0);
        let pos: Vec2 = Vec2::new(
            rng.f32_range(-spawn_x, spawn_x),
            rng.f32_range(-spawn_y, spawn_y),
        );
        let angle = rng.f32_range(0.0, std::f32::consts::TAU);
        let vel = Vec2::new(angle.cos(), angle.sin()) * SPEED;
        commands.spawn((
            DespawnOnExit(SimState::Running),
            Boid { vel },
            Sprite {
                color: Color::srgb(0.9, 0.9, 0.9),
                custom_size: Some(Vec2::new(12.0, 5.0)),
                ..default()
            },
            Transform::from_translation(pos.extend(2.0)),
        ));
    }
}

fn fly(mut query: Query<(&mut Boid, &mut Transform)>, time: Res<Time>, window: Query<&Window>) {
    let dt = time.delta_secs();
    let window = window.single().unwrap();
    let bounds_x = window.width() / 2.0;
    let bounds_y = window.height() / 2.0;

    let positions: Vec<Vec2> = query.iter().map(|i| i.1.translation.truncate()).collect();
    let velocities: Vec<Vec2> = query.iter().map(|i| i.0.vel).collect();
    for (mut boid, mut transform) in &mut query {
        let pos = transform.translation.truncate();

        let nearby: Vec<Vec2> = positions
            .iter()
            .filter(|p| pos.distance(**p) < VISUAL_RANGE && **p != pos)
            .copied()
            .collect();

        let nearby_vels: Vec<Vec2> = positions
            .iter()
            .zip(velocities.iter())
            .filter(|(p, _)| pos.distance(**p) < VISUAL_RANGE && **p != pos)
            .map(|(_, v)| *v)
            .collect();

        let nearby_count = nearby.len();

        if nearby_count > 0 {
            let nearby_pos_total = total(&nearby);
            let nearby_vel_total = total(&nearby_vels);
            boid.vel += generate_vec_from_avgs(&pos, &nearby_pos_total, &nearby_count, COHERENCE);

            let v = boid.vel;
            boid.vel += generate_vec_from_avgs(&v, &nearby_vel_total, &nearby_count, ALIGNMENT);
        }

        boid.vel += avoid_collision(&pos, &positions);

        boid.vel = boid.vel.clamp_length(SPEED * 0.5, SPEED);

        let pos = pos + boid.vel * dt;

        let wrapped = Vec2::new(wrap(pos.x, bounds_x), wrap(pos.y, bounds_y));

        transform.translation = wrapped.extend(2.0);
        transform.rotation = Quat::from_rotation_z(boid.vel.y.atan2(boid.vel.x));
    }
}

fn total(items: &Vec<Vec2>) -> Vec2 {
    items.iter().sum()
}
fn generate_vec_from_avgs(pos: &Vec2, sum: &Vec2, n: &usize, multiplier: f32) -> Vec2 {
    if *n >= 1 {
        let avg = *sum / *n as f32;
        (avg - *pos) * multiplier
    } else {
        Vec2::ZERO
    }
}

fn avoid_collision(pos: &Vec2, all_positions: &Vec<Vec2>) -> Vec2 {
    let mut out = Vec2::ZERO;
    for other_pos in all_positions {
        if other_pos == pos {
            continue;
        }
        let distance: f32 = pos.distance(*other_pos);
        if distance < SEPARATION {
            let diff = pos - other_pos;
            let dist_sq = distance * distance;
            out += diff * (SEPARATION_MULTIPLIER / dist_sq);
        }
    }
    out
}

fn wrap(v: f32, bound: f32) -> f32 {
    let size = bound * 2.0;
    let mut v = v;
    while v > bound {
        v -= size;
    }
    while v < -bound {
        v += size;
    }
    v
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f32_range(&mut self, lo: f32, hi: f32) -> f32 {
        let t = (self.next() & 0xFFFFFF) as f32 / 0xFFFFFF as f32;
        lo + t * (hi - lo)
    }
}
