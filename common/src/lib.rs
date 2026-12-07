pub mod example;
pub mod grid;
pub mod line2d;
pub mod linear;
pub mod point2d;
pub mod point3d;
pub mod polygon;
pub mod rational;
pub mod solution;
pub use example::{ExampleCheck, check_example};
pub use solution::{SolutionCheck, check_solution};

/// Starts the logger. It writes to stderr and is silent unless `RUST_LOG` is set,
/// for example `RUST_LOG=debug` (what `./aoc run --log` does).
pub fn init_logger() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("off"))
        .format_timestamp(None)
        .format_target(false)
        .try_init();
}
