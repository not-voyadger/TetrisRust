
pub enum FigureKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

pub struct Figure {
    pub kind: FigureKind,
    pub x: i32,
    pub y: i32,
    pub blocks: Vec<(i32, i32)>,
}

impl Figure {
    pub fn new() -> Self {
        let kind = Self::get_next_figure();

        let blocks = match kind {
            FigureKind::I => vec![(0, 0), (0, 1), (0, 2), (0, 3)],
            FigureKind::O => vec![(0, 0), (1, 0), (0, 1), (1, 1)],
            FigureKind::T => vec![(0, 0), (1, 0), (2, 0), (1, 1)],
            FigureKind::S => vec![(1, 0), (2, 0), (0, 1), (1, 1)],
            FigureKind::Z => vec![(0, 0), (1, 0), (1, 1), (2, 1)],
            FigureKind::J => vec![(1, 0), (1, 1), (1, 2), (0, 2)],
            FigureKind::L => vec![(0, 0), (0, 1), (0, 2), (1, 2)],
        };

        Self {
            kind,
            x: 4,
            y: 0,
            blocks,
        }
    }

    pub fn get_next_figure() -> FigureKind {
        let kind : FigureKind = match rand::random_range(0..7) {
            0 => FigureKind::I,
            1 => FigureKind::O,
            2 => FigureKind::T,
            3 => FigureKind::S,
            4 => FigureKind::Z,
            5 => FigureKind::J,
            _ => FigureKind::L,
        };

        kind
    }

    pub fn occupies(&self, field_x: i32, field_y: i32) -> bool {
        self.blocks
            .iter()
            .any(|(bx, by)| self.x + bx == field_x && self.y + by == field_y)
    }

    pub fn update_figure(&mut self, field: &mut [[bool; 10]; 20]) {
        if self.can_move(0, 1, field) {
            self.y += 1;
        } else {
            self.save(field);
        }
    }

    pub fn can_move (&self, dx: i32, dy: i32, field : &[[bool; 10]; 20]) -> bool {
        for (bx, by) in &self.blocks {
            let new_x = self.x + dx + bx;
            let new_y = self.y + dy + by;

            if new_x < 0 || new_x >= 10 || new_y >= 20 {
                return false;
            }

            if new_y >= 0 && field[new_y as usize][new_x as usize] {
                return false;
            }
        }
        true
    }

    pub fn save(&mut self, field: &mut [[bool; 10]; 20]) {
        for (bx, by) in &self.blocks {
            let fx : i32 = self.x + bx;
            let fy : i32 = self.y + by;

            if fy >= 0 && fy < 20 && fx >= 0 && fx < 10 {
                field[fy as usize][fx as usize] = true;
            }
        }
    }

    pub fn rotate(&mut self, field: &mut [[bool; 10]; 20]) {
        if matches!(self.kind, FigureKind::O) {
            return;
        }

        let (cx, cy) = match self.kind {
            FigureKind::I => (1, 1),
            _ => (1, 1),
        };

        let rotated_blocks: Vec<(i32, i32)> = self
            .blocks
            .iter()
            .map(|&(bx, by)| {
                let new_bx = cx - (by - cy);
                let new_by = cy + (bx - cx);
                (new_bx, new_by)
            })
            .collect();

        let can_rotate = rotated_blocks.iter().all(|&(bx, by)| {
            let fx = self.x + bx;
            let fy = self.y + by;

            if fx < 0 || fx >= 10 || fy >= 20 {
                return false;
            }
            if fy >= 0 && field[fy as usize][fx as usize] {
                return false;
            }
            true
        });

        if can_rotate {
            self.blocks = rotated_blocks;
        }
    }

    pub fn clear_rows(&mut self, field: &mut [[bool; 10]; 20]) -> i32 {
        let mut cleared = 0;

        for y in 0..20 {
            if field[y].iter().all(|&cell| cell) {
                cleared += 1;
                for row in (1..=y).rev() {
                    field[row] = field[row - 1];
                }
                field[0] = [false; 10];
            }
        }

        cleared
    }
}



