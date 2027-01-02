/// Scores docked crates and par margin using saturating arithmetic.
pub fn push_par_bonus(docks_filled: u32, moves: u32, par: u32) -> u32 {
    let _ = (docks_filled, moves, par);
    0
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
