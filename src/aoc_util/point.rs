//! # Point utility
//!
//! Provides a struct and some useful functions for managing a 2D point in x-y plane.
//!
//! Similar functionality is provided for a 3D point in x-y-z plane.
use crate::aoc_util::error::AocError;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};
use std::str::FromStr;

/// Struct for representing a point in 2D space
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    /// One step in the negative x direction.
    pub const LEFT: Point = Point::new(-1, 0);
    /// One step in the positive x direction.
    pub const RIGHT: Point = Point::new(1, 0);
    /// One step in the negative y direction.
    pub const UP: Point = Point::new(0, -1);
    /// One step in the positive y direction.
    pub const DOWN: Point = Point::new(0, 1);
    /// The zero point, `(0, 0)`.
    pub const ORIGIN: Point = Point::new(0, 0);
    /// One step diagonally right and down, `(1, 1)`.
    pub const DIAG_R_D: Point = Point::new(1, 1);
    /// One step diagonally left and down, `(-1, 1)`.
    pub const DIAG_L_D: Point = Point::new(-1, 1);
    /// One step diagonally left and up, `(-1, -1)`.
    pub const DIAG_L_U: Point = Point::new(-1, -1);
    /// One step diagonally right and up, `(1, -1)`.
    pub const DIAG_R_U: Point = Point::new(1, -1);

    /// The four orthogonal neighbours, ordered clockwise starting at [`RIGHT`](Self::RIGHT).
    pub const NEIGHBORS_STRAIGHT: [Point; 4] = [Self::RIGHT, Self::DOWN, Self::LEFT, Self::UP];

    /// All eight neighbours, ordered clockwise starting at [`RIGHT`](Self::RIGHT).
    pub const NEIGHBORS_ALL: [Point; 8] = [
        Self::RIGHT,
        Self::DIAG_R_D,
        Self::DOWN,
        Self::DIAG_L_D,
        Self::LEFT,
        Self::DIAG_L_U,
        Self::UP,
        Self::DIAG_R_U,
    ];

    /// Creates a new point.
    #[inline]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Rotates a point 90 degrees to the left. It is assumed that positive x goes to the right,
    /// and positive y goes down. For example:
    /// ```
    /// # use advent_of_code_rust::aoc_util::point::Point;
    /// let p = Point::new(2, -3);
    /// assert_eq!(p.rotate_left(), Point::new(-3, -2));
    /// ```
    #[inline]
    pub fn rotate_left(&self) -> Self {
        Point::new(self.y, -self.x)
    }

    /// Rotates a point 90 degrees to the right. It is assumed that positive x goes to the right,
    /// and positive y goes down. For example:
    /// ```
    /// # use advent_of_code_rust::aoc_util::point::Point;
    /// let p = Point::new(2, -3);
    /// assert_eq!(p.rotate_right(), Point::new(3, 2));
    /// ```
    #[inline]
    pub fn rotate_right(&self) -> Self {
        Point::new(-self.y, self.x)
    }

    /// Calculates the manhattan distance between two points. For example:
    /// ```
    /// # use advent_of_code_rust::aoc_util::point::Point;
    /// let p1 = Point::new(2, -3);
    /// let p2 = Point::new(5, 1);
    /// assert_eq!(p1.manhattan(&p2), 7);
    /// ```
    #[inline]
    pub fn manhattan(&self, other: &Self) -> usize {
        self.x.abs_diff(other.x) as usize + self.y.abs_diff(other.y) as usize
    }

    /// Calculates 2D cross product (z-component); summing over consecutive polygon vertices gives
    /// twice the summed area (shoelace).
    /// ```
    /// # use advent_of_code_rust::aoc_util::point::Point;
    /// let p1 = Point::new(2, -3);
    /// let p2 = Point::new(5, 1);
    /// assert_eq!(p1.cross(&p2), 17);
    /// ```
    #[inline]
    pub fn cross(&self, other: &Self) -> i64 {
        (self.x as i64 * other.y as i64) - (self.y as i64 * other.x as i64)
    }
}

/// Formats the point as `x,y`.
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl FromStr for Point {
    type Err = AocError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, AocError> {
        if let Some((x, y)) = s.split_once(',') {
            Ok(Self {
                x: x.trim().parse()?,
                y: y.trim().parse()?,
            })
        } else {
            Err(AocError::Invalid(format!("Can't parse to point: {s}")))
        }
    }
}

impl Add for Point {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for Point {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl Sub for Point {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Point {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Mul<i32> for Point {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: i32) -> Self {
        Point::new(self.x * rhs, self.y * rhs)
    }
}

impl Hash for Point {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.x);
        state.write_i32(self.y);
    }
}

pub const ORIGIN_3D: Point3D = Point3D::new(0, 0, 0);

/// Struct for representing a point in 3D space
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Point3D {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl Point3D {
    /// Creates a new point.
    #[inline]
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Calculates the 3D manhattan distance between two points. For example:
    /// ```
    /// # use advent_of_code_rust::aoc_util::point::Point3D;
    /// let p1 = Point3D::new(2, -3, 1);
    /// let p2 = Point3D::new(5, 1, -2);
    /// assert_eq!(p1.manhattan(&p2), 10);
    /// ```
    #[inline]
    pub fn manhattan(&self, other: &Point3D) -> usize {
        (self.x - other.x).unsigned_abs() as usize
            + (self.y - other.y).unsigned_abs() as usize
            + (self.z - other.z).unsigned_abs() as usize
    }
}

/// Formats the point as `x,y,z`.
impl fmt::Display for Point3D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{},{}", self.x, self.y, self.z)
    }
}

impl FromStr for Point3D {
    type Err = AocError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split([',']).collect::<Vec<_>>().as_slice() {
            [x, y, z] => Ok(Self {
                x: x.trim().parse()?,
                y: y.trim().parse()?,
                z: z.trim().parse()?,
            }),
            _ => Err(AocError::Invalid(format!("Can't parse to point3D: {s}"))),
        }
    }
}

impl Add for Point3D {
    type Output = Self;

    #[inline]
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl AddAssign for Point3D {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
        self.z += other.z;
    }
}

impl Sub for Point3D {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Point3D {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Mul<i32> for Point3D {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: i32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl Hash for Point3D {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.x);
        state.write_i32(self.y);
        state.write_i32(self.z);
    }
}
