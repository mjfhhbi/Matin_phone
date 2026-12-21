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

/* Destroy each non-null handle exactly once. Serialize all calls per handle.
 * Buffers must be valid, writable/readable as indicated, and non-overlapping.
 * A null input is allowed only when input_len is zero; a null output is allowed
 * only when output_capacity is zero. written must always be non-null.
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
