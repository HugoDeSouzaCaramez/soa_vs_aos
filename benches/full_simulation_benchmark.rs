use criterion::{black_box, criterion_group, criterion_main, Criterion};

//Para poucas partículas AoS ganha, para muitas partículas SoA ganha
const NUM_PARTICLES: usize = 100_000_000;
const TIME_STEP: f32 = 0.016;

#[derive(Clone, Copy)]
struct Vec2 {
    x: f32,
    y: f32,
}

// --- AoS Implementation ---
#[derive(Clone, Copy)]
struct ParticleAoS {
    position: Vec2,
    velocity: Vec2,
    acceleration: Vec2,
    mass: f32,
}

impl ParticleAoS {
    fn new() -> Self {
        Self {
            position: Vec2 { x: 0.0, y: 0.0 },
            velocity: Vec2 { x: 0.0, y: 0.0 },
            acceleration: Vec2 { x: 0.0, y: 0.0 },
            mass: 1.0,
        }
    }
}

fn update_aos_simulation(particles: &mut [ParticleAoS]) {
    // 1. Calculate forces (e.g., attraction to center)
    for p in particles.iter_mut() {
        let dist_sq = p.position.x * p.position.x + p.position.y * p.position.y;
        p.acceleration.x = -p.position.x / dist_sq.sqrt();
        p.acceleration.y = -p.position.y / dist_sq.sqrt();
    }

    // 2. Integrate
    for p in particles.iter_mut() {
        p.velocity.x += p.acceleration.x * TIME_STEP;
        p.velocity.y += p.acceleration.y * TIME_STEP;
        p.position.x += p.velocity.x * TIME_STEP;
        p.position.y += p.velocity.y * TIME_STEP;
    }
}

// --- SoA Implementation ---
struct ParticlesSoA {
    positions: Vec<Vec2>,
    velocities: Vec<Vec2>,
    accelerations: Vec<Vec2>,
    masses: Vec<f32>,
}

impl ParticlesSoA {
    fn new(count: usize) -> Self {
        Self {
            positions: vec![Vec2 { x: 0.0, y: 0.0 }; count],
            velocities: vec![Vec2 { x: 0.0, y: 0.0 }; count],
            accelerations: vec![Vec2 { x: 0.0, y: 0.0 }; count],
            masses: vec![1.0; count],
        }
    }
}

fn update_soa_simulation(p: &mut ParticlesSoA) {
    // 1. Calculate forces
    for i in 0..p.positions.len() {
        let pos = p.positions[i];
        let dist_sq = pos.x * pos.x + pos.y * pos.y;
        p.accelerations[i].x = -pos.x / dist_sq.sqrt();
        p.accelerations[i].y = -pos.y / dist_sq.sqrt();
    }

    // 2. Integrate
    for i in 0..p.positions.len() {
        p.velocities[i].x += p.accelerations[i].x * TIME_STEP;
        p.velocities[i].y += p.accelerations[i].y * TIME_STEP;
        p.positions[i].x += p.velocities[i].x * TIME_STEP;
        p.positions[i].y += p.velocities[i].y * TIME_STEP;
    }
}

fn benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("Particle Simulation");

    // Benchmark AoS
    group.bench_function("AoS", |b| {
        let mut particles = vec![ParticleAoS::new(); NUM_PARTICLES];
        b.iter(|| {
            update_aos_simulation(black_box(&mut particles));
        })
    });

    // Benchmark SoA
    group.bench_function("SoA", |b| {
        let mut particles = ParticlesSoA::new(NUM_PARTICLES);
        b.iter(|| {
            update_soa_simulation(black_box(&mut particles));
        })
    });

    group.finish();
}

criterion_group!(benches, benchmark);
criterion_main!(benches);
