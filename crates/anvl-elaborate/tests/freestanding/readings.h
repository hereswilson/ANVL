/* Each driver supplies transmit(uint8_t). Keep the expected bytes on the
   host so a successful exit alone can never count as a pass. */
#include "telemetry.h"

static void readings(void) {
    static const uint8_t ranges[][2] = {{0, 0}, {10, 100}, {127, 128}, {255, 255}, {100, 10}};
    for (unsigned i = 0; i < sizeof ranges / sizeof ranges[0]; ++i) {
        for (unsigned flags = 0; flags < 4; ++flags) {
            for (unsigned value = 0; value < 256; ++value) {
                uint32_t code = anvl_entry(value, ranges[i][0], ranges[i][1], flags & 1, flags >> 1);
                transmit(code <= 4 ? '0' + code : '?');
            }
        }
    }
}
