//! Narrow C ABI for the isolated Noise spike.
//! Callers must pass a live handle returned by create, serialize all calls per
//! handle, and provide valid non-overlapping buffers for the duration of each call.
//! This ABI is experimental and is not approved for production use.

use core::{ptr, slice};
use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::session::{NoiseSession, SessionError, MAX_PLAINTEXT};

const OK: i32 = 0;
const ERR_INVALID_ARGUMENT: i32 = -1;
const ERR_CLOSED: i32 = -2;
const ERR_WRONG_PHASE: i32 = -3;
const ERR_WRONG_TURN: i32 = -4;
const ERR_TOO_LARGE: i32 = -5;
const ERR_BUFFER_TOO_SMALL: i32 = -6;
const ERR_MALFORMED: i32 = -7;
const ERR_AUTHENTICATION: i32 = -8;
const ERR_CRYPTO: i32 = -9;
const ERR_NONCE_EXHAUSTED: i32 = -10;
const ERR_PANIC: i32 = -127;

fn status(error: SessionError) -> i32 {
    match error {
        SessionError::Closed => ERR_CLOSED,
        SessionError::WrongPhase => ERR_WRONG_PHASE,
        SessionError::WrongTurn => ERR_WRONG_TURN,
        SessionError::MessageTooLarge => ERR_TOO_LARGE,
        SessionError::BufferTooSmall => ERR_BUFFER_TOO_SMALL,
        SessionError::MalformedMessage => ERR_MALFORMED,
        SessionError::AuthenticationFailed => ERR_AUTHENTICATION,
        SessionError::CryptoFailure => ERR_CRYPTO,
        SessionError::NonceExhausted => ERR_NONCE_EXHAUSTED,
    }
}

/// Creates one opaque session. Returns null if Rust unwinding occurs.
/// # Safety
/// The returned handle must be destroyed exactly once; calls on one handle
/// must be serialized and must not race with destroy.
#[unsafe(no_mangle)]
pub extern "C" fn matin_noise_session_create(initiator: bool) -> *mut NoiseSession {
    catch_unwind(|| Box::into_raw(Box::new(NoiseSession::new(initiator))))
        .unwrap_or(ptr::null_mut())
}

/// Cancels a live session. Repeated cancellation is safe.
/// # Safety
/// handle must be null or a live handle returned by create.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matin_noise_session_cancel(handle: *mut NoiseSession) -> i32 {
    if handle.is_null() { return ERR_INVALID_ARGUMENT; }
    catch_unwind(AssertUnwindSafe(|| unsafe { (&mut *handle).cancel(); }))
        .map(|_| OK).unwrap_or(ERR_PANIC)
}

/// Destroys a live session. A handle must never be used after this call.
/// # Safety
/// handle must be null or a live handle returned by create, and destroy must
/// be called at most once for that handle.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matin_noise_session_destroy(handle: *mut NoiseSession) -> i32 {
    if handle.is_null() { return OK; }
    catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(handle)); }))
        .map(|_| OK).unwrap_or(ERR_PANIC)
}

unsafe fn run_buffer_op(
    handle: *mut NoiseSession,
    input: *const u8,
    input_len: usize,
    output: *mut u8,
    output_capacity: usize,
    written: *mut usize,
    operation: impl FnOnce(&mut NoiseSession, &[u8], &mut [u8]) -> Result<usize, SessionError>,
) -> i32 {
    if written.is_null() { return ERR_INVALID_ARGUMENT; }
    // Set the out-length before validating the remaining arguments so every
    // failure with a valid out-length pointer returns a deterministic zero.
    unsafe { *written = 0; }
    if handle.is_null()
        || input_len > MAX_PLAINTEXT + 512
        || output_capacity > MAX_PLAINTEXT + 512
        || (input_len != 0 && input.is_null())
        || (output_capacity != 0 && output.is_null())
    {
        return ERR_INVALID_ARGUMENT;
    }
    let input_slice = if input_len == 0 { &[] } else {
        // SAFETY: caller guarantees a readable input range of input_len bytes.
        unsafe { slice::from_raw_parts(input, input_len) }
    };
    let output_slice = if output_capacity == 0 { &mut [] } else {
        // SAFETY: caller guarantees a writable output range of output_capacity bytes.
        unsafe { slice::from_raw_parts_mut(output, output_capacity) }
    };
    output_slice.fill(0);

    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: caller guarantees a live, exclusively borrowed handle.
        let session = unsafe { &mut *handle };
        operation(session, input_slice, output_slice)
    }));
    match result {
        Ok(Ok(count)) => {
            unsafe { *written = count; }
            OK
        }
        Ok(Err(error)) => {
            output_slice.fill(0);
            status(error)
        }
        Err(_) => {
            output_slice.fill(0);
            // SAFETY: same live, exclusively borrowed handle contract as above.
            let _ = catch_unwind(AssertUnwindSafe(|| unsafe { (&mut *handle).cancel(); }));
            ERR_PANIC
        }
    }
}

/// Writes a handshake message into caller-owned output memory.
/// # Safety
/// All pointer and handle requirements documented on create/run_buffer_op apply.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matin_noise_session_write_handshake(
    handle: *mut NoiseSession, input: *const u8, input_len: usize,
    output: *mut u8, output_capacity: usize, written: *mut usize,
) -> i32 {
    // SAFETY: forwarded C pointers must satisfy this module's documented contract.
    unsafe { run_buffer_op(handle, input, input_len, output, output_capacity, written,
        |session, data, out| session.write_handshake(data, out)) }
}

/// Reads and authenticates a handshake message into caller-owned memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matin_noise_session_read_handshake(
    handle: *mut NoiseSession, input: *const u8, input_len: usize,
    output: *mut u8, output_capacity: usize, written: *mut usize,
) -> i32 {
    // SAFETY: forwarded C pointers must satisfy this module's documented contract.
    unsafe { run_buffer_op(handle, input, input_len, output, output_capacity, written,
        |session, data, out| session.read_handshake(data, out)) }
}

/// Encrypts one transport message into caller-owned output memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matin_noise_session_encrypt(
    handle: *mut NoiseSession, input: *const u8, input_len: usize,
    output: *mut u8, output_capacity: usize, written: *mut usize,
) -> i32 {
    // SAFETY: forwarded C pointers must satisfy this module's documented contract.
    unsafe { run_buffer_op(handle, input, input_len, output, output_capacity, written,
        |session, data, out| session.encrypt(data, out)) }
}

/// Authenticates and decrypts one transport message into caller-owned memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn matin_noise_session_decrypt(
    handle: *mut NoiseSession, input: *const u8, input_len: usize,
    output: *mut u8, output_capacity: usize, written: *mut usize,
) -> i32 {
    // SAFETY: forwarded C pointers must satisfy this module's documented contract.
    unsafe { run_buffer_op(handle, input, input_len, output, output_capacity, written,
        |session, data, out| session.decrypt(data, out)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_create_cancel_destroy_and_null_contract() {
        let handle = matin_noise_session_create(true);
        assert!(!handle.is_null());
        assert_eq!(unsafe { matin_noise_session_cancel(handle) }, OK);
        assert_eq!(unsafe { matin_noise_session_cancel(handle) }, OK);
        assert_eq!(unsafe { matin_noise_session_destroy(handle) }, OK);
        assert_eq!(unsafe { matin_noise_session_destroy(ptr::null_mut()) }, OK);
        assert_eq!(unsafe { matin_noise_session_cancel(ptr::null_mut()) }, ERR_INVALID_ARGUMENT);
    }

    #[test]
    fn ffi_rejects_missing_required_pointers_and_zeros_written() {
        let handle = matin_noise_session_create(true);
        let mut written = 99usize;
        let code = unsafe {
            matin_noise_session_write_handshake(
                handle, ptr::null(), 1, ptr::null_mut(), 0, &mut written,
            )
        };
        assert_eq!(code, ERR_INVALID_ARGUMENT);
        assert_eq!(written, 0);
        assert_eq!(unsafe { matin_noise_session_destroy(handle) }, OK);
    }

    #[test]
    fn ffi_clears_output_on_buffer_error_and_reports_exact_length() {
        let handle = matin_noise_session_create(true);
        let mut tiny = [0xa5u8; 1];
        let mut written = 77usize;
        let code = unsafe {
            matin_noise_session_write_handshake(
                handle, ptr::null(), 0, tiny.as_mut_ptr(), tiny.len(), &mut written,
            )
        };
        assert_eq!(code, ERR_BUFFER_TOO_SMALL);
        assert_eq!(written, 0);
        assert_eq!(tiny, [0]);
        let mut enough = [0xa5u8; 128];
        let code = unsafe {
            matin_noise_session_write_handshake(
                handle, ptr::null(), 0, enough.as_mut_ptr(), enough.len(), &mut written,
            )
        };
        assert_eq!(code, OK);
        assert!(written > 0 && written <= enough.len());
        assert_eq!(unsafe { matin_noise_session_destroy(handle) }, OK);
    }
}
