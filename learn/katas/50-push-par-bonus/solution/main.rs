/// Scores docked crates and par margin using saturating arithmetic.
pub fn push_par_bonus(docks_filled: u32, moves: u32, par: u32) -> u32 {
    if docks_filled == 0 {
        return 0;
    }
    let margin = par.saturating_sub(moves);
    docks_filled
        .saturating_mul(200)
        .saturating_add(margin.saturating_mul(25))
}

#[cfg(test)]
mod tests {
    use super::push_par_bonus;

    #[test]
    fn scores_push_docks_and_par_margin() {
        assert_eq!(push_par_bonus(0, 10, 20), 0);
        assert_eq!(push_par_bonus(2, 12, 20), 600);
        assert_eq!(push_par_bonus(2, 25, 20), 400);
        assert_eq!(push_par_bonus(u32::MAX, 0, 10), u32::MAX);
    }
}

fn main() {}
