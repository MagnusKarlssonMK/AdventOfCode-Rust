//! # Fraction utility
//!
//! A small exact rational number type, always kept in reduced form with a positive denominator.

use std::{
    fmt,
    ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign},
};

/// Exact rational number `num / den`. Always reduced and `den > 0`.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Frac {
    num: i64,
    den: i64,
}

fn gcd(a: i64, b: i64) -> i64 {
    // Note: gcd in math util only works with unsigned integers
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Frac {
    pub const ZERO: Frac = Frac { num: 0, den: 1 };
    pub const ONE: Frac = Frac { num: 1, den: 1 };

    /// Creates a reduced fraction. Panics if `den` is zero.
    pub fn new(num: i64, den: i64) -> Self {
        assert!(den != 0, "fraction with zero denominator");
        let g = gcd(num, den);
        let sign = if den < 0 { -1 } else { 1 };
        Frac {
            num: sign * num / g,
            den: sign * den / g,
        }
    }

    #[inline]
    pub fn is_zero(&self) -> bool {
        self.num == 0
    }

    #[inline]
    pub fn is_integer(&self) -> bool {
        self.den == 1
    }

    /// Returns the value as an integer if the denominator is 1.
    pub fn to_integer(&self) -> Option<i64> {
        self.is_integer().then_some(self.num)
    }
}

impl From<i32> for Frac {
    fn from(n: i32) -> Self {
        Frac {
            num: n as i64,
            den: 1,
        }
    }
}

impl Add for Frac {
    type Output = Frac;
    fn add(self, rhs: Self) -> Self::Output {
        Frac::new(self.num * rhs.den + rhs.num * self.den, self.den * rhs.den)
    }
}

impl Sub for Frac {
    type Output = Frac;
    fn sub(self, rhs: Self) -> Self::Output {
        Frac::new(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
    }
}

impl Mul for Frac {
    type Output = Frac;
    fn mul(self, rhs: Self) -> Self::Output {
        Frac::new(self.num * rhs.num, self.den * rhs.den)
    }
}

impl Div for Frac {
    type Output = Frac;
    fn div(self, rhs: Self) -> Self::Output {
        Frac::new(self.num * rhs.den, self.den * rhs.num)
    }
}

impl Neg for Frac {
    type Output = Frac;
    fn neg(self) -> Self::Output {
        Frac {
            num: -self.num,
            den: self.den,
        }
    }
}

impl AddAssign for Frac {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Frac {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

    #[test]
    fn reduces_and_normalizes_sign() {
        let f = Frac::new(6, -4);
        assert_eq!(f, Frac::new(-3, 2));
        assert_eq!(f.to_string(), "-3/2");
        assert_eq!(Frac::new(0, -5), Frac::ZERO);
    }

    #[test]
    fn arithmetic() {
        let half = Frac::new(1, 2);
        let third = Frac::new(1, 3);
        assert_eq!(half + third, Frac::new(5, 6));
        assert_eq!(half - third, Frac::new(1, 6));
        assert_eq!(half * third, Frac::new(1, 6));
        assert_eq!(half / third, Frac::new(3, 2));
        assert_eq!(-half, Frac::new(-1, 2));
        assert_eq!((half + half).to_integer(), Some(1));
        assert_eq!(half.to_integer(), None);
    }
}
