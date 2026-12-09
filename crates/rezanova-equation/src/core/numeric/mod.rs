//! Certified numerics (mirrors `core/numeric/`, W0C-1 PORT3): isolated real zeros with their certificates, and the
//! exclusion cover of answers that carry them. The Krawczyk test and the interval boxes of certified system points
//! (`krawczyk.ts`, `interval.ts`, `systems.ts`, `cover-box.ts`) serve the systems solver and come with PORT4.

pub mod cover;
pub mod isolated;

#[cfg(test)]
mod tests;
