// Dual-run parity tests for `wave3/pn_seam/src/handles.sn`.

#[test]
fn pn_seam_handles_and_timers_dual_run_bit_exact() {
    use pn_ffi::wave3::SrxKitHandlePod;
    use pn_kit::internal::{HandleTable, MAX_KIT_SURFACES, MAX_KIT_TIMERS};
    use pn_kit::{KitError, KitHandle, PnKitHost};

    const STATUS_OK: u8 = 0;
    const STATUS_CAPACITY_EXCEEDED: u8 = 1;
    const STATUS_STALE_HANDLE: u8 = 2;

    assert_eq!(sn_seam::handles_verify(), 1);

    // 1. Surface-capped HandleTable parity: insert, get, get_mut, remove, slot reuse, stale, zero-gen.
    let mut r_tbl: HandleTable<u64, MAX_KIT_SURFACES> = HandleTable::new();
    let mut s_tbl = sn_seam::handle_table64_new(MAX_KIT_SURFACES as u32);
    assert_eq!(
        sn_seam::handle_table64_capacity(&s_tbl) as usize,
        r_tbl.capacity()
    );
    assert_eq!(sn_seam::handle_table64_is_empty(&s_tbl), r_tbl.is_empty());

    let mut handles: Vec<KitHandle<u64>> = Vec::new();
    for i in 0..MAX_KIT_SURFACES {
        let val = (i as u64 + 1) * 100;
        let Ok(rh) = r_tbl.insert(val) else {
            panic!("rust insert {i}");
        };
        let sh = sn_seam::handle_table64_insert(&mut s_tbl, val);
        assert_eq!(sh.status, STATUS_OK);
        assert_eq!(sh.index, rh.index);
        assert_eq!(sh.generation, rh.generation);
        handles.push(rh);
    }
    assert_eq!(sn_seam::handle_table64_len(&s_tbl) as usize, r_tbl.len());

    // Capacity exceeded.
    assert_eq!(
        r_tbl.insert(999_999),
        Err(KitError::CapacityExceeded {
            max: MAX_KIT_SURFACES
        })
    );
    let over = sn_seam::handle_table64_insert(&mut s_tbl, 999_999);
    assert_eq!(over.status, STATUS_CAPACITY_EXCEEDED);
    assert_eq!(over.cap as usize, MAX_KIT_SURFACES);

    // Zero generation rejected.
    let zero_r = KitHandle::new(0, 0);
    let zero_s = SrxKitHandlePod {
        index: 0,
        generation: 0,
    };
    assert_eq!(r_tbl.get(zero_r), None);
    assert_eq!(
        sn_seam::handle_table64_get(&s_tbl, zero_s).status,
        STATUS_STALE_HANDLE
    );

    // Mutate, remove, reject stale, and reuse lowest free slot.
    let h3 = handles[3];
    let sh3 = SrxKitHandlePod {
        index: h3.index,
        generation: h3.generation,
    };
    if let Some(slot) = r_tbl.get_mut(h3) {
        *slot = 7_777;
    } else {
        panic!("rust get_mut h3");
    }
    assert!(sn_seam::handle_table64_set(&mut s_tbl, sh3, 7_777));
    assert_eq!(r_tbl.get(h3).copied(), Some(7_777));
    let got3 = sn_seam::handle_table64_get(&s_tbl, sh3);
    assert_eq!(got3.status, STATUS_OK);
    assert_eq!(got3.value, 7_777);

    assert_eq!(r_tbl.remove(h3), Ok(7_777));
    let rem3 = sn_seam::handle_table64_remove(&mut s_tbl, sh3);
    assert_eq!(rem3.status, STATUS_OK);
    assert_eq!(rem3.value, 7_777);
    assert_eq!(r_tbl.remove(h3), Err(KitError::StaleHandle));
    assert_eq!(
        sn_seam::handle_table64_remove(&mut s_tbl, sh3).status,
        STATUS_STALE_HANDLE
    );

    let Ok(reused_r) = r_tbl.insert(8_888) else {
        panic!("rust reuse insert");
    };
    let reused_s = sn_seam::handle_table64_insert(&mut s_tbl, 8_888);
    assert_eq!(reused_s.status, STATUS_OK);
    assert_eq!(reused_s.index, reused_r.index);
    assert_eq!(reused_s.generation, reused_r.generation);
    assert_eq!(reused_r.generation, 2);

    // remove_where_eq parity.
    let rm_r = r_tbl.remove_where(|&v| v == 8_888);
    let rm_s = sn_seam::handle_table64_remove_where_eq(&mut s_tbl, 8_888);
    assert_eq!(rm_s as usize, rm_r);
    assert_eq!(rm_r, 1);
    assert_eq!(sn_seam::handle_table64_len(&s_tbl) as usize, r_tbl.len());

    // U32_MAX -> 1 generation wrap on Wave 3 table.
    s_tbl.generations.data[3] = u32::MAX;
    s_tbl.occupied.data[3] = 1;
    let wrap_h = SrxKitHandlePod {
        index: 3,
        generation: u32::MAX,
    };
    let wrap_rem = sn_seam::handle_table64_remove(&mut s_tbl, wrap_h);
    assert_eq!(wrap_rem.status, STATUS_OK);
    assert_eq!(s_tbl.generations.data[3], 1);

    // 2. Full PnKitHost timer scheduler parity.
    let Ok(mut sess) = PnKitHost::new() else {
        panic!("PnKitHost::new failed");
    };
    let mut s_timers = sn_seam::handle_table64_new(MAX_KIT_TIMERS as u32);
    assert_eq!(sess.next_timer_deadline_us(), None);
    assert_eq!(
        sn_seam::timer_table64_next_deadline_us(&s_timers).has_deadline,
        0
    );

    let deadlines = [500u64, 100, 100, 250, 1_000, 100];
    let mut t_handles = Vec::new();
    for &dl in &deadlines {
        let Ok(rh) = sess.schedule_timer(dl) else {
            panic!("rust schedule_timer {dl}");
        };
        let sh = sn_seam::handle_table64_insert(&mut s_timers, dl);
        assert_eq!(sh.status, STATUS_OK);
        assert_eq!(sh.index, rh.index);
        assert_eq!(sh.generation, rh.generation);
        t_handles.push(rh);
    }

    // Cancel one live timer and reject stale duplicate cancel.
    let c_h = t_handles[2];
    let c_sh = SrxKitHandlePod {
        index: c_h.index,
        generation: c_h.generation,
    };
    assert_eq!(sess.cancel_timer(c_h), Ok(100));
    let c_rem = sn_seam::handle_table64_remove(&mut s_timers, c_sh);
    assert_eq!(c_rem.status, STATUS_OK);
    assert_eq!(c_rem.value, 100);
    assert_eq!(sess.cancel_timer(c_h), Err(KitError::StaleHandle));
    assert_eq!(
        sn_seam::handle_table64_remove(&mut s_timers, c_sh).status,
        STATUS_STALE_HANDLE
    );

    let nxt_s = sn_seam::timer_table64_next_deadline_us(&s_timers);
    assert_eq!(
        (nxt_s.has_deadline != 0).then_some(nxt_s.deadline_us),
        sess.next_timer_deadline_us()
    );

    // Poll due timers at 250 us: must sort by (deadline_us, index) identically.
    let due_r = sess.poll_due_timers(250);
    let due_s = sn_seam::timer_table64_poll_due(&mut s_timers, 250);
    assert_eq!(due_s.count as usize, due_r.len());
    for (pos, rh) in due_r.iter().enumerate() {
        assert_eq!(due_s.indices.data[pos], rh.index);
        assert_eq!(due_s.generations.data[pos], rh.generation);
    }
    assert_eq!(
        sn_seam::handle_table64_len(&s_timers) as usize,
        sess.live_timer_count()
    );
    let nxt_s2 = sn_seam::timer_table64_next_deadline_us(&s_timers);
    assert_eq!(
        (nxt_s2.has_deadline != 0).then_some(nxt_s2.deadline_us),
        sess.next_timer_deadline_us()
    );

    // Poll remaining timers into 0 Hz dormant idle.
    let due_r2 = sess.poll_due_timers(2_000);
    let due_s2 = sn_seam::timer_table64_poll_due(&mut s_timers, 2_000);
    assert_eq!(due_s2.count as usize, due_r2.len());
    for (pos, rh) in due_r2.iter().enumerate() {
        assert_eq!(due_s2.indices.data[pos], rh.index);
        assert_eq!(due_s2.generations.data[pos], rh.generation);
    }
    assert_eq!(sess.live_timer_count(), 0);
    assert!(sn_seam::handle_table64_is_empty(&s_timers));
    assert_eq!(sess.next_timer_deadline_us(), None);
    assert_eq!(
        sn_seam::timer_table64_next_deadline_us(&s_timers).has_deadline,
        0
    );
}
