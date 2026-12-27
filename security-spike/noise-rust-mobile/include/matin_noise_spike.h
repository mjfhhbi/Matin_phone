#ifndef MATIN_NOISE_SPIKE_H
#define MATIN_NOISE_SPIKE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Experimental isolated spike only. Not a production or app integration API. */
typedef struct matin_noise_session matin_noise_session;

enum matin_noise_status {
    MATIN_NOISE_OK = 0,
    MATIN_NOISE_ERR_INVALID_ARGUMENT = -1,
    MATIN_NOISE_ERR_CLOSED = -2,
    MATIN_NOISE_ERR_WRONG_PHASE = -3,
    MATIN_NOISE_ERR_WRONG_TURN = -4,
    MATIN_NOISE_ERR_TOO_LARGE = -5,
    MATIN_NOISE_ERR_BUFFER_TOO_SMALL = -6,
    MATIN_NOISE_ERR_MALFORMED = -7,
    MATIN_NOISE_ERR_AUTHENTICATION = -8,
    MATIN_NOISE_ERR_CRYPTO = -9,
    MATIN_NOISE_ERR_NONCE_EXHAUSTED = -10,
    MATIN_NOISE_ERR_PANIC = -127
};

/*
 * Handle lifetime and concurrency:
 * - Use only a live handle returned by create; never fabricate or reuse one.
 * - Serialize every operation on a handle, including cancel and destroy.
 * - Do not race any operation with destroy; destroy a non-null handle once.
 * - After destroy, the handle is invalid and must never be used again.
 *
 * Buffer contract for every *_handshake, *_encrypt and *_decrypt call:
 * - input points to input_len readable bytes (or is null only when input_len=0).
 * - output points to output_capacity writable bytes (or is null only when
 *   output_capacity=0).
 * - written is always non-null, correctly aligned for size_t, writable, and
 *   points to a complete size_t object.
 * - input, output, and written memory ranges must not overlap each other.
 * - All pointed-to memory must remain valid for the duration of the call.
 * - On entry, *written is set to zero. On failure, output is cleared when its
 *   range is valid; on success, *written is the exact number of output bytes.
 *
 * This API cannot validate arbitrary pointer validity, alignment, aliasing, or
 * handle provenance. Violating this contract is undefined behavior.
 */
matin_noise_session *matin_noise_session_create(bool initiator);
int32_t matin_noise_session_cancel(matin_noise_session *handle);
int32_t matin_noise_session_destroy(matin_noise_session *handle);

int32_t matin_noise_session_write_handshake(
    matin_noise_session *handle,
    const uint8_t *input, size_t input_len,
    uint8_t *output, size_t output_capacity, size_t *written);

int32_t matin_noise_session_read_handshake(
    matin_noise_session *handle,
    const uint8_t *input, size_t input_len,
    uint8_t *output, size_t output_capacity, size_t *written);

int32_t matin_noise_session_encrypt(
    matin_noise_session *handle,
    const uint8_t *input, size_t input_len,
    uint8_t *output, size_t output_capacity, size_t *written);

int32_t matin_noise_session_decrypt(
    matin_noise_session *handle,
    const uint8_t *input, size_t input_len,
    uint8_t *output, size_t output_capacity, size_t *written);

#ifdef __cplusplus
}
#endif

#endif /* MATIN_NOISE_SPIKE_H */
