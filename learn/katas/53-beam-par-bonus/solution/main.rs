/// Scores an optical bench clear using saturating arithmetic.
/// Returns `0` when `target_hit` is false, else `500` plus `50` per move under `par`.
pub fn beam_par_bonus(target_hit: bool, moves: u32, par: u32) -> u32 {
    if !target_hit {
        return 0;
    }
    500u32.saturating_add(par.saturating_sub(moves).saturating_mul(50))
}

#[cfg(test)]
mod tests {
    use super::beam_par_bonus;

    #[test]
    fn scores_locked_beam_bench_and_par_margin() {
        assert_eq!(beam_par_bonus(false, 2, 5), 0);
        assert_eq!(beam_par_bonus(true, 3, 5), 600);
        assert_eq!(beam_par_bonus(true, 8, 5), 500);
        assert_eq!(beam_par_bonus(true, 0, u32::MAX), u32::MAX);
    }
}

fn main() {}
