//! Parser extensions that inspect the input without modifying it.
//!
//! *"Only one man stood and watched the sky, stood with terrible sadness in his eyes
//! and rubber bungs in his ears. He knew exactly what was happening and had known
//! ever since his Sub-Etha Sens-O-Matic had started winking in the dead of night
//! beside his pillar and woken him with a start."*
use crate::{input::Marker, Input};

#[allow(unused)] // for intra-doc links
use crate::Parser;

/// A trait that receives event hooks when certain parsing actions occur.
///
/// Unlike [`Parser::State`], this receives information about the incoming actions.
pub trait Recorder<'a, I: Input<'a>>: Default {
    /// A type the Recorder can use to revert to a previous state.
    ///
    /// For implementation reasons, this is required to be `Copy + Clone`.
    type SaveMarker: Copy + Clone;

    /// This function is called when a new token is read from the input stream.
    fn on_token(&mut self, token: I::Token);
    /// This function is called when a combinator saves the current state of the parse.
    fn on_save<'parse>(&self, offset: I::Offset) -> Self::SaveMarker;
    /// This function is called when a combinator rewinds to an earlier state of the parser.
    ///
    /// You can use [`Marker::ext_marker`] to get back the [`SaveMarker`][Self::SaveMarker]
    /// you originally created in [`on_save`][Self::on_save].
    fn on_rewind<'parse>(&mut self, marker: Marker<'a, 'parse, I, Self::SaveMarker>);
}

impl<'a, I: Input<'a>> Recorder<'a, I> for () {
    type SaveMarker = ();
    fn on_token(&mut self, _: <I as Input<'a>>::Token) {}
    fn on_save<'parse>(&self, _: <I as Input<'a>>::Offset) -> Self::SaveMarker {}
    fn on_rewind<'parse>(&mut self, _: Marker<'a, 'parse, I, Self>) {}
}
