use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// An exact fraction on `i128`. The fraction is always reduced, and the denominator is
/// always positive, so two equal values have the same fields.
///
/// The operators panic on overflow and on division by zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rational {
    num: i128,
    den: i128,
}

impl Rational {
    pub const ZERO: Rational = Rational { num: 0, den: 1 };

    pub fn new(num: i128, den: i128) -> Rational {
        assert!(den != 0, "rational with denominator 0");
        let g = gcd(num.abs(), den.abs());
        let sign = den.signum();
        Rational {
            num: sign * num / g,
            den: sign * den / g,
        }
    }

    pub fn is_zero(self) -> bool {
        self.num == 0
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn checked(value: Option<i128>) -> i128 {
    value.expect("rational overflow")
}

impl From<i64> for Rational {
    fn from(n: i64) -> Rational {
        Rational {
            num: n.into(),
            den: 1,
        }
    }
}

impl Add for Rational {
    type Output = Rational;
    fn add(self, o: Rational) -> Rational {
        if self.den == 1 && o.den == 1 {
            return Rational {
                num: checked(self.num.checked_add(o.num)),
                den: 1,
            };
        }
        let a = checked(self.num.checked_mul(o.den));
        let b = checked(o.num.checked_mul(self.den));
        Rational::new(
            checked(a.checked_add(b)),
            checked(self.den.checked_mul(o.den)),
        )
    }
}

impl Neg for Rational {
    type Output = Rational;
    fn neg(self) -> Rational {
        Rational {
            num: checked(self.num.checked_neg()),
            den: self.den,
        }
    }
}

impl Sub for Rational {
    type Output = Rational;
    fn sub(self, o: Rational) -> Rational {
        self + -o
    }
}

impl Mul for Rational {
    type Output = Rational;
    fn mul(self, o: Rational) -> Rational {
        // Both inputs are reduced. After the cross reduction, the product is reduced
        // too, and its denominator is positive.
        let g1 = gcd(self.num.abs(), o.den);
        let g2 = gcd(o.num.abs(), self.den);
        Rational {
            num: checked((self.num / g1).checked_mul(o.num / g2)),
            den: checked((self.den / g2).checked_mul(o.den / g1)),
        }
    }
}

impl Div for Rational {
    type Output = Rational;
    fn div(self, o: Rational) -> Rational {
        assert!(!o.is_zero(), "rational division by zero");
        // The reciprocal of a reduced fraction is reduced; only the sign moves.
        let sign = o.num.signum();
        self * Rational {
            num: sign * o.den,
            den: sign * o.num,
        }
    }
}

impl fmt::Display for Rational {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.den == 1 {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(num: i128, den: i128) -> Rational {
        Rational::new(num, den)
    }

    #[test]
    fn new_reduces_and_makes_the_denominator_positive() {
        assert_eq!(r(6, -4), Rational { num: -3, den: 2 });
        assert_eq!(r(0, -5), Rational::ZERO);
    }

    #[test]
    fn arithmetic() {
        assert_eq!(r(1, 2) + r(1, 3), r(5, 6));
        assert_eq!(Rational::from(2) + Rational::from(-5), Rational::from(-3));
        assert_eq!(r(1, 2) - r(1, 3), r(1, 6));
        assert_eq!(r(2, 3) * r(3, 4), r(1, 2));
        assert_eq!(r(1, 2) / r(1, 4), Rational::from(2));
        assert_eq!(r(1, 2) / r(-3, 4), r(-2, 3));
        assert_eq!(-r(1, 2), r(-1, 2));
    }

    #[test]
    fn display() {
        assert_eq!(r(4, 2).to_string(), "2");
        assert_eq!(r(-1, 3).to_string(), "-1/3");
    }

    #[test]
    #[should_panic(expected = "division by zero")]
    fn division_by_zero_panics() {
        let _ = Rational::from(1) / Rational::ZERO;
    }
}
