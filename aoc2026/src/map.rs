#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct GridMap<T> {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<T>,
}

impl<T> GridMap<T> {
    pub fn get(&self, (position_x, position_y): (usize, usize)) -> Option<&T> {
        self.tiles.get(position_x + (position_y * self.width))
    }

    pub const fn index_to_local_position(&self, index: usize) -> (usize, usize) {
        (index % self.width, index / self.width)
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
