use core::fmt;
use core::str::FromStr;

use crate::{Inverter, Qualifier, Strategy};

/// What the size is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Layout.
    Dp,
    /// Text that follows the font scale of the user.
    Sp,
    /// Text that ignores the font scale.
    Em,
}

/// A short name of the family, such as `asdpPhia`, already understood.
///
/// Make one from a name with [`token!`](crate::token), which the compiler checks, or with [`Token::parse`] when the
/// name comes from a file. The fields can also be filled by hand:
///
/// ```
/// use appdimens::{token, Strategy, Token};
///
/// let by_hand = Token { strategy: Strategy::Auto, aspect_ratio: true, ..Token::SDP };
/// assert_eq!(by_hand, token!(asdpa));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token {
    /// How it scales.
    pub strategy: Strategy,
    /// The side of the window that drives it.
    pub qualifier: Qualifier,
    /// Another side for one orientation.
    pub inverter: Inverter,
    /// Layout or text.
    pub kind: Kind,
    /// The result is in physical pixels.
    pub px: bool,
    /// The factor also follows the aspect ratio (flag `a`).
    pub aspect_ratio: bool,
    /// The factor is 1 while the app shares the screen (flag `i`).
    pub ignore_multi_window: bool,
}

/// A name that is not in the family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenError;

impl fmt::Display for TokenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not an AppDimens name; expected <strategy><s|h|w><dp|sp|em>[Px][a|i|ia][Ph|Lh|Pw|Lw]")
    }
}

impl core::error::Error for TokenError {}

const fn starts(text: &[u8], at: usize, with: &str) -> bool {
    let with = with.as_bytes();
    if text.len() < at + with.len() {
        return false;
    }
    let mut i = 0;
    while i < with.len() {
        if text[at + i] != with[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn inverter(axis: Qualifier, text: &[u8], at: usize) -> Option<Inverter> {
    let landscape = starts(text, at, "L");
    if !landscape && !starts(text, at, "P") {
        return None;
    }
    let height = starts(text, at + 1, "h");
    if !height && !starts(text, at + 1, "w") {
        return None;
    }
    match (axis, landscape, height) {
        (Qualifier::SmallWidth, true, true) => Some(Inverter::SwToLh),
        (Qualifier::SmallWidth, true, false) => Some(Inverter::SwToLw),
        (Qualifier::SmallWidth, false, true) => Some(Inverter::SwToPh),
        (Qualifier::SmallWidth, false, false) => Some(Inverter::SwToPw),
        (Qualifier::Height, true, false) => Some(Inverter::PhToLw),
        (Qualifier::Height, false, false) => Some(Inverter::LhToPw),
        (Qualifier::Width, true, true) => Some(Inverter::PwToLh),
        (Qualifier::Width, false, true) => Some(Inverter::LwToPh),
        _ => None,
    }
}

impl Token {
    /// `sdp`: layout, scaled by the smallest side.
    pub const SDP: Token = Token {
        strategy: Strategy::Scaled,
        qualifier: Qualifier::SmallWidth,
        inverter: Inverter::Default,
        kind: Kind::Dp,
        px: false,
        aspect_ratio: false,
        ignore_multi_window: false,
    };

    /// Reads a name. The flags may come before or after the inverter, and `Px` after the kind or at the end, as in the
    /// other libraries of the family.
    pub const fn parse(name: &str) -> Result<Token, TokenError> {
        let text = name.as_bytes();
        let mut n = 0;
        while n < Strategy::ALL.len() {
            let strategy = Strategy::ALL[n];
            n += 1;
            let mut at = strategy.prefix().len();
            if !starts(text, 0, strategy.prefix()) || at >= text.len() {
                continue;
            }
            let qualifier = match text[at] {
                b's' => Qualifier::SmallWidth,
                b'h' => Qualifier::Height,
                b'w' => Qualifier::Width,
                _ => continue,
            };
            at += 1;
            let kind = if starts(text, at, "dp") {
                Kind::Dp
            } else if starts(text, at, "sp") {
                Kind::Sp
            } else if starts(text, at, "em") {
                Kind::Em
            } else {
                continue;
            };
            at += 2;
            let mut token = Token { strategy, qualifier, kind, ..Token::SDP };
            if starts(text, at, "Px") {
                token.px = true;
                at += 2;
            }
            let mut turn = 0;
            while turn < 2 {
                if !token.aspect_ratio && !token.ignore_multi_window {
                    if starts(text, at, "i") {
                        token.ignore_multi_window = true;
                        at += 1;
                    }
                    if starts(text, at, "a") {
                        token.aspect_ratio = true;
                        at += 1;
                    }
                }
                if turn == 0 {
                    if let Some(found) = inverter(qualifier, text, at) {
                        token.inverter = found;
                        at += 2;
                    }
                }
                turn += 1;
            }
            if !token.px && starts(text, at, "Px") {
                token.px = true;
                at += 2;
            }
            // Only one strategy can match up to the kind, so there is nothing else to try.
            return if at == text.len() { Ok(token) } else { Err(TokenError) };
        }
        Err(TokenError)
    }

    #[doc(hidden)]
    pub const fn checked(name: &str) -> Token {
        match Token::parse(name) {
            Ok(token) => token,
            Err(_) => panic!("not an AppDimens name"),
        }
    }
}

impl FromStr for Token {
    type Err = TokenError;

    fn from_str(name: &str) -> Result<Token, TokenError> {
        Token::parse(name)
    }
}

impl fmt::Display for Token {
    /// The name in the spelling of the reference, such as `sdpPhia`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.strategy.prefix())?;
        f.write_str(match self.qualifier {
            Qualifier::SmallWidth => "s",
            Qualifier::Height => "h",
            Qualifier::Width => "w",
        })?;
        f.write_str(match self.kind {
            Kind::Dp => "dp",
            Kind::Sp => "sp",
            Kind::Em => "em",
        })?;
        if self.px {
            f.write_str("Px")?;
        }
        // An inverter that belongs to another axis does nothing, so it has no name.
        f.write_str(match (self.qualifier, self.inverter) {
            (Qualifier::SmallWidth, Inverter::SwToLh) | (Qualifier::Width, Inverter::PwToLh) => "Lh",
            (Qualifier::SmallWidth, Inverter::SwToLw) | (Qualifier::Height, Inverter::PhToLw) => "Lw",
            (Qualifier::SmallWidth, Inverter::SwToPh) | (Qualifier::Width, Inverter::LwToPh) => "Ph",
            (Qualifier::SmallWidth, Inverter::SwToPw) | (Qualifier::Height, Inverter::LhToPw) => "Pw",
            _ => "",
        })?;
        if self.ignore_multi_window {
            f.write_str("i")?;
        }
        if self.aspect_ratio {
            f.write_str("a")?;
        }
        Ok(())
    }
}

/// A [`Token`] from a short name, checked while compiling.
///
/// ```
/// use appdimens::{token, Dimens, Metrics};
///
/// let d = Dimens::new(Metrics::new(411.0, 914.0));
/// assert_eq!(d.resolve(16.0, token!(sdp)), d.sdp(16.0));
/// ```
///
/// A name outside the family does not compile:
///
/// ```compile_fail
/// appdimens::token!(sdpXy);
/// ```
#[macro_export]
macro_rules! token {
    ($name:ident) => {{
        const TOKEN: $crate::Token = $crate::Token::checked(::core::stringify!($name));
        TOKEN
    }};
}
