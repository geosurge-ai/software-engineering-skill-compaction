//! Evaluate a bounded Boolean rule on all 32 rows at once.
//! The accepted value is the table, with no executable text or ambient effects.
use std::fmt;

pub const MAX_BYTES: usize = 192;
const MAX_DEPTH: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Difference {
    pub flags: [bool; 5],
    pub expected: bool,
    pub actual: bool,
}

impl Table {
    /// Row a + 2b + 4c + 8d + 16e occupies the corresponding bit.
    pub const fn from_mask(mask: u32) -> Self {
        Self(mask)
    }
    pub const fn mask(self) -> u32 {
        self.0
    }

    pub fn from_oracle(mut oracle: impl FnMut([bool; 5]) -> bool) -> Self {
        let mut mask = 0;
        for row in 0..32 {
            if oracle(flags(row)) {
                mask |= 1 << row;
            }
        }
        Self(mask)
    }

    pub fn rule(input: &str) -> Result<Self, Invalid> {
        if input.len() > MAX_BYTES {
            return Err(Invalid::Length {
                observed: input.len(),
            });
        }
        let mut parser = Reader {
            bytes: input.as_bytes(),
            offset: 0,
        };
        let mask = parser.disjunction(0)?;
        if parser.peek().is_some() {
            return Err(Invalid::Trailing {
                offset: parser.offset,
            });
        }
        Ok(Self(mask))
    }

    /// The reference is on the left. Include every difference in row order.
    pub fn differences(self, other: Self) -> impl Iterator<Item = Difference> {
        (0..32).filter_map(move |row| {
            let bit = 1 << row;
            ((self.0 ^ other.0) & bit != 0).then(|| Difference {
                flags: flags(row),
                expected: self.0 & bit != 0,
                actual: other.0 & bit != 0,
            })
        })
    }
}

fn flags(row: u32) -> [bool; 5] {
    [1, 2, 4, 8, 16].map(|bit| row & bit != 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Invalid {
    Length { observed: usize },
    Nesting { offset: usize },
    Operand { offset: usize },
    Close { offset: usize },
    Trailing { offset: usize },
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "No rule accepted. ")?;
        match self {
            Self::Length { observed } => write!(
                f,
                "Keep the input within {MAX_BYTES} bytes to bound parsing work. Received {observed}."
            ),
            Self::Nesting { offset } => write!(
                f,
                "At byte {offset} the nesting exceeded {MAX_DEPTH}. Simplify negations or parentheses."
            ),
            Self::Operand { offset } => write!(
                f,
                "At byte {offset} supply a flag a through e, 0, 1, a negation or a parenthesised rule."
            ),
            Self::Close { offset } => write!(
                f,
                "Close the expression at byte {offset} with a right parenthesis."
            ),
            Self::Trailing { offset } => write!(
                f,
                "Unexpected suffix at byte {offset}. Provide one complete expression."
            ),
        }
    }
}

impl std::error::Error for Invalid {}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self
            .bytes
            .get(self.offset)
            .is_some_and(u8::is_ascii_whitespace)
        {
            self.offset += 1;
        }
        self.bytes.get(self.offset).copied()
    }
    fn take(&mut self, ch: u8) -> bool {
        if self.peek() == Some(ch) {
            self.offset += 1;
            true
        } else {
            false
        }
    }
    fn disjunction(&mut self, depth: usize) -> Result<u32, Invalid> {
        let mut output = self.conjunction(depth)?;
        while self.take(b'|') {
            output |= self.conjunction(depth)?;
        }
        Ok(output)
    }
    fn conjunction(&mut self, depth: usize) -> Result<u32, Invalid> {
        let mut output = self.atom(depth)?;
        while self.take(b'&') {
            output &= self.atom(depth)?;
        }
        Ok(output)
    }
    fn atom(&mut self, depth: usize) -> Result<u32, Invalid> {
        if depth > MAX_DEPTH {
            return Err(Invalid::Nesting {
                offset: self.offset,
            });
        }
        if self.take(b'!') {
            return Ok(!self.atom(depth + 1)?);
        }
        if self.take(b'(') {
            let contents = self.disjunction(depth + 1)?;
            if !self.take(b')') {
                return Err(Invalid::Close {
                    offset: self.offset,
                });
            }
            return Ok(contents);
        }
        let value = match self.peek() {
            Some(b'a') => 0xaaaa_aaaa,
            Some(b'b') => 0xcccc_cccc,
            Some(b'c') => 0xf0f0_f0f0,
            Some(b'd') => 0xff00_ff00,
            Some(b'e') => 0xffff_0000,
            Some(b'0') => 0,
            Some(b'1') => u32::MAX,
            _ => {
                return Err(Invalid::Operand {
                    offset: self.offset,
                });
            }
        };
        self.offset += 1;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_column_matches_an_independent_oracle() {
        for (i, s) in ["a", "b", "c", "d", "e"].into_iter().enumerate() {
            let col = Table::rule(s).unwrap();
            assert_eq!(col, Table::from_oracle(|f| f[i]));
            assert_eq!(Table::from_mask(col.mask()), col);
            assert_eq!(col.mask().count_ones(), 16);
        }
    }
    #[test]
    fn precedence_negation_and_equivalent_forms() {
        let expected = Table::from_oracle(|[a, b, c, d, e]| a || (b && !c && (d || e)));
        for source in [
            "a|b&!c&(d|e)",
            "a | !c & b & d | b & e & !c",
            "!!a | (b & !c & !(!d & !e))",
        ] {
            assert_eq!(Table::rule(source).unwrap(), expected);
        }
        assert_eq!(Table::rule("1").unwrap(), Table::rule("!(1&0)").unwrap());
    }
    #[test]
    fn a_single_mistake_exposes_the_exact_counterexample() {
        let diff = Table::rule("a&b&!c&d&!e")
            .unwrap()
            .differences(Table::from_mask(0))
            .collect::<Vec<_>>();
        assert_eq!(
            diff,
            [Difference {
                flags: [true, true, false, true, false],
                expected: true,
                actual: false
            }]
        );
    }
    #[test]
    fn fail_closed_even_when_a_short_circuit_would_hide_a_bad_operand() {
        for source in [
            "",
            "()",
            "1 | other",
            "0 &",
            "a&&b",
            "ab",
            "c;run",
            "a & b)",
            "!(a | b",
            "A",
            "␀",
            "a\u{0}",
        ] {
            let error = Table::rule(source).unwrap_err();
            assert!(error.to_string().contains("No rule accepted"));
        }
        assert_eq!(Table::rule("1|x"), Err(Invalid::Operand { offset: 2 }));
        assert_eq!(Table::rule("(b"), Err(Invalid::Close { offset: 2 }));
        assert_eq!(Table::rule("a|b c"), Err(Invalid::Trailing { offset: 4 }));
    }
    #[test]
    fn length_and_depth_are_independent_limits() {
        assert_eq!(
            Table::rule(&format!("a{}", " ".repeat(MAX_BYTES - 1))),
            Table::rule("a")
        );
        assert_eq!(
            Table::rule(&"!".repeat(MAX_BYTES + 1)),
            Err(Invalid::Length {
                observed: MAX_BYTES + 1
            })
        );
        assert!(Table::rule(&format!("{}a", "!".repeat(MAX_DEPTH))).is_ok());
        assert_eq!(
            Table::rule(&format!("{}a", "!".repeat(MAX_DEPTH + 1))),
            Err(Invalid::Nesting {
                offset: MAX_DEPTH + 1
            })
        );
    }
}
