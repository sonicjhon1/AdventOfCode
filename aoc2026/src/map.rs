use std::fmt::Display;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct GridMap<T> {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<T>,
}

impl<T> GridMap<T> {
    pub fn get(&self, (position_x, position_y): &(usize, usize)) -> Option<&T> {
        self.tiles.get(position_x + (position_y * self.width))
    }

    pub fn get_mut(&mut self, (position_x, position_y): &(usize, usize)) -> Option<&mut T> {
        self.tiles.get_mut(position_x + (position_y * self.width))
    }

    pub fn rows(&self) -> std::slice::Chunks<'_, T> { self.tiles.chunks(self.width) }

    pub const fn index_to_local_position(&self, index: usize) -> (usize, usize) {
        (index % self.width, index / self.width)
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

impl<T: Display> GridMap<T> {
    pub fn to_string_grid(&self) -> String {
        let mut buffer = String::with_capacity(self.width * self.height);

        self.tiles.chunks(self.width).for_each(|line| {
            buffer.push('\n');
            line.iter().for_each(|tile| {
                buffer.push_str(&tile.to_string());
            })
        });

        buffer.push('\n');
        buffer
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
