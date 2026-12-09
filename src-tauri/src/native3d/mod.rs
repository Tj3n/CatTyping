//! K53 spike: the 3D cat drawn natively with wgpu (Metal) in the pet window. Opt-in: cargo feature `native3d`.
pub mod cat;
pub mod geom;
pub mod math;
pub mod pick;

#[cfg(test)]
mod fixture_tests;
