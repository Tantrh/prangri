use super::*;
use crate::core::protocol::RC_OK;

#[test]
fn prism_dome_initializes_orbits_fires_mutates_and_renders() {
    use crate::core::dome::DomeGame;
    use crate::core::protocol::{GAME_ID_DOME, IN_BOARD, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DOME, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("dome init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DomeGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.ring_segments_alive(), 36);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_fort_initializes_flies_fires_mutates_and_renders() {
    use crate::core::fort::FortGame;
    use crate::core::protocol::{GAME_ID_FORT, IN_BOARD, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_FORT, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("fort init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = FortGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert!(g.target_count() >= 4);
    assert!(g.gate_count() >= 2);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.bolt_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_disc_initializes_throws_parries_mutates_and_renders() {
    use crate::core::disc::DiscGame;
    use crate::core::protocol::{GAME_ID_DISC, IN_BOARD, IN_JUMP, IN_ROLL, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_DISC, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("disc init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = DiscGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.ai_shields_left(), 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.disc_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_ROLL,
            ..InputState::default()
        },
        &mut aud,
    );
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_chef_initializes_moves_peppers_mutates_and_renders() {
    use crate::core::chef::ChefGame;
    use crate::core::protocol::{GAME_ID_CHEF, IN_BOARD, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_CHEF, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("chef init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = ChefGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.slab_count(), 12);
    assert_eq!(g.pepper_charges(), 4);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_RIGHT | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert_eq!(g.pepper_charges(), 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_serve_initializes_pours_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SERVE, IN_BOARD, IN_JUMP, IN_SWAP, InputState};
    use crate::core::serve::ServeGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SERVE, 20_816, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("serve init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = ServeGame::new(PrangriWorld, 20_816, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.lane_count(), 4);
    assert!(g.patron_count() >= 3);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mug_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_rally_initializes_smokes_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_RALLY, IN_BOARD, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::rally::RallyGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_RALLY, 20_817, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("rally init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = RallyGame::new(PrangriWorld, 20_817, 0, 0);
    let mut aud = Vec::new();
    assert!(g.flag_count() >= 8);
    assert!(g.chaser_count() >= 2);
    let f0 = g.fuel_level();
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_RIGHT | IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.smoke_count() >= 1);
    assert!(g.fuel_level() < f0);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_pipe_initializes_places_mutates_and_renders() {
    use crate::core::pipe::PipeGame;
    use crate::core::protocol::{GAME_ID_PIPE, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_PIPE, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("pipe init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = PipeGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.grid_size(), 7);
    assert_eq!(g.flow_len(), 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.placed_count() >= 2);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_sweep_initializes_reveals_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SWEEP, IN_BOARD, IN_JUMP, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::sweep::SweepGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SWEEP, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("sweep init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));

    let mut g = SweepGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(g.grid_size(), 7);
    assert_eq!(g.mine_count(), 8);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_JUMP,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.revealed_count() >= 1);
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_SWAP,
            ..InputState::default()
        },
        &mut aud,
    );
    g.tick(
        1.0 / 60.0,
        InputState {
            actions: IN_BOARD,
            ..InputState::default()
        },
        &mut aud,
    );
    assert!(g.mutator_active());
}

#[test]
fn prism_push_initializes_pushes_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_PUSH, IN_BOARD, IN_RIGHT, IN_SWAP, InputState};
    use crate::core::push::PushGame;
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_PUSH, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("push init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = PushGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!(
        (g.grid_size(), g.crate_count(), g.docked_count()),
        (7, 2, 0)
    );
    let act = |a| InputState {
        actions: a,
        ..InputState::default()
    };
    g.tick(1.0 / 60.0, act(IN_RIGHT), &mut aud);
    assert_eq!(g.moves(), 1);
    g.tick(1.0 / 60.0, act(IN_SWAP), &mut aud);
    assert_eq!(g.moves(), 0);
    g.tick(1.0 / 60.0, act(IN_BOARD), &mut aud);
    assert!(g.mutator_active() && g.docked_count() >= 1);
}

#[test]
fn prism_flip_initializes_flips_row_mutates_and_renders() {
    use crate::core::flip::FlipGame;
    use crate::core::protocol::{GAME_ID_FLIP, IN_BOARD, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_FLIP, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("flip init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = FlipGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!((g.grid_size(), g.cursor(), g.par_moves()), (5, (2, 2), 3));
    let act = |a| InputState {
        actions: a,
        ..InputState::default()
    };
    let row_before: [bool; 5] = [
        g.is_lit(0, 2),
        g.is_lit(1, 2),
        g.is_lit(2, 2),
        g.is_lit(3, 2),
        g.is_lit(4, 2),
    ];
    g.tick(1.0 / 60.0, act(IN_BOARD), &mut aud);
    assert!(g.mutator_active());
    for (x, &prev) in row_before.iter().enumerate() {
        assert_ne!(g.is_lit(x, 2), prev);
    }
    g.tick(1.0 / 60.0, act(0), &mut aud);
    g.tick(1.0 / 60.0, act(IN_SWAP), &mut aud);
    assert_eq!(g.moves(), 1);
}

#[test]
fn prism_lock_initializes_rotates_phase_mutates_and_renders() {
    use crate::core::lock::LockGame;
    use crate::core::protocol::{GAME_ID_LOCK, IN_BOARD, IN_RIGHT, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_LOCK, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("lock init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = LockGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!((g.ring_count(), g.aligned_count()), (4, 0));
    let act = |a| InputState {
        actions: a,
        ..InputState::default()
    };
    g.tick(1.0 / 60.0, act(IN_RIGHT), &mut aud);
    assert_eq!((g.ring_pos(0), g.moves()), (2, 1));
    g.tick(1.0 / 60.0, act(0), &mut aud);
    g.tick(1.0 / 60.0, act(IN_BOARD), &mut aud);
    assert_eq!(g.stage(), 1);
}

#[test]
fn prism_beam_initializes_reflects_split_mutates_and_renders() {
    use crate::core::beam::BeamGame;
    use crate::core::protocol::{GAME_ID_BEAM, IN_BOARD, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_BEAM, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("beam init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = BeamGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!((g.grid_size(), g.aligned_mirrors()), (6, 0));
    let act = |a| InputState {
        actions: a,
        ..InputState::default()
    };
    // Prism Split aligns both misaligned mirrors on stage 0 and advances to stage 1.
    g.tick(1.0 / 60.0, act(IN_BOARD), &mut aud);
    assert_eq!(g.stage(), 1);
}

#[test]
fn prism_sort_initializes_moves_prism_pivot_mutates_and_renders() {
    use crate::core::protocol::{GAME_ID_SORT, IN_BOARD, InputState};
    use crate::core::sim::FlagshipGame;
    use crate::core::sort::SortGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_SORT, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("sort init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = SortGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!((g.disks(), g.peg_len(0), g.peg_top(0)), (3, 3, Some(1)));
    let act = |a| InputState {
        actions: a,
        ..InputState::default()
    };
    // Prism Pivot performs 2 optimal Hanoi steps: disk 1 to peg 2, disk 2 to peg 1.
    g.tick(1.0 / 60.0, act(IN_BOARD), &mut aud);
    assert!(g.mutator_used() && g.peg_top(2) == Some(1) && g.peg_top(1) == Some(2));
}

#[test]
fn prism_peg_initializes_jumps_prism_pair_mutates_and_renders() {
    use crate::core::peg::PegGame;
    use crate::core::protocol::{GAME_ID_PEG, IN_BOARD, IN_LEFT, IN_SWAP, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_PEG, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("peg init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = PegGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    let step = |g: &mut PegGame<PrangriWorld>, a: u32, aud: &mut Vec<u8>| {
        g.tick(
            1.0 / 60.0,
            InputState {
                actions: a,
                ..InputState::default()
            },
            aud,
        );
        g.tick(1.0 / 60.0, InputState::default(), aud);
    };
    assert_eq!((g.peg_count(), g.cursor()), (4, (3, 1)));
    step(&mut g, IN_SWAP, &mut aud);
    step(&mut g, IN_LEFT, &mut aud);
    step(&mut g, IN_LEFT, &mut aud);
    step(&mut g, IN_SWAP, &mut aud);
    assert_eq!(g.peg_count(), 3);
    // Prism Pair executes (1,0)->(1,2) and (0,2)->(2,2), clearing stage 0 to stage 1.
    step(&mut g, IN_BOARD, &mut aud);
    assert_eq!(g.stage(), 1);
}

#[test]
fn prism_pair_initializes_flips_prism_reveal_mutates_and_renders() {
    use crate::core::pair::PairGame;
    use crate::core::protocol::{GAME_ID_PAIR, IN_BOARD, InputState};
    use crate::core::sim::FlagshipGame;
    let mut e = match FlagshipEngine::new(PrangriWorld, GAME_ID_PAIR, 20_818, 960, 540, 0) {
        Ok(x) => x,
        Err(_) => panic!("pair init failed"),
    };
    assert_eq!(e.tick(16_667), RC_OK);
    assert!(e.render().is_ok_and(|n| n > 1_000));
    let mut g = PairGame::new(PrangriWorld, 20_818, 0, 0);
    let mut aud = Vec::new();
    assert_eq!((g.total_tiles(), g.matched_pairs()), (12, 0));
    let act = |a| InputState {
        actions: a,
        ..InputState::default()
    };
    // Prism Reveal matches one pair and flashes all remaining tiles face-up.
    g.tick(1.0 / 60.0, act(IN_BOARD), &mut aud);
    assert!(g.mutator_used() && g.matched_pairs() == 1 && g.reveal_active());
}
