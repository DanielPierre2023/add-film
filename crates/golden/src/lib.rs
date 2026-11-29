//! Golden-image tests for ADD Film's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`add-film-render`) and compares it with a committed PNG
//! in `goldens/` using `add_film_testkit::golden`. The same scenes are composited on the GPU
//! (`add-film-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `ADD_FILM_BLESS=1 cargo test -p add-film-golden`.
