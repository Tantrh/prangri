#[test]
fn m42_shader_pack_json_and_cross_surface_csi_k_inv_12_fuzz_smoke() {
    use pn_core::shader_pack::{
        MAX_ENVELOPE_JSON_BYTES, MAX_ENVELOPE_JSON_DEPTH, parse_envelope_v1_metadata,
    };
    use pn_core::{is_unsafe_ui_char, sanitize_bounded_ui_text, scrub_k_inv_12};
    use pn_ffi::rollback::BackendConfigError;

    const HEX_A: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    const HEX_B: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

    // Deterministic adversarial fuzz over `parse_envelope_v1_metadata`.
    let mut rng = SplitMix64(0x4D34_3253_4841_4445);
    for _ in 0..256 {
        let hostile = rng.next_adversarial_text(96);
        let _ = parse_envelope_v1_metadata(&hostile);
    }

    let oversized = format!(
        "{{\"pad\":\"{}\"}}",
        "a".repeat(MAX_ENVELOPE_JSON_BYTES + 16)
    );
    let mut deep = String::new();
    for _ in 0..(MAX_ENVELOPE_JSON_DEPTH + 4) {
        deep.push_str("{\"a\":");
    }
    deep.push('0');
    for _ in 0..(MAX_ENVELOPE_JSON_DEPTH + 4) {
        deep.push('}');
    }
    let dup = format!(
        "{{\"schema_ver\":1,\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let trailing = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}} extra"
    );
    let bad_hex = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}",
        HEX_A.to_ascii_uppercase()
    );
    let bad_samples = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":1,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let fast_math = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\",\"target\":\"wgsl\",\"no_fast_math\":false,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let esc_field = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\\u001b\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let bidi_field = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\u{202E}\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let zwsp_field = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\u{200B}\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let arab_field = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\u{0600}\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );
    let tag_field = format!(
        "{{\"schema_ver\":1,\"profile_tier\":\"Layer0BgV1\u{E0041}\",\"target\":\"wgsl\",\"no_fast_math\":true,\"source_blake3\":\"{HEX_A}\",\"payload_blake3\":\"{HEX_B}\",\"cost_receipt\":{{\"source_bytes\":1,\"weighted_ir_ops\":1,\"texture_samples\":0,\"uniform_bytes\":1,\"local_bytes\":1,\"payload_bytes\":1,\"max_loop_trip\":1}}}}"
    );

    for (label, payload) in [
        ("oversized", oversized.as_str()),
        ("deep", deep.as_str()),
        ("dup_key", dup.as_str()),
        ("trailing", trailing.as_str()),
        ("uppercase_hex", bad_hex.as_str()),
        ("layer0_nonzero_samples", bad_samples.as_str()),
        ("fast_math_enabled", fast_math.as_str()),
        ("esc_in_field", esc_field.as_str()),
        ("bidi_in_field", bidi_field.as_str()),
        ("zwsp_in_field", zwsp_field.as_str()),
        ("cf_in_field", arab_field.as_str()),
        ("tag_in_field", tag_field.as_str()),
    ] {
        assert!(
            parse_envelope_v1_metadata(payload).is_err(),
            "{label}: expected parse_envelope_v1_metadata to fail closed"
        );
    }

    // M42 C1 CSI semicolon + unterminated C1 tail & chained secret bypasses.
    for (label, raw, leaks) in [
        (
            "C1 CSI ghp + tail",
            "ghp_abc\u{009B}31;1mm42c1ghp \u{009B}31;ghp_m42c1t1",
            &["m42c1ghp", "m42c1t1"][..],
        ),
        (
            "C1 CSI SRX-SECRET + tail",
            "SRX-SECRET:abc\u{009B}31;1mm42c1srx \u{009B}31;ghp_m42c1t2",
            &["m42c1srx", "m42c1t2"][..],
        ),
        (
            "C1 CSI Bearer + tail",
            "Bearer abc\u{009B}31;1mm42c1br \u{009B}31;ghp_m42c1t3",
            &["m42c1br", "m42c1t3"][..],
        ),
        (
            "C1 CSI password= + tail",
            "password=abc\u{009B}31;1mm42c1pw \u{009B}31;ghp_m42c1t4",
            &["m42c1pw", "m42c1t4"][..],
        ),
        (
            "chained Bearer Bearer sk-proj CSI",
            "Bearer Bearer sk\x1b[-proj-m42chain123",
            &["m42chain123"][..],
        ),
        (
            "password= CSI PEM",
            "password=\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m42pem\n-----END PRIVATE KEY-----",
            &["MIIE_m42pem", "PRIVATE KEY"][..],
        ),
    ] {
        let ui = sanitize_bounded_ui_text(raw, 256);
        let rb = BackendConfigError::UnknownBackend(raw.to_owned()).to_string();
        for (surface, text) in [("core_ui", ui.as_str()), ("rollback", rb.as_str())] {
            assert!(
                !text.chars().any(is_unsafe_ui_char),
                "{label} ({surface}): unsafe char in {text:?}"
            );
            assert!(
                !text.contains("[31"),
                "{label} ({surface}): leaked CSI fragment in {text:?}"
            );
            for leak in leaks {
                assert!(
                    !text.contains(leak),
                    "{label} ({surface}): leaked {leak:?} in {text:?}"
                );
            }
            assert!(
                text.contains("[REDACTED:secret]"),
                "{label} ({surface}): missing redaction marker in {text:?}"
            );
        }
        let direct = scrub_k_inv_12("ghp_abc\u{009B}31;1mm42direct");
        assert!(!direct.contains("m42direct"));
        assert!(direct.contains("[REDACTED:secret]"));
    }
}

#[test]
fn m43_replay_zero_width_tail_and_csi_pem_tie_breaker_fuzz_smoke() {
    use pn_core::is_unsafe_ui_char;
    use pn_ffi::rollback::BackendConfigError;
    use pn_shell::parse_replay_fixture;

    for (label, theme, leaks) in [
        ("ZWSP ghp tail", "ghp_abcd\\u200bef999", &["ef999"][..]),
        ("BiDi sk tail", "sk-proj-abcd\\u202eef999", &["ef999"][..]),
        (
            "ZWNJ SRX tail",
            "SRX-SECRET:abc\\u200cm43zw",
            &["m43zw"][..],
        ),
        (
            "password= CSI PEM",
            "password=\\u001b[-----BEGIN PRIVATE KEY-----\\nMIIE_m43pem\\n-----END PRIVATE KEY-----",
            &["MIIE_m43pem", "PRIVATE KEY"][..],
        ),
        (
            "C1 CSI + tail",
            "ghp_abc\\u009b31;1mm43c1 \\u009b31;ghp_m43tail",
            &["m43c1", "m43tail", "[31"][..],
        ),
    ] {
        let json = format!("{{\"schema_version\":1,\"theme\":\"{theme}\",\"events\":[]}}");
        let Err(err) = parse_replay_fixture(&json) else {
            panic!("{label}: expected schema error");
        };
        let err = err.to_string();
        assert!(
            !err.chars().any(is_unsafe_ui_char),
            "{label}: unsafe char in {err:?}"
        );
        for leak in leaks {
            assert!(!err.contains(leak), "{label}: leaked {leak:?} in {err:?}");
        }
        assert!(
            err.contains("[REDACTED:secret]"),
            "{label}: missing redaction marker in {err:?}"
        );
    }

    for (label, raw, leaks) in [
        (
            "rollback password= CSI PEM",
            "password=\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m43pem\n-----END PRIVATE KEY-----",
            &["MIIE_m43pem", "PRIVATE KEY"][..],
        ),
        (
            "rollback secret= C1 CSI PEM",
            "secret=\u{009B}-----BEGIN EC PRIVATE KEY-----\nMIIE_m43c1pem\n-----END EC PRIVATE KEY-----",
            &["MIIE_m43c1pem", "PRIVATE KEY"][..],
        ),
    ] {
        let text = BackendConfigError::UnknownBackend(raw.to_owned()).to_string();
        assert!(
            !text.chars().any(is_unsafe_ui_char),
            "{label}: unsafe char in {text:?}"
        );
        for leak in leaks {
            assert!(!text.contains(leak), "{label}: leaked {leak:?} in {text:?}");
        }
        assert!(
            text.contains("[REDACTED:secret]"),
            "{label}: missing redaction marker in {text:?}"
        );
    }
}

#[test]
fn m44_srxspk01_shader_pack_binary_spirv_and_quoted_kv_fuzz_smoke() {
    use pn_core::is_unsafe_ui_char;
    use pn_core::shader_pack::{
        MAX_SRXSPK01_PACK_BYTES, SRXSPK01_MAGIC, ShaderPackError, ShaderTargetKind,
        parse_srxspk01_pack,
    };
    use pn_ffi::rollback::BackendConfigError;
    use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
    use pn_shell::PrangriWorkbench;

    // 1. Fuzz `parse_srxspk01_pack` across 512 deterministic adversarial payloads.
    let mut rng = SplitMix64(0x4D34_3453_504B_3031);
    for i in 0..512u32 {
        let len = usize::try_from(rng.next_u64() % 512).unwrap_or(0);
        let mut buf = Vec::with_capacity(len.max(16));
        if i % 2 == 0 {
            buf.extend_from_slice(SRXSPK01_MAGIC);
            buf.extend_from_slice(&1u16.to_le_bytes());
        }
        while buf.len() < len {
            buf.push((rng.next_u64() & 0xFF) as u8);
        }
        // Corrupt common SPIR-V header fields when long enough.
        if i % 8 == 1 && buf.len() >= 32 {
            let ver: u32 = match i % 24 {
                1 => 0x0001_0400,
                9 => 0x0101_0000,
                _ => 0x0001_0001,
            };
            buf[12..16].copy_from_slice(&[0x03, 0x02, 0x23, 0x07]);
            buf[16..20].copy_from_slice(&ver.to_le_bytes());
        }
        assert!(
            parse_srxspk01_pack(&buf).is_err(),
            "expected Err for hostile SRXSPK01 fuzz case #{i} (len={len})"
        );
    }

    let mut oversized = Vec::with_capacity(MAX_SRXSPK01_PACK_BYTES + 16);
    oversized.extend_from_slice(SRXSPK01_MAGIC);
    oversized.resize(MAX_SRXSPK01_PACK_BYTES + 16, 0);
    assert!(parse_srxspk01_pack(&oversized).is_err());

    // 2. Verify `PrangriWorkbench::install_shader_pack_binary` fails closed on invalid bytes.
    let Ok(mut wb) = PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        true,
    ) else {
        panic!("expected workbench init");
    };
    assert_eq!(
        wb.install_shader_pack_binary(b"bad", ShaderTargetKind::Wgsl),
        Err(ShaderPackError::BootSentinelQuarantined)
    );
    wb.reset_graphics_quarantine();
    assert!(!wb.init_graphics_boot_sentinel(Some(pn_core::sentinel::SentinelStatus::Disarmed), 20));
    wb.on_frame0_fence_complete();
    assert!(
        wb.install_shader_pack_binary(b"SRXSPK01\x01\x00", ShaderTargetKind::Spirv)
            .is_err()
    );
    assert!(wb.active_shader_manifest().is_none());

    // 3. Verify rollback error redaction for quoted KV and newly added prefixes.
    for (label, raw, leaks) in [
        (
            "double-quoted password",
            "password=\"m44 spaced secret\"",
            &["m44 spaced secret"][..],
        ),
        (
            "single-quoted token",
            "token='m44 single quoted'",
            &["m44 single quoted"][..],
        ),
        ("plain sk- prefix", "sk-m44plain123", &["m44plain123"][..]),
        ("glpat- prefix", "glpat-m44gitlab", &["m44gitlab"][..]),
        ("AIza prefix", "AIzaSyM44GoogleKey", &["M44GoogleKey"][..]),
    ] {
        let text = BackendConfigError::UnknownBackend(raw.to_owned()).to_string();
        assert!(
            !text.chars().any(is_unsafe_ui_char),
            "{label}: unsafe char in {text:?}"
        );
        for leak in leaks {
            assert!(!text.contains(leak), "{label}: leaked {leak:?} in {text:?}");
        }
        assert!(
            text.contains("[REDACTED:secret]"),
            "{label}: missing redaction marker in {text:?}"
        );
    }
}
