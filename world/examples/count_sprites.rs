//! Counts Moonbell and Frostwood sprites in a grid of chunks of the default
//! world, so their rarity can be compared before and after a change to how
//! often they grow.
//!
//! Usage: `cargo run -p veloren-world --example count_sprites -- [stride]`
//! generates one chunk out of every `stride` × `stride` (default 16).
//!
//! A sprite counts as on the surface when it is at most `SURFACE_DEPTH` blocks
//! below the approximate ground altitude; deeper ones are in caves.

use common::{
    terrain::{SpriteKind, TerrainChunkSize},
    vol::{IntoVolIterator, RectVolSize},
};
use rayon::{
    ThreadPoolBuilder,
    iter::{IntoParallelIterator, ParallelIterator},
};
use std::io::{self, Write};
use vek::*;
use veloren_world::{
    World,
    sim::{DEFAULT_WORLD_MAP, DEFAULT_WORLD_SEED, FileOpts, WorldOpts},
};

const SURFACE_DEPTH: f32 = 16.0;

#[derive(Clone, Copy, Default)]
struct Counts {
    chunks: u64,
    moonbell_surface: u64,
    moonbell_caves: u64,
    frostwood: u64,
}

impl Counts {
    fn add(self, other: Self) -> Self {
        Self {
            chunks: self.chunks + other.chunks,
            moonbell_surface: self.moonbell_surface + other.moonbell_surface,
            moonbell_caves: self.moonbell_caves + other.moonbell_caves,
            frostwood: self.frostwood + other.frostwood,
        }
    }
}

fn main() -> io::Result<()> {
    let stride: i32 = std::env::args()
        .nth(1)
        .map(|arg| arg.parse().expect("stride must be a positive integer"))
        .unwrap_or(16)
        .max(1);
    let mut out = io::stdout().lock();
    writeln!(out, "Loading world (seed {DEFAULT_WORLD_SEED})")?;
    let pool = ThreadPoolBuilder::new().build().unwrap();
    let (world, index) = World::generate(
        DEFAULT_WORLD_SEED,
        WorldOpts {
            seed_elements: true,
            world_file: FileOpts::LoadAsset(DEFAULT_WORLD_MAP.into()),
            calendar: None,
        },
        &pool,
        &|_| {},
    );

    let size = world.sim().get_size().as_::<i32>();
    let coords: Vec<_> = (stride / 2..size.y)
        .step_by(stride as usize)
        .flat_map(|y| {
            (stride / 2..size.x)
                .step_by(stride as usize)
                .map(move |x| Vec2::new(x, y))
        })
        .collect();
    writeln!(out, "Generating {} chunks", coords.len())?;

    let counts = pool.install(|| {
        coords
            .into_par_iter()
            .map(|pos| {
                let Ok((chunk, _)) =
                    world.generate_chunk(index.as_index_ref(), pos, None, || false, None)
                else {
                    return Counts::default();
                };
                let chunk_wpos = pos * TerrainChunkSize::RECT_SIZE.as_::<i32>();
                let lo = Vec3::new(0, 0, chunk.get_min_z());
                let hi = TerrainChunkSize::RECT_SIZE.as_().with_z(chunk.get_max_z());
                chunk.vol_iter(lo, hi).fold(
                    Counts {
                        chunks: 1,
                        ..Counts::default()
                    },
                    |counts, (block_pos, block)| match block.get_sprite() {
                        Some(SpriteKind::Moonbell) => {
                            let ground = world
                                .sim()
                                .get_alt_approx(chunk_wpos + block_pos.xy())
                                .unwrap_or(f32::MIN);
                            if block_pos.z as f32 >= ground - SURFACE_DEPTH {
                                Counts {
                                    moonbell_surface: counts.moonbell_surface + 1,
                                    ..counts
                                }
                            } else {
                                Counts {
                                    moonbell_caves: counts.moonbell_caves + 1,
                                    ..counts
                                }
                            }
                        },
                        Some(SpriteKind::Frostwood) => Counts {
                            frostwood: counts.frostwood + 1,
                            ..counts
                        },
                        _ => counts,
                    },
                )
            })
            .reduce(Counts::default, Counts::add)
    });

    writeln!(out, "Chunks:    {}", counts.chunks)?;
    writeln!(out, "Moonbell (surface): {}", counts.moonbell_surface)?;
    writeln!(out, "Moonbell (caves):   {}", counts.moonbell_caves)?;
    writeln!(out, "Frostwood:          {}", counts.frostwood)?;
    if counts.frostwood > 0 {
        let moonbell = counts.moonbell_surface + counts.moonbell_caves;
        writeln!(
            out,
            "Moonbell / Frostwood: {:.2}",
            moonbell as f64 / counts.frostwood as f64
        )?;
    }
    Ok(())
}
