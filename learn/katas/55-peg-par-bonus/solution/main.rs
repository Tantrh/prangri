/// Scores a cleared Peg Solitaire board with par margin bonus.
/// Returns `0` when `pegs_left != 1`, else `500 + 50 * par.saturating_sub(moves)` using saturating math.
pub fn peg_par_bonus(pegs_left: u32, moves: u32, par: u32) -> u32 {
    if pegs_left != 1 {
        return 0;
    }
    500u32.saturating_add(par.saturating_sub(moves).saturating_mul(50))
}

#[cfg(test)]
mod tests {
    use super::peg_par_bonus;

    #[test]
    fn scores_cleared_peg_board_and_par_margin() {
        assert_eq!(peg_par_bonus(2, 3, 3), 0);
        assert_eq!(peg_par_bonus(0, 3, 3), 0);
        assert_eq!(peg_par_bonus(1, 3, 3), 500);
        assert_eq!(peg_par_bonus(1, 2, 3), 550);
        assert_eq!(peg_par_bonus(1, 9, 3), 500);
    }
}

fn main() {}
