pub const ROWS: usize = 6;
pub const COLS: usize = 7;

/// Represents the result of a valid move
#[derive(Debug, PartialEq)]
pub enum MoveOutcome {
    Continue,
    Win(u8),
    Draw,
}

/// Authoritative Connect Four game state managed by the server
#[derive(Debug)]
pub struct Game {
    pub board: [[u8; COLS]; ROWS],
    pub current_turn: u8,
    pub last_move: Option<usize>,
    moves_made: usize,
}

impl Game {
    /// Initializes an empty 6x7 board with Player 1 going first
    pub fn new() -> Self {
        Self {
            board: [[0; COLS]; ROWS],
            current_turn: 1,
            last_move: None,
            moves_made: 0,
        }
    }

    /// Validates and applies a player's move in a 1-indexed column (1..=7)
    pub fn drop_piece(&mut self, player: u8, column: usize) -> Result<MoveOutcome, String> {
        if player != self.current_turn {
            return Err("It is not your turn.".to_string());
        }

        if !(1..=COLS).contains(&column) {
            return Err(format!("Column must be between 1 and {}.", COLS));
        }

        let col_idx = column - 1;

        // Find the lowest empty row in the selected column (gravity)
        let target_row = (0..ROWS).rev().find(|&r| self.board[r][col_idx] == 0);

        let row = match target_row {
            Some(r) => r,
            None => return Err(format!("Column {} is already full.", column)),
        };

        self.board[row][col_idx] = player;
        self.last_move = Some(column);
        self.moves_made += 1;

        if self.check_win(row, col_idx, player) {
            return Ok(MoveOutcome::Win(player));
        }

        if self.moves_made == ROWS * COLS {
            return Ok(MoveOutcome::Draw);
        }

        // Switch turns between Player 1 and Player 2
        self.current_turn = if self.current_turn == 1 { 2 } else { 1 };
        Ok(MoveOutcome::Continue)
    }

    /// Checks horizontal, vertical, and both diagonal axes from the last placed piece
    fn check_win(&self, row: usize, col: usize, player: u8) -> bool {
        let directions = [
            (0, 1),  // Horizontal
            (1, 0),  // Vertical
            (1, 1),  // Diagonal (\)
            (1, -1), // Diagonal (/)
        ];

        for (dr, dc) in directions {
            let count = 1
                + self.count_direction(row, col, dr, dc, player)
                + self.count_direction(row, col, -dr, -dc, player);

            if count >= 4 {
                return true;
            }
        }

        false
    }

    /// Counts consecutive matching pieces in a single direction
    fn count_direction(&self, row: usize, col: usize, dr: isize, dc: isize, player: u8) -> usize {
        let mut count = 0;
        let mut r = row as isize + dr;
        let mut c = col as isize + dc;

        while r >= 0 && r < ROWS as isize && c >= 0 && c < COLS as isize {
            if self.board[r as usize][c as usize] == player {
                count += 1;
                r += dr;
                c += dc;
            } else {
                break;
            }
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vertical_win() {
        let mut game = Game::new();
        for _ in 0..3 {
            assert_eq!(game.drop_piece(1, 1), Ok(MoveOutcome::Continue));
            assert_eq!(game.drop_piece(2, 2), Ok(MoveOutcome::Continue));
        }
        assert_eq!(game.drop_piece(1, 1), Ok(MoveOutcome::Win(1)));
    }

    #[test]
    fn test_horizontal_win() {
        let mut game = Game::new();
        assert_eq!(game.drop_piece(1, 1), Ok(MoveOutcome::Continue));
        assert_eq!(game.drop_piece(2, 1), Ok(MoveOutcome::Continue));
        assert_eq!(game.drop_piece(1, 2), Ok(MoveOutcome::Continue));
        assert_eq!(game.drop_piece(2, 2), Ok(MoveOutcome::Continue));
        assert_eq!(game.drop_piece(1, 3), Ok(MoveOutcome::Continue));
        assert_eq!(game.drop_piece(2, 3), Ok(MoveOutcome::Continue));
        assert_eq!(game.drop_piece(1, 4), Ok(MoveOutcome::Win(1)));
    }

    #[test]
    fn test_diagonal_win() {
        let mut game = Game::new();
        // Build a diagonal for Player 1 from (5,0) to (2,3)
        game.drop_piece(1, 1).unwrap(); // (5,0) P1
        game.drop_piece(2, 2).unwrap(); // (5,1) P2
        game.drop_piece(1, 2).unwrap(); // (4,1) P1
        game.drop_piece(2, 3).unwrap(); // (5,2) P2
        game.drop_piece(1, 3).unwrap(); // (4,2) P1
        game.drop_piece(2, 4).unwrap(); // (5,3) P2
        game.drop_piece(1, 3).unwrap(); // (3,2) P1
        game.drop_piece(2, 4).unwrap(); // (4,3) P2
        game.drop_piece(1, 7).unwrap(); // filler
        game.drop_piece(2, 4).unwrap(); // (3,3) P2
        assert_eq!(game.drop_piece(1, 4), Ok(MoveOutcome::Win(1))); // (2,3) P1
    }

    #[test]
    fn test_invalid_moves() {
        let mut game = Game::new();
        // Out of turn
        assert!(game.drop_piece(2, 1).is_err());
        // Out of bounds
        assert!(game.drop_piece(1, 0).is_err());
        assert!(game.drop_piece(1, 8).is_err());

        // Fill column 1 completely (6 pieces)
        for i in 0..ROWS {
            let player = if i % 2 == 0 { 1 } else { 2 };
            game.drop_piece(player, 1).unwrap();
        }
        // 7th piece in column 1 should fail
        assert!(game.drop_piece(1, 1).is_err());
    }
}