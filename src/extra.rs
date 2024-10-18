//! Generic error, state and context types for parsers
//! Useful for custom allocation, error handling, context-specific parsers, and more.

use recorder::Recorder;

use super::*;

type DefaultErr = EmptyErr;
type DefaultState = ();
type DefaultCtx = ();
type DefaultRecorder = ();

/// A trait for extra types on a [`Parser`] that control the behavior of certain combinators and output.
///
/// Currently, this consists of the error type emitted, the state type used in the `*_state` combinators,
/// and the context type used in the `*_ctx` and `*configure` parsers.
///
/// This trait is sealed and so cannot be implemented by other crates because all uses should instead
/// go through the types defined in this module.
pub trait ParserExtra<'a, I>: 'a + Sealed
where
    I: Input<'a>,
{
    /// Error type to use for the parser. This type must implement [`Error`], and when it fails,
    /// the parser will return a set of this type to describe why the failure occurred.
    type Error: Error<'a, I> + 'a;
    /// State type to use for the parser. This is used to provide stateful *output* of the parser,
    /// such as interned identifiers or position-dependent name resolution, however *cannot* influence
    /// the actual progress of the parser - for that, use [`Self::Context`].
    ///
    /// For examples of using this type, see [`Parser::map_with`] or [`Parser::foldl_with`].
    type State: 'a;
    /// Context used for parser configuration. This is used to provide context-sensitive parsing of *input*.
    /// Context-sensitive parsing in chumsky is always left-hand sensitive - context for the parse must originate
    /// from an earlier point in the stream than the parser relying on it. This can affect the output of a parser,
    /// but for things that don't wish to alter the actual rules of parsing, one should instead prefer [`Self::State`].
    ///
    /// For examples of using this type, see [`Parser::ignore_with_ctx`], [`Parser::then_with_ctx`] and [`ConfigParser::configure`].
    type Context: 'a;
    /// A type that "records" the parsing progress.
    ///
    /// This is used to allow introspecting the backtracking progress of the library.
    /// It cannot modify the parser, nor affect any decisions about how the input is parsed.
    type Recorder: Recorder<'a, I> + 'a;
}

/// Use all default extra types. See [`ParserExtra`] for more details.
pub type Default = Full<DefaultErr, DefaultState, DefaultCtx, DefaultRecorder>;

/// Use specified error type, but default other types. See [`ParserExtra`] for more details.
pub type Err<E> = Full<E, DefaultState, DefaultCtx, DefaultRecorder>;

/// Use specified state type, but default other types. See [`ParserExtra`] for more details.
///
/// Use `State<S>` or `Full<E, S, C>` as the `Extra` type parameter of a parser to use a custom state type.
/// You can then use `parser().parse_with_state(&mut S)` to parse with a custom state.
///
/// See [`Parser::map_with`] for examples.
pub type State<S> = Full<DefaultErr, S, DefaultCtx, DefaultRecorder>;

/// Use specified context type, but default other types. See [`ParserExtra`] for more details.
pub type Context<C> = Full<DefaultErr, DefaultState, C, DefaultRecorder>;

/// Use specified recorder type, but default other types. See [`ParserExtra`] for more details.
// pub type Recorder<R> = Full<DefaultErr, DefaultState, DefaultCtx, R>;

/// Specify all extra types. See [`ParserExtra`] for more details.
pub struct Full<E, S, C, R>(PhantomData<(E, S, C, R)>);

impl<E, S, C, R> Sealed for Full<E, S, C, R> {}
impl<'a, I, E, S, C, R> ParserExtra<'a, I> for Full<E, S, C, R>
where
    I: Input<'a>,
    E: Error<'a, I> + 'a,
    R: Recorder<'a, I> + 'a,
    S: 'a,
    C: 'a,
{
    type Error = E;
    type State = S;
    type Context = C;
    type Recorder = R;
}
