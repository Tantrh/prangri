use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    fn sn_core_sentinel_verify() -> u32;
    fn sn_sentinel__sentinel_is_unsafe_ui_char(cp: u32) -> u8;
    fn sn_sentinel__sentinel_default() -> SrxSentinelStatePod;
    fn sn_sentinel__sentinel_on_startup(prev_status: u8, prev_boot_seq: u64)
    -> SrxSentinelStatePod;
    fn sn_sentinel__sentinel_on_frame0_fence_complete(
        state: SrxSentinelStatePod,
    ) -> SrxSentinelStatePod;
    fn sn_sentinel__sentinel_on_clean_exit(state: SrxSentinelStatePod) -> SrxSentinelStatePod;
    fn sn_sentinel__sentinel_reset_quarantine(state: SrxSentinelStatePod) -> SrxSentinelStatePod;
    fn sn_sentinel__sentinel_is_quarantined(state: SrxSentinelStatePod) -> u8;
    fn sn_sentinel__sentinel_parse_v1(buf: SrxArrU8_256, raw_len: u32) -> SrxSentinelParseOut;
    fn sn_sentinel__sentinel_serialize_v1(state: SrxSentinelStatePod) -> SrxSentinelSerializeOut;
}

pub fn sentinel_verify() -> u32 {
    // SAFETY: Pure self-check function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_sentinel_verify()
    }
}

pub fn sentinel_is_unsafe_ui_char(cp: u32) -> bool {
    // SAFETY: Pure scalar predicate matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_is_unsafe_ui_char(cp) != 0
    }
}

pub fn sentinel_default() -> SrxSentinelStatePod {
    // SAFETY: Pure value constructor matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_default()
    }
}

pub fn sentinel_on_startup(prev_status: u8, prev_boot_seq: u64) -> SrxSentinelStatePod {
    // SAFETY: Pure value transition matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_on_startup(prev_status, prev_boot_seq)
    }
}

pub fn sentinel_on_frame0_fence_complete(state: SrxSentinelStatePod) -> SrxSentinelStatePod {
    // SAFETY: Pure value transition matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_on_frame0_fence_complete(state)
    }
}

pub fn sentinel_on_clean_exit(state: SrxSentinelStatePod) -> SrxSentinelStatePod {
    // SAFETY: Pure value transition matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_on_clean_exit(state)
    }
}

pub fn sentinel_reset_quarantine(state: SrxSentinelStatePod) -> SrxSentinelStatePod {
    // SAFETY: Pure value transition matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_reset_quarantine(state)
    }
}

pub fn sentinel_is_quarantined(state: SrxSentinelStatePod) -> bool {
    // SAFETY: Pure value predicate matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_is_quarantined(state) != 0
    }
}

pub fn sentinel_parse_v1(buf: &SrxArrU8_256, raw_len: u32) -> SrxSentinelParseOut {
    // SAFETY: Pure value codec matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_parse_v1(*buf, raw_len)
    }
}

pub fn sentinel_serialize_v1(state: SrxSentinelStatePod) -> SrxSentinelSerializeOut {
    // SAFETY: Pure value codec matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sentinel__sentinel_serialize_v1(state)
    }
}
