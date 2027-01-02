/// Scores a cleared Lights-Out sector using saturating arithmetic.
/// Returns `0` when `lit_remaining > 0`, else `500` plus `50` per move under `par`.
pub fn flip_par_bonus(lit_remaining: u32, moves: u32, par: u32) -> u32 {
    if lit_remaining > 0 {
        return 0;
    }
    500u32.saturating_add(par.saturating_sub(moves).saturating_mul(50))
}

#[cfg(test)]
mod tests {
    use super::flip_par_bonus;

    #[test]
    fn scores_cleared_flip_sector_and_par_margin() {
        assert_eq!(flip_par_bonus(1, 3, 5), 0);
        assert_eq!(flip_par_bonus(0, 3, 5), 600);
        assert_eq!(flip_par_bonus(0, 8, 5), 500);
        assert_eq!(flip_par_bonus(0, 0, u32::MAX), u32::MAX);
    }
}

fn main() {}
