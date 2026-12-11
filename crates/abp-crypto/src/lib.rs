//! Authenticated record protection primitives for ABP/0.1.
//!
//! These primitives are not a complete key exchange or authentication system.
//! Callers must supply fresh, independently derived directional keys and nonce
//! prefixes for every session. See `docs/security-model.md` before integration.

mod record;

pub use record::{RecordError, RecordOpener, RecordSealer, TrafficDirection};
