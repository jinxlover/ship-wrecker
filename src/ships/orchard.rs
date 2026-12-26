use super::*;
pub fn build(b: Builder) -> Ship { let mut s = super::mudlark::build(b); s.start.y += 0.0; s }
