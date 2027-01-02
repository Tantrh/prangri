/// Scores a cleared Memory Pair-Match board with par margin bonus.
/// Returns `0` when `matched < total`, else `500 + 50 * par.saturating_sub(moves)` using saturating math.
pub fn pair_par_bonus(matched: u32, total: u32, moves: u32, par: u32) -> u32 {
    if matched < total {
        return 0;
    }
    500u32.saturating_add(par.saturating_sub(moves).saturating_mul(50))
}

#[cfg(test)]
mod tests {
    use super::pair_par_bonus;

    #[test]
    fn scores_cleared_pair_matrix_and_par_margin() {
        assert_eq!(pair_par_bonus(5, 6, 9, 9), 0);
        assert_eq!(pair_par_bonus(6, 6, 9, 9), 500);
        assert_eq!(pair_par_bonus(6, 6, 6, 9), 650);
        assert_eq!(pair_par_bonus(6, 6, 20, 9), 500);
    }
}

fn main() {}
