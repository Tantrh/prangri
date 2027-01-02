fn wave3_seam_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
    use pn_ffi::wave3::{
        SrxHandleInsertOut, SrxHandleTable64, SrxHandleValueOut, SrxKitHandlePod,
        SrxTimerDeadlineOut, SrxTimerDueBatch64,
    };
    m.insert(
        "srx_handles__KitHandlePod_t",
        StructLayout {
            size: size_of::<SrxKitHandlePod>(),
            offsets: &[
                ("index", offset_of!(SrxKitHandlePod, index)),
                ("generation", offset_of!(SrxKitHandlePod, generation)),
            ],
        },
    );
    m.insert(
        "srx_handles__HandleTable64_t",
        StructLayout {
            size: size_of::<SrxHandleTable64>(),
            offsets: &[
                ("values", offset_of!(SrxHandleTable64, values)),
                ("generations", offset_of!(SrxHandleTable64, generations)),
                ("occupied", offset_of!(SrxHandleTable64, occupied)),
                ("cap", offset_of!(SrxHandleTable64, cap)),
                (
                    "allocated_len",
                    offset_of!(SrxHandleTable64, allocated_len),
                ),
                ("live", offset_of!(SrxHandleTable64, live)),
                ("pad0", offset_of!(SrxHandleTable64, pad0)),
            ],
        },
    );
    m.insert(
        "srx_handles__HandleInsertOut_t",
        StructLayout {
            size: size_of::<SrxHandleInsertOut>(),
            offsets: &[
                ("index", offset_of!(SrxHandleInsertOut, index)),
                ("generation", offset_of!(SrxHandleInsertOut, generation)),
                ("cap", offset_of!(SrxHandleInsertOut, cap)),
                ("status", offset_of!(SrxHandleInsertOut, status)),
                ("pad0", offset_of!(SrxHandleInsertOut, pad0)),
                ("pad1", offset_of!(SrxHandleInsertOut, pad1)),
                ("pad2", offset_of!(SrxHandleInsertOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_handles__HandleValueOut_t",
        StructLayout {
            size: size_of::<SrxHandleValueOut>(),
            offsets: &[
                ("value", offset_of!(SrxHandleValueOut, value)),
                ("status", offset_of!(SrxHandleValueOut, status)),
                ("pad0", offset_of!(SrxHandleValueOut, pad0)),
                ("pad1", offset_of!(SrxHandleValueOut, pad1)),
                ("pad2", offset_of!(SrxHandleValueOut, pad2)),
                ("pad3", offset_of!(SrxHandleValueOut, pad3)),
            ],
        },
    );
    m.insert(
        "srx_handles__TimerDeadlineOut_t",
        StructLayout {
            size: size_of::<SrxTimerDeadlineOut>(),
            offsets: &[
                ("deadline_us", offset_of!(SrxTimerDeadlineOut, deadline_us)),
                (
                    "has_deadline",
                    offset_of!(SrxTimerDeadlineOut, has_deadline),
                ),
                ("pad0", offset_of!(SrxTimerDeadlineOut, pad0)),
                ("pad1", offset_of!(SrxTimerDeadlineOut, pad1)),
                ("pad2", offset_of!(SrxTimerDeadlineOut, pad2)),
                ("pad3", offset_of!(SrxTimerDeadlineOut, pad3)),
            ],
        },
    );
    m.insert(
        "srx_handles__TimerDueBatch64_t",
        StructLayout {
            size: size_of::<SrxTimerDueBatch64>(),
            offsets: &[
                ("indices", offset_of!(SrxTimerDueBatch64, indices)),
                ("generations", offset_of!(SrxTimerDueBatch64, generations)),
                ("count", offset_of!(SrxTimerDueBatch64, count)),
                ("pad0", offset_of!(SrxTimerDueBatch64, pad0)),
            ],
        },
    );
}
