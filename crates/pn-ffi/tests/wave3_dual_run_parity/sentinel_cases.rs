fn sentinel_buf_from_bytes(bytes: &[u8]) -> (SrxArrU8_256, u32) {
    let mut data = [0u8; 256];
    let copy_len = bytes.len().min(256);
    data[..copy_len].copy_from_slice(&bytes[..copy_len]);
    let Ok(raw_len) = u32::try_from(bytes.len()) else {
        panic!("sentinel test len fits in u32");
    };
    (SrxArrU8_256 { data }, raw_len)
}

fn sentinel_status_to_u8(st: Option<pn_core::sentinel::SentinelStatus>) -> (u8, u64) {
    match st {
        None => (0, 0),
        Some(pn_core::sentinel::SentinelStatus::Disarmed) => (1, 0),
        Some(pn_core::sentinel::SentinelStatus::Armed { boot_seq }) => (2, boot_seq),
        Some(pn_core::sentinel::SentinelStatus::Quarantined { failed_boot_seq }) => {
            (3, failed_boot_seq)
        }
    }
}

fn sentinel_err_to_u8(err: pn_core::sentinel::SentinelParseError) -> u8 {
    use pn_core::sentinel::SentinelParseError;
    match err {
        SentinelParseError::TooLarge { .. } => 1,
        SentinelParseError::UnsafeChar => 2,
        SentinelParseError::NonAscii => 3,
        SentinelParseError::InvalidLine => 4,
        SentinelParseError::TrailingJunk => 5,
        SentinelParseError::UnknownKey => 6,
        SentinelParseError::DuplicateKey => 7,
        SentinelParseError::MissingKey("schema") => 8,
        SentinelParseError::MissingKey("status") => 9,
        SentinelParseError::MissingKey("boot_seq") => 10,
        SentinelParseError::MissingKey(_) => panic!("unexpected missing key"),
        SentinelParseError::InvalidSchema => 11,
        SentinelParseError::InvalidStatus => 12,
        SentinelParseError::InvalidBootSeq => 13,
    }
}

#[test]
fn pn_core_sentinel_is_unsafe_ui_char_exhaustive_parity() {
    for cp in 0u32..=0x10_FFFF {
        if let Some(ch) = char::from_u32(cp) {
            assert_eq!(
                sn_core::sentinel_is_unsafe_ui_char(cp),
                pn_core::sanitize::is_unsafe_ui_char(ch),
                "is_unsafe_ui_char mismatch at U+{cp:04X}"
            );
        }
    }
}

#[test]
fn pn_core_sentinel_state_machine_and_codec_dual_run_bit_exact() {
    use pn_core::sentinel::{BootSentinelState, MAX_SENTINEL_BYTES, SENTINEL_SCHEMA_V1, SentinelStatus, parse_v1};

    assert_eq!(sn_core::sentinel_verify(), 1);
    let sn_def = sn_core::sentinel_default();
    let rs_def = BootSentinelState::default();
    let (want_s, want_q) = sentinel_status_to_u8(Some(rs_def.status()));
    assert_eq!((sn_def.status, sn_def.boot_seq, sn_def.quarantined), (want_s, want_q, 0));

    for prev in [
        None,
        Some(SentinelStatus::Disarmed),
        Some(SentinelStatus::Armed { boot_seq: 1 }),
        Some(SentinelStatus::Armed { boot_seq: 7 }),
        Some(SentinelStatus::Armed { boot_seq: u64::MAX }),
        Some(SentinelStatus::Quarantined { failed_boot_seq: 42 }),
        Some(SentinelStatus::Quarantined { failed_boot_seq: u64::MAX }),
    ] {
        let (ps, pq) = sentinel_status_to_u8(prev);
        let (mut rs, rs_q) = BootSentinelState::on_startup(prev);
        let mut sn = sn_core::sentinel_on_startup(ps, pq);
        let (want_s, want_seq) = sentinel_status_to_u8(Some(rs.status()));
        assert_eq!(sn.status, want_s);
        assert_eq!(sn.boot_seq, want_seq);
        assert_eq!(sn_core::sentinel_is_quarantined(sn), rs_q);
        assert_eq!(sn.quarantined, u8::from(rs.is_quarantined()));

        let rs_enc = rs.serialize_v1();
        let sn_enc = sn_core::sentinel_serialize_v1(sn);
        assert_eq!(sn_enc.ok, 1);
        let Ok(sn_len) = usize::try_from(sn_enc.len) else {
            panic!("len fits usize");
        };
        assert_eq!(&sn_enc.bytes.data[..sn_len], rs_enc.as_bytes());

        let (buf, raw_len) = sentinel_buf_from_bytes(rs_enc.as_bytes());
        let sn_p = sn_core::sentinel_parse_v1(&buf, raw_len);
        assert_eq!(sn_p.err_code, 0);
        assert_eq!((sn_p.status, sn_p.boot_seq), (want_s, want_seq));

        rs.on_frame0_fence_complete();
        sn = sn_core::sentinel_on_frame0_fence_complete(sn);
        assert_eq!(sentinel_status_to_u8(Some(rs.status())), (sn.status, sn.boot_seq));

        rs.on_clean_exit();
        sn = sn_core::sentinel_on_clean_exit(sn);
        assert_eq!(sentinel_status_to_u8(Some(rs.status())), (sn.status, sn.boot_seq));

        rs.reset_quarantine();
        sn = sn_core::sentinel_reset_quarantine(sn);
        assert_eq!(sentinel_status_to_u8(Some(rs.status())), (sn.status, sn.boot_seq));
        assert!(!sn_core::sentinel_is_quarantined(sn));
    }

    // Forged status tags fail closed to Quarantined and refuse serialization.
    let forged_st = sn_core::sentinel_on_startup(99, 0);
    assert_eq!((forged_st.status, forged_st.boot_seq, forged_st.quarantined), (3, 1, 1));
    let mut bad_pod = forged_st;
    bad_pod.status = 99;
    let bad_ser = sn_core::sentinel_serialize_v1(bad_pod);
    assert_eq!((bad_ser.ok, bad_ser.len), (0, 0));

    // Reordered valid keys and no trailing newline.
    let reordered = format!("boot_seq=99\nstatus=armed\nschema={SENTINEL_SCHEMA_V1}");
    let (buf, raw_len) = sentinel_buf_from_bytes(reordered.as_bytes());
    let sn_p = sn_core::sentinel_parse_v1(&buf, raw_len);
    let Ok(rs_p) = parse_v1(&reordered) else {
        panic!("reordered valid");
    };
    assert_eq!(sn_p.err_code, 0);
    assert_eq!(sentinel_status_to_u8(Some(rs_p)), (sn_p.status, sn_p.boot_seq));

    // All 13 error variants, precedence checks, and edge cases.
    let too_large_257 = "a".repeat(MAX_SENTINEL_BYTES + 1);
    let too_large_5k = "a".repeat(5000);
    let cases = [
        String::new(),
        "\n".to_owned(),
        "\n\n".to_owned(),
        format!("\nschema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\n\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nstatus=disarmed\nboot_seq=1\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\nextra=1\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\r\nstatus=disarmed\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\u{202E}\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarm\u{00E9}d\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed \nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\njunk\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=a=b\nboot_seq=0\n"),
        "schema=other.v1\nstatus=disarmed\nboot_seq=0\n".to_owned(),
        "status=disarmed\nboot_seq=0\n".to_owned(),
        format!("schema={SENTINEL_SCHEMA_V1}\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=unknown\nboot_seq=1\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=quarantined\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=5\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=01\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=00\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=+1\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=18446744073709551616\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=\u{1F600}\nboot_seq=0\n"),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=\u{E0001}\nboot_seq=0\n"),
        "a b\u{202E}".to_owned(),
        "\u{00E9}\u{202E}".to_owned(),
        "\u{202E} ".to_owned(),
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=unknown\nboot_seq=abc\n"),
        too_large_257,
        too_large_5k,
    ];
    for raw in &cases {
        let Err(rs_err) = parse_v1(raw) else {
            panic!("expected parse error for {raw:?}");
        };
        let (buf, raw_len) = sentinel_buf_from_bytes(raw.as_bytes());
        let sn_out = sn_core::sentinel_parse_v1(&buf, raw_len);
        assert_eq!(
            sn_out.err_code,
            sentinel_err_to_u8(rs_err),
            "error mismatch for input {raw:?}"
        );
    }

    // Invalid UTF-8 sequences fail closed as NonAscii (code 3).
    for bad_utf8 in [
        &[0xFFu8][..],
        &[0xC0u8, 0xAFu8][..],
        &[0xE0u8, 0x80u8, 0xAFu8][..],
        &[0xEDu8, 0xA0u8, 0x80u8][..],
        &[0xF4u8, 0x90u8, 0x80u8, 0x80u8][..],
        &[0xC2u8][..],
    ] {
        let (buf, raw_len) = sentinel_buf_from_bytes(bad_utf8);
        let sn_out = sn_core::sentinel_parse_v1(&buf, raw_len);
        assert_eq!(sn_out.err_code, 3, "invalid UTF-8 {bad_utf8:02X?} must return NonAscii");
    }
}
