#include "matin_noise_spike.h"

#include <stdio.h>
#include <string.h>

#define CAPACITY (64u * 1024u + 512u)
#define REQUIRE_OK(expr) do { \
    int32_t status_ = (expr); \
    if (status_ != MATIN_NOISE_OK) { \
        fprintf(stderr, "%s failed: %d\\n", #expr, (int)status_); \
        return 1; \
    } \
} while (0)

int main(void) {
    matin_noise_session *initiator = matin_noise_session_create(true);
    matin_noise_session *responder = matin_noise_session_create(false);
    uint8_t m1[CAPACITY], m2[CAPACITY], m3[CAPACITY];
    uint8_t plain[CAPACITY], cipher[CAPACITY];
    size_t n1 = 0, n2 = 0, n3 = 0, plain_len = 0, cipher_len = 0;

    if (!initiator || !responder) {
        fprintf(stderr, "session creation failed\\n");
        if (initiator) matin_noise_session_destroy(initiator);
        if (responder) matin_noise_session_destroy(responder);
        return 1;
    }

    REQUIRE_OK(matin_noise_session_write_handshake(initiator, NULL, 0, m1, sizeof(m1), &n1));
    REQUIRE_OK(matin_noise_session_read_handshake(responder, m1, n1, plain, sizeof(plain), &plain_len));
    REQUIRE_OK(matin_noise_session_write_handshake(responder, NULL, 0, m2, sizeof(m2), &n2));
    REQUIRE_OK(matin_noise_session_read_handshake(initiator, m2, n2, plain, sizeof(plain), &plain_len));
    REQUIRE_OK(matin_noise_session_write_handshake(initiator, NULL, 0, m3, sizeof(m3), &n3));
    REQUIRE_OK(matin_noise_session_read_handshake(responder, m3, n3, plain, sizeof(plain), &plain_len));

    static const uint8_t message[] = "offline C ABI round-trip";
    REQUIRE_OK(matin_noise_session_encrypt(initiator, message, sizeof(message) - 1, cipher, sizeof(cipher), &cipher_len));
    REQUIRE_OK(matin_noise_session_decrypt(responder, cipher, cipher_len, plain, sizeof(plain), &plain_len));
    if (plain_len != sizeof(message) - 1 || memcmp(plain, message, sizeof(message) - 1) != 0) {
        fprintf(stderr, "initiator-to-responder plaintext mismatch\\n");
        return 1;
    }

    static const uint8_t reply[] = "reverse direction";
    REQUIRE_OK(matin_noise_session_encrypt(responder, reply, sizeof(reply) - 1, cipher, sizeof(cipher), &cipher_len));
    REQUIRE_OK(matin_noise_session_decrypt(initiator, cipher, cipher_len, plain, sizeof(plain), &plain_len));
    if (plain_len != sizeof(reply) - 1 || memcmp(plain, reply, sizeof(reply) - 1) != 0) {
        fprintf(stderr, "responder-to-initiator plaintext mismatch\\n");
        return 1;
    }

    REQUIRE_OK(matin_noise_session_destroy(initiator));
    REQUIRE_OK(matin_noise_session_destroy(responder));
    puts("C ABI XX handshake and bidirectional transport: PASS");
    return 0;
}
