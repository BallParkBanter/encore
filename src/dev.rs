//! Hooks read from the environment.
//!
//! Demo and test switches (`ENCORE_DEMO*`) work in every build: they only change window size,
//! take screenshots, run scripted steps, print stats or read fake sensors and fake D-Bus
//! signals; they never point Encore at other files than the ones given to it.
//! Developer switches (`ENCORE_DEV_*`) work in debug builds only.

pub fn demo_var(name: &str) -> Option<String> {
    debug_assert!(name.starts_with("ENCORE_DEMO"));
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

pub fn dev_var(name: &str) -> Option<String> {
    if cfg!(debug_assertions) {
        std::env::var(name).ok().filter(|v| !v.is_empty())
    } else {
        None
    }
}
