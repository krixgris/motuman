//! MIDI message types and command throttling/scaling utilities.

/// Wrapper associating a MIDI message with a [`crate::motu::MotuCommand`].
pub mod midicommand;
/// Classification of raw MIDI message status bytes.
pub mod miditype;
