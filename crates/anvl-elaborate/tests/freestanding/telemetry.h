#ifndef ANVL_TELEMETRY_H
#define ANVL_TELEMETRY_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
/* Experimental validator. Readings and limits are 0..255, flags 0 or 1.
 * Results 0 in range, 1 inactive, 2 inverted limits, 3 low, 4 high. */
uint32_t anvl_entry(uint32_t reading, uint32_t low, uint32_t high,
                    uint32_t valid, uint32_t enabled);
#ifdef __cplusplus
}
#endif
#endif
