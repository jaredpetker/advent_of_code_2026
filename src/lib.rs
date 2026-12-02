/// Load a file next to the day binary. The path is relative to the caller,
/// so `include_file!("input")` reads `src/bin/day_N/input`.
#[macro_export]
macro_rules! include_file {
    ($file:literal) => {
        include_str!($file)
    };
}

#[macro_export]
macro_rules! include_input {
    () => {
        {
            let sample = std::env::args().any(|arg| arg == "--sample");
            let input = if sample {
                include_file!("sample")
            } else {
                include_file!("input")
            };

            if input.trim().is_empty() {
                let name = if sample { "sample" } else { "input" };
                println!("{name} is empty — paste the puzzle text, then re-run.");
                return;
            }
            input
        }
    }
}


/// Integer grid coordinate. `y` grows downward, matching map rows.
#[derive(Hash, Eq, PartialEq, Copy, Clone, Debug, Default, Ord, PartialOrd)]
pub struct Vec2i {
    pub x: i64,
    pub y: i64,
}

impl Vec2i {
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub const fn up() -> Self {
        Self { x: 0, y: -1 }
    }

    pub const fn down() -> Self {
        Self { x: 0, y: 1 }
    }

    pub const fn left() -> Self {
        Self { x: -1, y: 0 }
    }

    pub const fn right() -> Self {
        Self { x: 1, y: 0 }
    }

    pub const fn cardinals() -> [Self; 4] {
        [Self::up(), Self::right(), Self::down(), Self::left()]
    }

    pub const fn all_dirs() -> [Self; 8] {
        [
            Self::new(0, -1),
            Self::new(1, -1),
            Self::new(1, 0),
            Self::new(1, 1),
            Self::new(0, 1),
            Self::new(-1, 1),
            Self::new(-1, 0),
            Self::new(-1, -1),
        ]
    }

    pub const fn rotate_left(self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }

    pub const fn rotate_right(self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn neighbors4(self) -> [Self; 4] {
        Self::cardinals().map(|dir| self + dir)
    }

    pub fn neighbors8(self) -> [Self; 8] {
        Self::all_dirs().map(|dir| self + dir)
    }

    pub fn manhattan(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn chebyshev(self, other: Self) -> i64 {
        (self.x - other.x).abs().max((self.y - other.y).abs())
    }

    pub fn in_bounds(self, width: i64, height: i64) -> bool {
        self.x >= 0 && self.y >= 0 && self.x < width && self.y < height
    }

    pub fn add(&self, other: &Self) -> Self {
        *self + *other
    }

    pub fn prod_vec(&self, other: &Self) -> Self {
        *self * *other
    }
}

impl From<(i64, i64)> for Vec2i {
    fn from((x, y): (i64, i64)) -> Self {
        Self { x, y }
    }
}

impl From<(&str, &str)> for Vec2i {
    fn from((x, y): (&str, &str)) -> Self {
        Self {
            x: x.trim().parse().expect("expected a number"),
            y: y.trim().parse().expect("expected a number"),
        }
    }
}

impl std::ops::Add for Vec2i {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::AddAssign for Vec2i {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl std::ops::Sub for Vec2i {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::SubAssign for Vec2i {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl std::ops::Mul<i64> for Vec2i {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::Mul<Vec2i> for i64 {
    type Output = Vec2i;

    fn mul(self, rhs: Vec2i) -> Vec2i {
        rhs * self
    }
}

impl std::ops::Mul for Vec2i {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl std::ops::MulAssign<i64> for Vec2i {
    fn mul_assign(&mut self, rhs: i64) {
        *self = *self * rhs;
    }
}

impl std::ops::Div<i64> for Vec2i {
    type Output = Self;

    fn div(self, rhs: i64) -> Self {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl std::ops::DivAssign<i64> for Vec2i {
    fn div_assign(&mut self, rhs: i64) {
        *self = *self / rhs;
    }
}

impl std::ops::Neg for Vec2i {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
pub struct Vec2f {
    pub x: f64,
    pub y: f64,
}

impl Vec2f {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y
    }

    pub fn cross(self, other: Self) -> f64 {
        self.x * other.y - self.y * other.x
    }

    pub fn magnitude(self) -> f64 {
        self.dot(self).sqrt()
    }
}

impl From<Vec2i> for Vec2f {
    fn from(value: Vec2i) -> Self {
        Self {
            x: value.x as f64,
            y: value.y as f64,
        }
    }
}

impl std::ops::Add for Vec2f {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Vec2f {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Mul<f64> for Vec2f {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

#[derive(Hash, Eq, PartialEq, Copy, Clone, Debug, Default, Ord, PartialOrd)]
pub struct Vec3i {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl Vec3i {
    pub const fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }

    pub fn manhattan(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
    }

    pub fn distance(self, other: Self) -> i64 {
        let dx = (other.x - self.x) as i128;
        let dy = (other.y - self.y) as i128;
        let dz = (other.z - self.z) as i128;
        (dx * dx + dy * dy + dz * dz).isqrt() as i64
    }
}

impl From<&str> for Vec3i {
    fn from(s: &str) -> Self {
        let mut parts = s.splitn(3, ',');
        let parse = |token: Option<&str>| -> i64 {
            token
                .expect("expected x,y,z")
                .trim()
                .parse()
                .expect("expected a number")
        };
        Self {
            x: parse(parts.next()),
            y: parse(parts.next()),
            z: parse(parts.next()),
        }
    }
}

impl std::ops::Add for Vec3i {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl std::ops::Sub for Vec3i {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl std::ops::Mul<i64> for Vec3i {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl std::ops::Neg for Vec3i {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

/// Rectangular character map. Construct with [`Grid::parse`] or `str::parse`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    cells: Vec<T>,
}

impl Grid<char> {
    pub fn parse(input: &str) -> Self {
        input.parse().expect("grid is not rectangular")
    }
}

impl std::str::FromStr for Grid<char> {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let rows: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let height = rows.len();
        let width = rows.first().map(Vec::len).unwrap_or(0);
        if rows.iter().any(|row| row.len() != width) {
            return Err("grid is not rectangular");
        }
        let cells = rows.into_iter().flatten().collect();
        Ok(Self {
            width,
            height,
            cells,
        })
    }
}

impl<T> Grid<T> {
    pub fn get(&self, pos: Vec2i) -> Option<&T> {
        let offset = self.offset(pos)?;
        self.cells.get(offset)
    }

    pub fn get_mut(&mut self, pos: Vec2i) -> Option<&mut T> {
        let offset = self.offset(pos)?;
        self.cells.get_mut(offset)
    }

    pub fn row(&self, y: usize) -> Option<&[T]> {
        if y >= self.height || self.width == 0 {
            return None;
        }
        let start = y * self.width;
        Some(&self.cells[start..start + self.width])
    }

    pub fn positions(&self) -> impl Iterator<Item = Vec2i> {
        let width = self.width as i64;
        let height = self.height as i64;
        (0..height).flat_map(move |y| (0..width).map(move |x| Vec2i::new(x, y)))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Vec2i, &T)> {
        let width = self.width;
        self.cells.iter().enumerate().map(move |(index, cell)| {
            let x = (index % width.max(1)) as i64;
            let y = (index / width.max(1)) as i64;
            (Vec2i::new(x, y), cell)
        })
    }

    fn offset(&self, pos: Vec2i) -> Option<usize> {
        if pos.x < 0 || pos.y < 0 {
            return None;
        }
        let x = pos.x as usize;
        let y = pos.y as usize;
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y * self.width + x)
    }
}

impl Grid<char> {
    pub fn find(&self, target: char) -> Option<Vec2i> {
        if self.width == 0 {
            return None;
        }
        self.cells
            .iter()
            .position(|cell| *cell == target)
            .map(|index| Vec2i::new((index % self.width) as i64, (index / self.width) as i64))
    }
}

impl<T> std::ops::Index<Vec2i> for Grid<T> {
    type Output = T;

    fn index(&self, pos: Vec2i) -> &T {
        self.get(pos)
            .unwrap_or_else(|| panic!("position {pos:?} is outside the grid"))
    }
}

impl<T> std::ops::IndexMut<Vec2i> for Grid<T> {
    fn index_mut(&mut self, pos: Vec2i) -> &mut T {
        let Some(offset) = self.offset(pos) else {
            panic!("position {pos:?} is outside the grid");
        };
        &mut self.cells[offset]
    }
}

impl std::fmt::Display for Grid<char> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            let row = self.row(y).expect("row in range");
            for ch in row {
                write!(f, "{ch}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

