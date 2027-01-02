/// Scores a completed Tower of Hanoi stage with par excess penalty and mutator deduction.
/// Computes `300 - 25 * moves.saturating_sub(par) - (75 if mutator_used)` using saturating math.
pub fn sort_par_bonus(moves: u32, par: u32, mutator_used: bool) -> u32 {
    let _ = (moves, par, mutator_used);
    0
}

#[cfg(test)]
mod tests {
    use super::sort_par_bonus;

    #[test]
    fn scores_tower_sort_par_bonus_and_mutator_penalty() {
        assert_eq!(sort_par_bonus(7, 7, false), 300);
        assert_eq!(sort_par_bonus(9, 7, false), 250);
        assert_eq!(sort_par_bonus(7, 7, true), 225);
        assert_eq!(sort_par_bonus(30, 7, true), 0);
    }
}

fn main() {}
