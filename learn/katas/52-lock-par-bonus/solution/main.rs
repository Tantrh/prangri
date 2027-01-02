/// Scores an unlocked 4-ring tumbler dial using saturating arithmetic.
/// Returns `0` when `aligned < 4`, else `500` plus `50` per move under `par`.
pub fn lock_par_bonus(aligned: u32, moves: u32, par: u32) -> u32 {
    if aligned < 4 {
        return 0;
    }
    500u32.saturating_add(par.saturating_sub(moves).saturating_mul(50))
}

#[cfg(test)]
mod tests {
    use super::lock_par_bonus;

    #[test]
    fn scores_unlocked_tumbler_dial_and_par_margin() {
        assert_eq!(lock_par_bonus(3, 2, 5), 0);
        assert_eq!(lock_par_bonus(4, 3, 5), 600);
        assert_eq!(lock_par_bonus(4, 8, 5), 500);
        assert_eq!(lock_par_bonus(4, 0, u32::MAX), u32::MAX);
    }
}

fn main() {}
