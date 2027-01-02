#include <cstdint>
#include <cstdio>

#include "pn_seam.h"

static_assert(sizeof(srx_intent__IntentRing256_t) == 2096u, "IntentRing256 ABI size");
static_assert(sizeof(srx_handles__KitHandlePod_t) == 8u, "KitHandlePod ABI size");
static_assert(sizeof(srx_handles__HandleTable64_t) == 848u, "HandleTable64 ABI size");
static_assert(sizeof(srx_handles__HandleInsertOut_t) == 16u, "HandleInsertOut ABI size");
static_assert(sizeof(srx_handles__HandleValueOut_t) == 16u, "HandleValueOut ABI size");
static_assert(sizeof(srx_handles__TimerDeadlineOut_t) == 16u, "TimerDeadlineOut ABI size");
static_assert(sizeof(srx_handles__TimerDueBatch64_t) == 520u, "TimerDueBatch64 ABI size");

int main() {
    if (sn_seam_g11_ring_fifo_verify() != 1u ||
        sn_seam_slab_rw_verify() != 1u ||
        sn_seam_w4_morph_50_verify() != 1u ||
        sn_seam_handles_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_seam verify entry failed\n");
        return 1;
    }
    srx_epoch__ObserverTable64_t t = sn_epoch__observer_table_new(0u);
    (void)sn_epoch__observer_register(&t, 1u);
    t.live_count = 0u;
    t.total_reclaimed = UINT64_MAX;
    if (sn_epoch__observer_invalidate_pane(&t, 1u) != 1u ||
        t.live_count != 0u || t.total_reclaimed != UINT64_MAX) {
        std::fprintf(stderr, "C++23 observer_table guard failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_seam C++23 UBSan interop passed\n");
    return 0;
}
