use std::{
    mem,
    ops::{Index, IndexMut},
    str::FromStr,
};

use crate::Vec2;

#[derive(Clone)]
pub struct Grid<T> {
    data: Vec<T>,
    cols: usize,
}

impl<T> std::fmt::Debug for Grid<T>
where
    T: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows() {
            for cell in row {
                write!(f, "{:20?} ", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl<T> std::fmt::Display for Grid<T>
where
    T: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows() {
            for cell in row {
                write!(f, "{:0}", cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Grid<u8> {
    /// Create a new grid from a string of bytes.
    pub fn from_bytes(str: &str) -> Self {
        let mut data = vec![];
        let mut cols = 0;
        for line in str.lines() {
            data.extend_from_slice(line.as_bytes());
            if cols == 0 {
                cols = line.len();
            }
        }
        assert!(cols > 0);
        assert_eq!(data.len() % cols, 0);
        Self { data, cols }
    }
}

impl Grid<char> {
    /// Create a new grid from a string of bytes.
    pub fn from_chars(str: &str) -> Self {
        let mut data = vec![];
        let mut cols = 0;
        for line in str.lines() {
            data.extend(line.chars());
            if cols == 0 {
                cols = line.len();
            }
        }
        assert!(cols > 0);
        assert_eq!(data.len() % cols, 0);
        Self { data, cols }
    }
}

impl<T: FromStr> Grid<T> {
    pub fn parse(str: &str) -> Self {
        let mut data = vec![];
        let mut cols = 0;

        for line in str.lines() {
            for value in line.split_whitespace() {
                data.push(value.parse().ok().expect("Failed to parse value"));
            }
            if cols == 0 {
                cols = data.len();
            }
        }

        assert!(cols > 0);
        assert_eq!(data.len() % cols, 0);
        Self { data, cols }
    }
}

impl<T> Grid<T> {
    /// Create a new grid with the given dimensions and fill it with the given value.
    pub fn new(width: usize, height: usize, value: T) -> Self
    where
        T: Clone,
    {
        Self {
            data: vec![value; width * height],
            cols: width,
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.data.chunks_exact(self.cols)
    }

    pub fn cols(&self) -> impl Iterator<Item = impl Iterator<Item = &T>> {
        (0..self.cols).map(move |col| self.data.iter().skip(col).step_by(self.cols))
    }

    /// Replace the value at the given point with the given value, returning the old value.
    ///
    /// If the point is out of bounds, return None.
    pub fn replace(&mut self, point: Vec2, value: T) -> Option<T> {
        self.get_mut(point).map(|dest| mem::replace(dest, value))
    }

    /// Create a new grid with the same dimensions as this one, and fill it with given value.
    pub fn with_fill<U>(&self, value: U) -> Grid<U>
    where
        U: Clone,
    {
        Grid::new(self.cols, self.height(), value)
    }

    /// Create a new grid by applying the given function to each value in this grid.
    pub fn map<U, F>(&self, f: F) -> Grid<U>
    where
        F: FnMut(&T) -> U,
    {
        Grid {
            data: self.data.iter().map(f).collect(),
            cols: self.cols,
        }
    }

    /// Create a new grid by applying the given function to each value in this grid.
    /// The function should return an array of values, which will be flattened into the new grid.
    /// The new grid will have N times as many columns as this grid.
    pub fn flat_map<U, F, const N: usize>(&self, f: F) -> Grid<U>
    where
        U: Clone,
        F: FnMut(&T) -> [U; N],
    {
        let data = self.data.iter().flat_map(f).collect();
        Grid {
            data,
            cols: N * self.cols,
        }
    }

    /// Swap the values at the given points.
    pub fn swap(&mut self, a: Vec2, b: Vec2)
    where
        T: Clone,
    {
        let i = self.to_index(a).unwrap();
        let j = self.to_index(b).unwrap();
        self.data.swap(i, j);
    }

    /// Number of rows in the grid.
    pub fn height(&self) -> usize {
        self.data.len() / self.cols
    }

    /// Number of columns in the grid.
    pub const fn width(&self) -> usize {
        self.cols
    }

    /// Iterate over the points in the grid.
    pub fn points(&self) -> impl Iterator<Item = Vec2> {
        let rows = self.height() as isize;
        let cols = self.width() as isize;
        (0..rows).flat_map(move |y| (0..cols).map(move |x| Vec2 { x, y }))
    }

    /// Get the value at the given point, if it exists.
    pub fn get(&self, point: Vec2) -> Option<&T> {
        let i = self.to_index(point)?;
        self.data.get(i)
    }

    /// Get the values in the given range, if they exist.
    pub fn get_range(&self, start: Vec2, step: Vec2, count: usize) -> impl Iterator<Item = &T> {
        (0..count).map_while(move |n| self.get(start + step * n as isize))
    }

    /// Get a mutable reference to the value at the given point, if it exists.
    pub fn get_mut(&mut self, point: Vec2) -> Option<&mut T> {
        let i = self.to_index(point)?;
        self.data.get_mut(i)
    }

    /// Check if the given point is within the bounds of the grid.
    pub fn has(&self, point: Vec2) -> bool {
        self.to_index(point).is_some()
    }

    /// Find the first point in the grid that satisfies the given predicate.
    pub fn try_find(&self, filter: impl Fn(&T) -> bool) -> Option<Vec2> {
        let pos = self.data.iter().position(filter)?;
        Some(Vec2 {
            x: (pos % self.cols) as isize,
            y: (pos / self.cols) as isize,
        })
    }

    /// Find the first point in the grid that satisfies the given predicate.
    pub fn find(&self, filter: impl Fn(&T) -> bool) -> Vec2 {
        self.try_find(filter).unwrap()
    }

    /// Iterate over the neighbors of the given point.
    pub fn neighbors(&self, point: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        point.neighbors().filter(move |&p| self.has(p))
    }

    pub fn neighbors_all(&self, point: Vec2) -> impl Iterator<Item = Vec2> + '_ {
        point.neighbors_all().filter(move |&p| self.has(p))
    }

    fn to_index(&self, Vec2 { x, y }: Vec2) -> Option<usize> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as usize;
        let y = y as usize;
        if x >= self.width() || y >= self.height() {
            return None;
        }

        Some(y * self.width() + x)
    }
}

impl<T> Index<Vec2> for Grid<T> {
    type Output = T;

    fn index(&self, point: Vec2) -> &Self::Output {
        let index = self.to_index(point).unwrap();
        &self.data[index]
    }
}

impl<T> IndexMut<Vec2> for Grid<T> {
    fn index_mut(&mut self, point: Vec2) -> &mut Self::Output {
        let index = self.to_index(point).unwrap();
        &mut self.data[index]
    }
}
