use glam::USizeVec2;
use std::fmt::Display;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct GridMap<T> {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<T>,
}

impl<T> GridMap<T> {
    pub fn get(&self, position: &USizeVec2) -> Option<&T> {
        self.tiles.get(position.x + (position.y * self.width))
    }

    pub fn get_mut(&mut self, position: &USizeVec2) -> Option<&mut T> {
        self.tiles.get_mut(position.x + (position.y * self.width))
    }

    pub fn update(&mut self, position: &USizeVec2, new_value: T) -> Option<()> {
        *self.get_mut(position)? = new_value;

        Some(())
    }

    pub fn rows(&self) -> std::slice::Chunks<'_, T> { self.tiles.chunks(self.width) }

    pub const fn index_to_local_position(&self, index: usize) -> USizeVec2 {
        USizeVec2 {
            x: index % self.width,
            y: index / self.width,
        }
    }
}

impl<T> GridMap<T>
where
    T: TryFrom<char>,
{
    pub fn try_from_input(input: &str) -> Result<Self, T::Error> {
        let mut grid = Self {
            width: 0,
            height: 0,
            tiles: Vec::with_capacity(input.len()),
        };

        for line in input.lines() {
            if line.is_empty() {
                continue;
            }

            grid.height += 1;

            for char in line.chars() {
                grid.tiles.push(T::try_from(char)?);
            }
        }

        grid.width = grid.tiles.len() / grid.height;

        return Ok(grid);
    }
}

impl<T: Display> Display for GridMap<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cells = self
            .tiles
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let width = cells.iter().map(|c| c.chars().count()).max().unwrap_or(0);

        for row in cells.chunks(self.width.max(1)) {
            f.write_str("\n")?;
            for (x, cell) in row.iter().enumerate() {
                let sep = if x == 0 { "" } else { " " };
                write!(f, "{sep}{cell:>width$}")?;
            }
        }

        f.write_str("\n")
    }
}

impl<T> Default for GridMap<T> {
    fn default() -> Self {
        Self {
            width: Default::default(),
            height: Default::default(),
            tiles: Default::default(),
        }
    }
}
