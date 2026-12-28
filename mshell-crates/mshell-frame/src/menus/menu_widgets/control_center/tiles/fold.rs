//! Where the Control Center's tiles stand: two columns in the user's order, the
//! first eight, then a "More" row that unfolds the rest.

use super::registry::TileId;

const COLUMNS: i32 = 2;
/// Tiles before the "More" row.
const FIRST: usize = 8;

/// What the "More" row does with the tiles after the first ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Fold {
    /// Edit mode: every tile, no row.
    Off,
    Closed,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum What {
    Tile(TileId),
    More,
}

/// One child of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Cell {
    pub what: What,
    pub col: i32,
    pub row: i32,
    pub width: i32,
}

/// How many of `count` tiles stand behind the "More" row. A row for one tile
/// would be as large as the tile.
pub(super) fn behind_more(count: usize) -> usize {
    if count > FIRST + 1 { count - FIRST } else { 0 }
}

/// The grid for `tiles` (the shown ones, in order).
pub(super) fn plan(tiles: &[TileId], is_wide: impl Fn(TileId) -> bool, fold: Fold) -> Vec<Cell> {
    let rest = if fold == Fold::Off {
        0
    } else {
        behind_more(tiles.len())
    };
    let (first, more) = tiles.split_at(tiles.len() - rest);
    let mut cells = Vec::with_capacity(tiles.len() + 1);
    let mut at = Cursor::default();
    for id in first {
        cells.push(at.put(What::Tile(*id), is_wide(*id)));
    }
    if rest > 0 {
        cells.push(at.put(What::More, true));
        if fold == Fold::Open {
            for id in more {
                cells.push(at.put(What::Tile(*id), is_wide(*id)));
            }
        }
    }
    cells
}

/// The next free place, left to right.
#[derive(Default)]
struct Cursor {
    col: i32,
    row: i32,
}

impl Cursor {
    /// A wide child has a row of its own.
    fn put(&mut self, what: What, wide: bool) -> Cell {
        let width = if wide { COLUMNS } else { 1 };
        if self.col + width > COLUMNS {
            self.col = 0;
            self.row += 1;
        }
        let cell = Cell {
            what,
            col: self.col,
            row: self.row,
            width,
        };
        self.col += width;
        if self.col == COLUMNS {
            self.col = 0;
            self.row += 1;
        }
        cell
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiles(n: usize) -> Vec<TileId> {
        TileId::all().take(n).collect()
    }

    fn at(cells: &[Cell]) -> Vec<(i32, i32, i32)> {
        cells.iter().map(|c| (c.col, c.row, c.width)).collect()
    }

    #[test]
    fn the_first_eight_and_a_row_for_the_rest() {
        let closed = plan(&tiles(12), |_| false, Fold::Closed);
        assert_eq!(closed.len(), 9);
        assert_eq!(
            closed[8],
            Cell {
                what: What::More,
                col: 0,
                row: 4,
                width: 2
            }
        );
        let open = plan(&tiles(12), |_| false, Fold::Open);
        assert_eq!(open.len(), 13);
        assert_eq!(open[..9], closed[..], "what was there stays where it was");
        assert_eq!(at(&open[9..]), [(0, 5, 1), (1, 5, 1), (0, 6, 1), (1, 6, 1)]);
    }

    #[test]
    fn a_ninth_tile_needs_no_row() {
        for n in [0, 3, 8, 9] {
            let cells = plan(&tiles(n), |_| false, Fold::Closed);
            assert_eq!(cells.len(), n);
            assert_eq!(behind_more(n), 0);
        }
        assert_eq!(behind_more(10), 2);
    }

    #[test]
    fn edit_mode_shows_all_of_them() {
        let cells = plan(&tiles(12), |_| false, Fold::Off);
        assert_eq!(cells.len(), 12);
        assert!(cells.iter().all(|c| c.what != What::More));
    }

    #[test]
    fn a_wide_tile_has_its_own_row() {
        let ids = tiles(4);
        let cells = plan(&ids, |id| id == ids[1], Fold::Closed);
        assert_eq!(at(&cells), [(0, 0, 1), (0, 1, 2), (0, 2, 1), (1, 2, 1)]);
    }
}
