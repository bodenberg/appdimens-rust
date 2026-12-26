use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

use super::{CustomError, Result};
use crate::{math, Device, Metrics};

/// Nested parentheses, signs and `?:` allowed in a formula, so that a hostile text cannot exhaust the stack.
const MAX_DEPTH: usize = 200;
/// Values waiting at the same time during the evaluation.
const MAX_STACK: usize = 256;
const SMALL_STACK: usize = 16;

/// A text formula such as `base * pow(sw / 360, 0.8)`, already parsed.
///
/// The [guide](https://github.com/bodenberg/appdimens-rust/blob/main/docs/CUSTOM.md#text-formulas) lists the names and
/// functions. A formula has no loops, no assignments and no access to the program, so one that came from the network
/// is safe to run.
#[derive(Clone)]
pub struct Formula {
    source: String,
    ops: Vec<Op>,
    stack: usize,
    class: Class,
    reads_value: bool,
}

/// How the result depends on `base`.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Class {
    /// Not at all: it is the same for the whole window.
    Constant,
    /// It is `base` times something that is the same for the whole window.
    Proportional,
    Other,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Op {
    Number(f32),
    Read(Name),
    Negate,
    Not,
    Binary(Binary),
    Call1(Function1),
    Clamp,
    Lerp,
    Step,
    SmoothStep,
    /// Goes on from this position when the value taken from the stack is 0.
    JumpIfZero(usize),
    Jump(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Binary {
    Or,
    And,
    Equal,
    NotEqual,
    LessEqual,
    GreaterEqual,
    Less,
    Greater,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Power,
    Min,
    Max,
}

/// Longer operators first, because `<` also begins `<=`.
const OPERATORS: [(&str, u8, Binary); 13] = [
    ("||", 1, Binary::Or),
    ("&&", 2, Binary::And),
    ("==", COMPARISON, Binary::Equal),
    ("!=", COMPARISON, Binary::NotEqual),
    ("<=", COMPARISON, Binary::LessEqual),
    (">=", COMPARISON, Binary::GreaterEqual),
    ("<", COMPARISON, Binary::Less),
    (">", COMPARISON, Binary::Greater),
    ("+", 4, Binary::Add),
    ("-", 4, Binary::Subtract),
    ("*", 5, Binary::Multiply),
    ("/", 5, Binary::Divide),
    ("%", 5, Binary::Remainder),
];
const COMPARISON: u8 = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Function1 {
    Sqrt,
    Exp,
    Abs,
    Ln,
    Log10,
    Log2,
    Sign,
    Floor,
    Ceil,
    Round,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Name {
    SmallestWidth,
    Width,
    Height,
    ShortSide,
    LongSide,
    Diagonal,
    Perimeter,
    AspectRatio,
    Density,
    FontScale,
    Landscape,
    Portrait,
    MultiWindow,
    Device(Device),
    Ratio,
    Axis,
    Reference,
    ReferenceWidth,
    ReferenceHeight,
    Base,
    Scaled,
    Factor,
}

fn constant_or_name(text: &str) -> Option<Op> {
    use core::f32::consts::{E, PI};
    let name = match text {
        "pi" => return Some(Op::Number(PI)),
        "e" => return Some(Op::Number(E)),
        "true" => return Some(Op::Number(1.0)),
        "false" => return Some(Op::Number(0.0)),
        "sw" => Name::SmallestWidth,
        "width" => Name::Width,
        "height" => Name::Height,
        "shortSide" => Name::ShortSide,
        "longSide" => Name::LongSide,
        "diagonal" => Name::Diagonal,
        "perimeter" => Name::Perimeter,
        "aspectRatio" => Name::AspectRatio,
        "density" => Name::Density,
        "fontScale" => Name::FontScale,
        "landscape" => Name::Landscape,
        "portrait" => Name::Portrait,
        "multiWindow" => Name::MultiWindow,
        "ratio" => Name::Ratio,
        "axis" => Name::Axis,
        "ref" => Name::Reference,
        "refWidth" => Name::ReferenceWidth,
        "refHeight" => Name::ReferenceHeight,
        "base" => Name::Base,
        "scaled" => Name::Scaled,
        "factor" => Name::Factor,
        _ => Name::Device(Device::ALL.into_iter().find(|d| d.name() == text)?),
    };
    Some(Op::Read(name))
}

/// What the names of a formula mean in one window and for one value.
#[derive(Clone, Copy)]
pub(crate) struct Inputs<'a> {
    pub metrics: &'a Metrics,
    pub axis: f32,
    pub reference_axis: f32,
    pub reference: (f32, f32),
    pub base: f32,
    pub scaled: f32,
    pub factor: f32,
}

impl Inputs<'_> {
    pub fn ratio(&self) -> f32 {
        self.axis / self.reference_axis
    }

    fn read(&self, name: Name) -> f32 {
        let m = self.metrics;
        let flag = |on: bool| on as u8 as f32;
        match name {
            Name::SmallestWidth => m.smallest_width(),
            Name::Width => m.width(),
            Name::Height => m.height(),
            Name::ShortSide => m.short_side(),
            Name::LongSide => m.long_side(),
            Name::Diagonal => m.diagonal(),
            Name::Perimeter => m.perimeter(),
            Name::AspectRatio => m.aspect_ratio(),
            Name::Density => m.density(),
            Name::FontScale => m.font_scale(),
            Name::Landscape => flag(m.is_landscape()),
            Name::Portrait => flag(!m.is_landscape()),
            Name::MultiWindow => flag(m.is_multi_window()),
            Name::Device(d) => flag(m.device() == d),
            Name::Ratio => self.ratio(),
            Name::Axis => self.axis,
            Name::Reference => self.reference_axis,
            Name::ReferenceWidth => self.reference.0,
            Name::ReferenceHeight => self.reference.1,
            Name::Base => self.base,
            Name::Scaled => self.scaled,
            Name::Factor => self.factor,
        }
    }
}

pub(crate) fn pow(x: f32, y: f32) -> f32 {
    math::pow(x as f64, y as f64) as f32
}

pub(crate) fn ln(x: f32) -> f32 {
    math::ln(x as f64) as f32
}

fn floor(x: f32) -> f32 {
    math::floor(x as f64) as f32
}

/// Unlike `f32::min`, a value that is not a number is not hidden.
fn min(a: f32, b: f32) -> f32 {
    if a.is_nan() || a < b {
        a
    } else {
        b
    }
}

fn max(a: f32, b: f32) -> f32 {
    if a.is_nan() || a > b {
        a
    } else {
        b
    }
}

fn binary(op: Binary, a: f32, b: f32) -> f32 {
    let flag = |on: bool| on as u8 as f32;
    match op {
        Binary::Or => flag(a != 0.0 || b != 0.0),
        Binary::And => flag(a != 0.0 && b != 0.0),
        Binary::Equal => flag(a == b),
        Binary::NotEqual => flag(a != b),
        Binary::LessEqual => flag(a <= b),
        Binary::GreaterEqual => flag(a >= b),
        Binary::Less => flag(a < b),
        Binary::Greater => flag(a > b),
        Binary::Add => a + b,
        Binary::Subtract => a - b,
        Binary::Multiply => a * b,
        Binary::Divide => a / b,
        Binary::Remainder => a % b,
        Binary::Power => pow(a, b),
        Binary::Min => min(a, b),
        Binary::Max => max(a, b),
    }
}

fn call1(function: Function1, x: f32) -> f32 {
    match function {
        Function1::Sqrt => math::sqrt(x as f64) as f32,
        Function1::Exp => math::exp(x as f64) as f32,
        Function1::Abs => {
            if x < 0.0 {
                -x
            } else {
                x
            }
        }
        Function1::Ln => ln(x),
        Function1::Log10 => math::log10(x as f64) as f32,
        Function1::Log2 => math::log2(x as f64) as f32,
        Function1::Sign if x > 0.0 => 1.0,
        Function1::Sign if x < 0.0 => -1.0,
        Function1::Sign => x,
        Function1::Floor => floor(x),
        Function1::Ceil => math::ceil(x as f64) as f32,
        Function1::Round => floor(x + 0.5),
    }
}

impl Formula {
    /// Parses a formula. Unknown names, a wrong number of arguments and bad syntax are errors here, never later.
    pub fn parse(source: &str) -> Result<Formula> {
        let mut parser = Parser { source, at: 0, depth: 0, ops: Vec::new(), height: 0, stack: 0 };
        let class = parser.expression()?;
        parser.spaces();
        if parser.at < source.len() {
            return Err(parser.unexpected());
        }
        let reads = |op: &Op| matches!(op, Op::Read(Name::Base | Name::Scaled | Name::Factor));
        let Parser { ops, stack, .. } = parser;
        let reads_value = ops.iter().any(reads);
        Ok(Formula { source: source.to_string(), ops, stack, class, reads_value })
    }

    /// The text it came from.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Whether the text reads `base`, `scaled` or `factor`, which a [curve](super::Curve::Expression) cannot.
    pub fn reads_value(&self) -> bool {
        self.reads_value
    }

    /// The result is `base` times a number that depends only on the window.
    pub(crate) fn is_proportional(&self) -> bool {
        self.class == Class::Proportional
    }

    pub(crate) fn evaluate(&self, inputs: &Inputs<'_>) -> f32 {
        // Most formulas need few places, and clearing a large array would cost more than the formula.
        if self.stack <= SMALL_STACK {
            self.run::<SMALL_STACK>(inputs)
        } else {
            self.run::<MAX_STACK>(inputs)
        }
    }

    fn run<const N: usize>(&self, inputs: &Inputs<'_>) -> f32 {
        let mut stack = [0.0f32; N];
        let mut top = 0; // places in use; the parser made sure that they fit
        let mut next = 0;
        while let Some(&op) = self.ops.get(next) {
            next += 1;
            match op {
                Op::Number(v) => {
                    stack[top] = v;
                    top += 1;
                }
                Op::Read(name) => {
                    stack[top] = inputs.read(name);
                    top += 1;
                }
                Op::Negate => stack[top - 1] = -stack[top - 1],
                Op::Not => stack[top - 1] = (stack[top - 1] == 0.0) as u8 as f32,
                Op::Call1(function) => stack[top - 1] = call1(function, stack[top - 1]),
                Op::Binary(op) => {
                    top -= 1;
                    stack[top - 1] = binary(op, stack[top - 1], stack[top]);
                }
                Op::Step => {
                    top -= 1;
                    stack[top - 1] = if stack[top] < stack[top - 1] { 0.0 } else { 1.0 };
                }
                Op::Clamp | Op::Lerp | Op::SmoothStep => {
                    top -= 2;
                    let (a, b, c) = (stack[top - 1], stack[top], stack[top + 1]);
                    stack[top - 1] = match op {
                        Op::Clamp => max(b, min(c, a)),
                        Op::Lerp => a + (b - a) * c,
                        _ => {
                            let t = max(0.0, min(1.0, (c - a) / (b - a)));
                            t * t * (3.0 - 2.0 * t)
                        }
                    };
                }
                Op::JumpIfZero(target) => {
                    top -= 1;
                    if stack[top] == 0.0 {
                        next = target;
                    }
                }
                Op::Jump(target) => next = target,
            }
        }
        stack[0]
    }
}

impl PartialEq for Formula {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}

impl fmt::Debug for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Formula({:?})", self.source)
    }
}

impl core::str::FromStr for Formula {
    type Err = CustomError;

    fn from_str(source: &str) -> Result<Formula> {
        Formula::parse(source)
    }
}

/// Turns the text into operations for a stack, while following how the result depends on `base`.
struct Parser<'a> {
    source: &'a str,
    /// Always between two characters, because only ASCII is ever consumed.
    at: usize,
    depth: usize,
    ops: Vec<Op>,
    height: usize,
    stack: usize,
}

impl Parser<'_> {
    // Kept out of the recursive callers, whose stack frames it would make larger.
    #[inline(never)]
    fn error(&self, message: &str) -> CustomError {
        CustomError::new(format!("invalid formula at {}: {message}", self.at))
    }

    #[inline(never)]
    fn unexpected(&self) -> CustomError {
        match self.source[self.at..].chars().next() {
            Some(c) => self.error(&format!("unexpected {c:?}")),
            None => self.error("it ends too early"),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.source.as_bytes().get(self.at).copied()
    }

    fn spaces(&mut self) {
        while self.peek().is_some_and(|c| c.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn take(&mut self, text: &str) -> bool {
        self.spaces();
        let found = self.source[self.at..].starts_with(text);
        if found {
            self.at += text.len();
        }
        found
    }

    fn need(&mut self, text: &str) -> Result<()> {
        if self.take(text) {
            Ok(())
        } else {
            Err(self.error(&format!("expected {text:?}")))
        }
    }

    #[inline(never)]
    fn push(&mut self, op: Op) -> Result<()> {
        self.ops.push(op);
        self.height += 1;
        self.stack = self.stack.max(self.height);
        if self.height > MAX_STACK {
            return Err(self.error("too complex"));
        }
        Ok(())
    }

    /// An operation that takes `count` values and leaves one.
    fn combine(&mut self, op: Op, count: usize) {
        self.ops.push(op);
        self.height -= count - 1;
    }

    fn nested(&mut self, read: impl FnOnce(&mut Self) -> Result<Class>) -> Result<Class> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("nested too deeply"));
        }
        let class = read(self)?;
        self.depth -= 1;
        Ok(class)
    }

    fn expression(&mut self) -> Result<Class> {
        self.nested(|p| {
            let test = p.operators(1)?;
            if !p.take("?") {
                return Ok(test);
            }
            let to_no = p.ops.len();
            p.ops.push(Op::JumpIfZero(0));
            p.height -= 1; // it takes the test
            let yes = p.expression()?;
            p.need(":")?;
            let to_end = p.ops.len();
            p.ops.push(Op::Jump(0));
            p.height -= 1; // only one of the two sides runs
            p.ops[to_no] = Op::JumpIfZero(p.ops.len());
            let no = p.expression()?;
            p.ops[to_end] = Op::Jump(p.ops.len());
            Ok(if test == Class::Constant && yes == no { yes } else { Class::Other })
        })
    }

    /// Operators at least as tight as `level`, by precedence climbing.
    fn operators(&mut self, level: u8) -> Result<Class> {
        let mut left = self.unary()?;
        let mut limit = u8::MAX;
        loop {
            self.spaces();
            let rest = &self.source[self.at..];
            let Some(&(text, own, op)) = OPERATORS.iter().find(|(text, ..)| rest.starts_with(text)) else {
                return Ok(left);
            };
            if own < level || own > limit {
                return Ok(left);
            }
            self.at += text.len();
            let right = self.operators(own + 1)?;
            self.combine(Op::Binary(op), 2);
            left = join(op, left, right);
            // Comparisons do not chain: after one, only looser operators may follow.
            limit = if own == COMPARISON { COMPARISON - 1 } else { own };
        }
    }

    fn unary(&mut self) -> Result<Class> {
        self.spaces();
        let sign = self.peek();
        if !matches!(sign, Some(b'-' | b'+' | b'!')) {
            return self.power();
        }
        self.at += 1;
        self.nested(|p| {
            let class = p.unary()?;
            Ok(match sign {
                Some(b'-') => {
                    p.combine(Op::Negate, 1);
                    class
                }
                Some(b'!') => {
                    p.combine(Op::Not, 1);
                    if class == Class::Constant {
                        class
                    } else {
                        Class::Other
                    }
                }
                _ => class,
            })
        })
    }

    fn power(&mut self) -> Result<Class> {
        let base = self.primary()?;
        if !self.take("^") {
            return Ok(base);
        }
        let exponent = self.nested(Self::unary)?;
        self.combine(Op::Binary(Binary::Power), 2);
        Ok(join(Binary::Power, base, exponent))
    }

    fn primary(&mut self) -> Result<Class> {
        self.spaces();
        let start = self.at;
        match self.peek() {
            Some(b'(') => {
                self.at += 1;
                let class = self.expression()?;
                self.need(")")?;
                Ok(class)
            }
            Some(c) if c.is_ascii_digit() || c == b'.' => {
                self.number()?;
                Ok(Class::Constant)
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {
                while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_') {
                    self.at += 1;
                }
                let source = self.source;
                let name = &source[start..self.at];
                if self.take("(") {
                    return self.call(name, start);
                }
                self.name(name, start)
            }
            _ => Err(self.unexpected()),
        }
    }

    #[inline(never)]
    fn name(&mut self, name: &str, start: usize) -> Result<Class> {
        let Some(op) = constant_or_name(name) else {
            self.at = start;
            return Err(self.error(&format!("unknown name {name:?}")));
        };
        self.push(op)?;
        Ok(match op {
            Op::Read(Name::Base) => Class::Proportional,
            // With a limit of the value, `scaled` is not proportional to `base`.
            Op::Read(Name::Scaled) => Class::Other,
            _ => Class::Constant,
        })
    }

    #[inline(never)]
    fn number(&mut self) -> Result<()> {
        let start = self.at;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == b'.') {
            self.at += 1;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            let bytes = self.source.as_bytes();
            let mut end = self.at + 1;
            if matches!(bytes.get(end), Some(b'+' | b'-')) {
                end += 1;
            }
            if bytes.get(end).is_some_and(u8::is_ascii_digit) {
                while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                    end += 1;
                }
                self.at = end;
            }
        }
        match self.source[start..self.at].parse::<f32>() {
            Ok(value) if value.is_finite() => self.push(Op::Number(value)),
            _ => {
                let text = &self.source[start..self.at];
                Err(CustomError::new(format!("invalid formula at {start}: bad number {text:?}")))
            }
        }
    }

    fn call(&mut self, name: &str, start: usize) -> Result<Class> {
        let mut count = 0;
        let mut all_constant = true;
        // `min` and `max` join their arguments as they come, so that any number of them needs two places.
        let many = match name {
            "min" => Some(Binary::Min),
            "max" => Some(Binary::Max),
            _ => None,
        };
        if !self.take(")") {
            loop {
                all_constant &= self.expression()? == Class::Constant;
                count += 1;
                if count > 1 {
                    if let Some(op) = many {
                        self.combine(Op::Binary(op), 2);
                    }
                }
                if !self.take(",") {
                    break;
                }
            }
            self.need(")")?;
        }
        self.finish_call(name, start, count)?;
        Ok(if all_constant { Class::Constant } else { Class::Other })
    }

    /// Adds the operation of a function whose arguments are already there.
    #[inline(never)]
    fn finish_call(&mut self, name: &str, start: usize, count: usize) -> Result<()> {
        let (arguments, op) = match name {
            "min" | "max" => (count.max(1), None),
            "clamp" => (3, Some(Op::Clamp)),
            "lerp" => (3, Some(Op::Lerp)),
            "smoothstep" => (3, Some(Op::SmoothStep)),
            "pow" => (2, Some(Op::Binary(Binary::Power))),
            "step" => (2, Some(Op::Step)),
            _ => {
                let function = match name {
                    "sqrt" => Function1::Sqrt,
                    "exp" => Function1::Exp,
                    "abs" => Function1::Abs,
                    "ln" | "log" => Function1::Ln,
                    "log10" => Function1::Log10,
                    "log2" => Function1::Log2,
                    "sign" => Function1::Sign,
                    "floor" => Function1::Floor,
                    "ceil" => Function1::Ceil,
                    "round" => Function1::Round,
                    _ => {
                        self.at = start;
                        return Err(self.error(&format!("unknown function {name:?}")));
                    }
                };
                (1, Some(Op::Call1(function)))
            }
        };
        if count != arguments {
            self.at = start;
            return Err(self.error(&format!("{name:?} takes {arguments} argument(s), not {count}")));
        }
        if let Some(op) = op {
            self.combine(op, count);
        }
        Ok(())
    }
}

fn join(op: Binary, left: Class, right: Class) -> Class {
    use Class::{Constant, Proportional};
    match (op, left, right) {
        (_, Constant, Constant) => Constant,
        (Binary::Multiply, Constant, Proportional) => Proportional,
        (Binary::Multiply | Binary::Divide, Proportional, Constant) => Proportional,
        (Binary::Add | Binary::Subtract, Proportional, Proportional) => Proportional,
        _ => Class::Other,
    }
}
