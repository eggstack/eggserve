//! Python request-body bridge (Plan 206 Track B).
//!
//! Owns the body channel state machine (`PythonReceiverStream`,
//! `spawn_python_stream_producer`, `PyRequestBody`, `BodyChunkIterator`).
//! One owner for body streaming; response bridging lives in
//! `response_bridge`. Shared with the Python-side `AsyncServer` shim via
//! the same bounded 16-chunk bridge (no duplication).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyIterator};
use tokio::sync::mpsc;

use bytes::Bytes;
use eggserve_primitives::canonical::ResponseStreamError;
use eggserve_primitives::request_body::RequestBody;
// Plan 221: static/path/filesystem authority lives once in `eggserve-static`
// (Plan 219); the compatibility `eggserve_core::primitives` facade re-exports
// it. The bridge names the leaf directly. `StaticPolicy` stays
// primitives-owned.

use super::errors::{raw_body_error_to_pyerr, RawBodyError};

pub(super) const PYTHON_STREAM_CHANNEL_BOUND: usize = 16;
/// Per-send split for Python stream chunks: a single huge `bytes` object
/// occupies one channel slot, so split at the bridge (64 KiB, same as the
/// tunnel frame bound) with backpressure per piece. The in-flight bound is
/// then `16 × 64 KiB` plus the single chunk being split, instead of
/// `16 × huge`.
pub(super) const PYTHON_STREAM_CHUNK_SPLIT_BYTES: usize = 64 * 1024;

/// `Stream` adapter over the bounded producer channel.
///
/// Wraps the receiver in a `Mutex` so the adapter is `Sync` as required by
/// `ResponseStream::new` (tokio's `Receiver` is `Send` but single-consumer
/// `!Sync`). Polls are sequential from the transport, so the lock is
/// uncontended.
pub(super) struct PythonReceiverStream {
    pub(super) rx: std::sync::Mutex<mpsc::Receiver<Result<Bytes, ResponseStreamError>>>,
}

impl futures_util::Stream for PythonReceiverStream {
    type Item = Result<Bytes, ResponseStreamError>;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let this = self.get_mut();
        match this.rx.lock() {
            Ok(mut guard) => guard.poll_recv(cx),
            Err(_) => std::task::Poll::Ready(Some(Err(ResponseStreamError::new(
                "response stream lock failed",
            )))),
        }
    }
}

/// Drive a Python iterable of bytes-like chunks into the bounded channel.
///
/// Runs on a dedicated `std` thread (never a Tokio worker): iterator `next()`
/// calls acquire the GIL per item, chunk bytes are copied to Rust while the
/// GIL is held, then the GIL is released while blocking on channel capacity
/// so slow clients apply backpressure without stalling the interpreter.
/// Dropping the stream (HEAD suppression, disconnect, shutdown) drops the
/// receiver; the next send fails and this thread exits, releasing all
/// `PyObject` references promptly.
///
/// Plan 322: the caller acquires one producer-admission permit before
/// spawning and moves it here; the thread holds it for its whole lifetime and
/// drops it on every exit path (EOF, error, channel closure, panic). The
/// detached `JoinHandle` is still untracked by `ServerHandle::wait()`: a
/// Python `__next__` that blocks indefinitely cannot be interrupted, so it
/// may outlive shutdown while holding its permit. No new producer is admitted,
/// and the budget bounds how many such threads can exist.
///
/// Plan 322: the receiver is checked before every pull and in the empty-chunk
/// branch. A `b""`-yielding producer therefore observes teardown instead of
/// re-attaching to the GIL forever.
///
/// Non-bytes items and iterator exceptions become stream errors: the wire
/// sees a truncated/closed connection and diagnostics carry only the
/// sanitized exception type name, never request/response content.
pub(super) fn spawn_python_stream_producer(
    iterable: Py<PyAny>,
    sender: mpsc::Sender<Result<Bytes, ResponseStreamError>>,
    permit: tokio::sync::OwnedSemaphorePermit,
) {
    std::thread::spawn(move || {
        // Held for the producer's lifetime; released exactly once when this
        // closure returns, including on panic. Never send it anywhere else.
        let _producer_permit = permit;
        let iterator = Python::attach(|py| {
            let bound = iterable.bind(py);
            PyIterator::from_object(bound)
                .map(|it| it.into_any().unbind())
                .map_err(|e| {
                    let type_name = e
                        .get_type(py)
                        .name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|_| "<unknown>".to_string());
                    (type_name, e.to_string())
                })
        });
        let iterator_obj: Py<PyAny> = match iterator {
            Ok(obj) => obj,
            Err((type_name, _)) => {
                eggserve_server::ops::Logger::global().emit(eggserve_server::ops::Event::new(
                    eggserve_server::ops::Severity::Error,
                    eggserve_server::ops::EventKind::ServiceError,
                    format!("Python response iterator is not iterable ({type_name})"),
                ));
                let _ = sender.blocking_send(Err(ResponseStreamError::new(
                    "python response iterator is not iterable",
                )));
                return;
            }
        };
        // Bound consecutive `b''` yields (B76): each `Empty` re-attaches the
        // GIL for the next `__next__`; yield the thread past the bound so a
        // `b''`-yielding producer cannot hot-spin CPU/GIL.
        let mut empty_runs: u32 = 0;
        loop {
            // Plan 322: teardown is observed before the next `__next__`, so a
            // disconnected/timed-out/suppressed response does not advance the
            // iterator even once more.
            if sender.is_closed() {
                break;
            }
            // Pull one item under the GIL and copy bytes to Rust.
            enum Pulled {
                Chunk(Vec<u8>),
                Empty,
                Finished,
                ItemError(String),
                NonBytes,
            }
            let pulled = Python::attach(|py| {
                let bound = iterator_obj.bind(py);
                // `iterator_obj` is the single iterator created at thread
                // start; advancing it via `__next__` preserves one-shot
                // generator semantics (re-calling `iter()` on a list each
                // lap would restart from the beginning).
                match bound.call_method0("__next__") {
                    Ok(item) => {
                        // Accept all bytes-like chunks (`bytes`, `bytearray`,
                        // `memoryview`) per the `Response.stream` contract;
                        // genuine non-bytes keep the truncated-stream path.
                        if let Ok(data) = item.extract::<Vec<u8>>() {
                            if data.is_empty() {
                                Pulled::Empty
                            } else {
                                Pulled::Chunk(data)
                            }
                        } else if let Ok(bytearray) = item.cast::<pyo3::types::PyByteArray>() {
                            let data = bytearray.to_vec();
                            if data.is_empty() {
                                Pulled::Empty
                            } else {
                                Pulled::Chunk(data)
                            }
                        } else if let Ok(buffer) = pyo3::buffer::PyBuffer::<u8>::get(&item) {
                            // A failed buffer export must fail the stream, not
                            // silently drop the chunk short (fail-closed).
                            match buffer.to_vec(py) {
                                Ok(data) => {
                                    if data.is_empty() {
                                        Pulled::Empty
                                    } else {
                                        Pulled::Chunk(data)
                                    }
                                }
                                Err(_) => Pulled::ItemError("PyBuffer".to_string()),
                            }
                        } else {
                            Pulled::NonBytes
                        }
                    }
                    Err(e) => {
                        if e.is_instance_of::<pyo3::exceptions::PyStopIteration>(py) {
                            Pulled::Finished
                        } else {
                            let type_name = e
                                .get_type(py)
                                .name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|_| "<unknown>".to_string());
                            Pulled::ItemError(type_name)
                        }
                    }
                }
            });
            match pulled {
                Pulled::Finished => break,
                Pulled::Empty => {
                    // Plan 322: the empty-yield branch must not bypass
                    // teardown. Without this check a `b""`-forever iterator
                    // never reaches a send, never observes a closed receiver,
                    // and keeps re-attaching to the GIL.
                    if sender.is_closed() {
                        break;
                    }
                    empty_runs += 1;
                    if empty_runs > 32 {
                        // CPU/GIL mitigation, not a teardown check: yield the
                        // thread after a bounded run of empty yields.
                        std::thread::yield_now();
                        empty_runs = 0;
                    }
                    continue;
                }
                Pulled::Chunk(data) => {
                    empty_runs = 0;
                    let mut bytes = Bytes::from(data);
                    // Byte-bound the 16-slot count cap: split huge chunks so
                    // slow clients apply backpressure per 64 KiB piece.
                    while !bytes.is_empty() {
                        let take = bytes.len().min(PYTHON_STREAM_CHUNK_SPLIT_BYTES);
                        let piece = bytes.split_to(take);
                        if sender.blocking_send(Ok(piece)).is_err() {
                            break;
                        }
                        // `blocking_send` fails only when the receiver is
                        // gone; break the outer loop via a flag check.
                        if sender.is_closed() {
                            break;
                        }
                    }
                    if sender.is_closed() {
                        break;
                    }
                }
                Pulled::NonBytes => {
                    eggserve_server::ops::Logger::global().emit(eggserve_server::ops::Event::new(
                        eggserve_server::ops::Severity::Error,
                        eggserve_server::ops::EventKind::ServiceError,
                        "Python response iterator yielded non-bytes chunk",
                    ));
                    let _ = sender.blocking_send(Err(ResponseStreamError::new(
                        "python response iterator yielded non-bytes",
                    )));
                    break;
                }
                Pulled::ItemError(type_name) => {
                    eggserve_server::ops::Logger::global().emit(eggserve_server::ops::Event::new(
                        eggserve_server::ops::Severity::Error,
                        eggserve_server::ops::EventKind::ServiceError,
                        format!("Python response iterator failed ({type_name})"),
                    ));
                    let _ = sender.blocking_send(Err(ResponseStreamError::new(
                        "python response iterator failed",
                    )));
                    break;
                }
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Python RequestBody — wraps Rust RequestBody
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum RequestBodySlotError {
    Consumed,
    Poisoned,
}

fn request_body_slot_error_to_pyerr(error: RequestBodySlotError) -> PyErr {
    match error {
        RequestBodySlotError::Consumed => {
            crate::RequestBodyConsumedError::new_err("body already consumed")
        }
        RequestBodySlotError::Poisoned => {
            pyo3::exceptions::PyRuntimeError::new_err("lock poisoned")
        }
    }
}

/// Exclusive temporary owner for body operations that return the body to the slot.
///
/// The mutex is held only while taking or restoring the body. Drop restores the
/// body on ordinary return and during unwinding. A poisoned restore retains the
/// body in the slot while keeping the poison observable to the next caller.
struct RequestBodyLease {
    slot: Arc<std::sync::Mutex<Option<RequestBody>>>,
    body: Option<RequestBody>,
}

impl RequestBodyLease {
    fn take(
        slot: &Arc<std::sync::Mutex<Option<RequestBody>>>,
    ) -> Result<Self, RequestBodySlotError> {
        let slot = Arc::clone(slot);
        let body = {
            let mut guard = slot.lock().map_err(|_| RequestBodySlotError::Poisoned)?;
            guard.take().ok_or(RequestBodySlotError::Consumed)?
        };
        Ok(Self {
            slot,
            body: Some(body),
        })
    }

    fn body_mut(&mut self) -> &mut RequestBody {
        self.body
            .as_mut()
            .expect("request body lease always owns its body")
    }
}

impl Drop for RequestBodyLease {
    fn drop(&mut self) {
        let Some(body) = self.body.take() else {
            return;
        };
        let mut guard = match self.slot.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        // Only the lease owner can restore, so the slot is empty here; even
        // after poison, preserve the body and leave poison visible to callers.
        *guard = Some(body);
    }
}

/// Python-facing one-shot request body.
///
/// `read()`, `read_chunk()`, and `iter_chunks()` are mutually exclusive
/// consumption modes; concurrent callers race the same one-shot state and the
/// losers receive the existing typed consumption errors. This holds on
/// free-threaded builds too: the mutex is structural, not a sharing API, and
/// thread safety is never inferred from the GIL.
#[pyclass(frozen, from_py_object, name = "RequestBody")]
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct PyRequestBody {
    pub(super) inner: Arc<std::sync::Mutex<Option<RequestBody>>>,
    pub(super) handle: tokio::runtime::Handle,
    pub(super) declared_length: Option<u64>,
    pub(super) final_bytes_received: Arc<AtomicU64>,
    pub(super) final_complete: Arc<AtomicBool>,
    /// Set on first `read_chunk()`: the body is in incremental mode and the
    /// terminal `read()`/`iter_chunks()` modes are refused (single-mode
    /// exclusivity; `read_chunk()` + `trailers()` is the incremental flow).
    pub(super) incremental: Arc<AtomicBool>,
}

#[pymethods]
impl PyRequestBody {
    #[getter]
    fn declared_length(&self) -> Option<u64> {
        self.declared_length
    }

    #[getter]
    fn bytes_received(&self) -> u64 {
        if let Ok(guard) = self.inner.lock() {
            if let Some(body) = guard.as_ref() {
                return body.bytes_received();
            }
        }
        self.final_bytes_received.load(Ordering::Acquire)
    }

    #[getter]
    fn complete(&self) -> bool {
        if let Ok(guard) = self.inner.lock() {
            if let Some(body) = guard.as_ref() {
                return body.is_complete();
            }
        }
        self.final_complete.load(Ordering::Acquire)
    }

    fn read<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        if self.incremental.load(Ordering::Acquire) {
            return Err(crate::RequestBodyConsumedError::new_err(
                "body already consumed (incremental read_chunk() mode)",
            ));
        }
        let body = {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("lock poisoned"))?;
            guard
                .take()
                .ok_or_else(|| crate::RequestBodyConsumedError::new_err("body already consumed"))?
        };

        let handle = self.handle.clone();
        let data = py.detach(|| {
            handle.block_on(async {
                let mut body = body;
                let mut data = Vec::new();
                loop {
                    match body.next_chunk().await {
                        Ok(Some(chunk)) => data.extend_from_slice(&chunk),
                        Ok(None) => return Ok((data, body.bytes_received())),
                        Err(error) => return Err((error, body.bytes_received())),
                    }
                }
            })
        });

        match data {
            Ok((bytes, received)) => {
                self.final_bytes_received.store(received, Ordering::Release);
                self.final_complete.store(true, Ordering::Release);
                Ok(PyBytes::new(py, &bytes))
            }
            Err((e, received)) => {
                self.final_bytes_received.store(received, Ordering::Release);
                let raw: RawBodyError = e.into();
                Err(raw_body_error_to_pyerr(raw))
            }
        }
    }

    #[pyo3(signature = (chunk_size=None))]
    fn iter_chunks(
        &self,
        _py: Python<'_>,
        chunk_size: Option<usize>,
    ) -> PyResult<PyBodyChunkIterator> {
        if let Some(size) = chunk_size {
            if size == 0 {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "chunk_size must be greater than zero",
                ));
            }
        }
        if self.incremental.load(Ordering::Acquire) {
            return Err(crate::RequestBodyConsumedError::new_err(
                "body already consumed (incremental read_chunk() mode)",
            ));
        }
        let body = {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("lock poisoned"))?;
            guard
                .take()
                .ok_or_else(|| crate::RequestBodyConsumedError::new_err("body already consumed"))?
        };

        let (sender, receiver) = mpsc::channel::<Result<Vec<u8>, RawBodyError>>(16);
        let handle = self.handle.clone();
        let final_bytes = Arc::clone(&self.final_bytes_received);
        let final_complete = Arc::clone(&self.final_complete);

        // Dropping the iterator before EOF leaves `complete` False for both
        // exit paths (consumer abandonment and transport error): the body is
        // genuinely incomplete in both cases, and observers cannot rely on
        // completion unless iteration ran to exhaustion or `read()` finished.
        handle.spawn(async move {
            let mut body = body;
            // When a chunk size is requested, buffer native chunks and emit
            // exactly-sized chunks; the final partial chunk is flushed at EOF.
            let mut pending: Vec<u8> = Vec::new();
            'producer: loop {
                // Race each read against receiver-drop: when the Python
                // consumer abandons iteration, stop reading immediately
                // instead of lingering on `next_chunk()` (which can park on a
                // slow client upload) until the next send would fail.
                let chunk = tokio::select! {
                    biased;
                    _ = sender.closed() => break 'producer,
                    chunk = body.next_chunk() => chunk,
                };
                match chunk {
                    Ok(Some(chunk)) => {
                        final_bytes.store(body.bytes_received(), Ordering::Release);
                        match chunk_size {
                            None => {
                                let data = chunk.to_vec();
                                if sender.send(Ok(data)).await.is_err() {
                                    break 'producer;
                                }
                            }
                            Some(size) => {
                                pending.extend_from_slice(&chunk);
                                while pending.len() >= size {
                                    let rest = pending.split_off(size);
                                    if sender.send(Ok(pending)).await.is_err() {
                                        break 'producer;
                                    }
                                    pending = rest;
                                }
                            }
                        }
                    }
                    Ok(None) => {
                        if !pending.is_empty() && sender.send(Ok(pending)).await.is_err() {
                            break 'producer;
                        }
                        final_bytes.store(body.bytes_received(), Ordering::Release);
                        final_complete.store(true, Ordering::Release);
                        break 'producer;
                    }
                    Err(e) => {
                        if !pending.is_empty()
                            && sender.send(Ok(std::mem::take(&mut pending))).await.is_err()
                        {
                            break 'producer;
                        }
                        let bytes = body.bytes_received();
                        final_bytes.store(bytes, Ordering::Release);
                        let _ = sender.send(Err(e.into())).await;
                        break 'producer;
                    }
                }
            }
        });

        Ok(PyBodyChunkIterator {
            receiver,
            final_bytes_received: Arc::clone(&self.final_bytes_received),
        })
    }

    /// Blocking incremental chunk read (GIL released during wait).
    ///
    /// Plan 204 async substrate: returns `bytes` on data, `None` at EOF.
    /// Unlike `read()` (which consumes via `read_all` semantics) and
    /// `iter_chunks()` (which moves the body into a producer task), this
    /// preserves the body for a subsequent `trailers()` call after terminal
    /// state. Errors map to the stable `RequestBody*` hierarchy. Intended
    /// for use via `asyncio.to_thread` in async handlers so the event loop
    /// stays responsive; direct calls block the caller.
    fn read_chunk<'py>(&self, py: Python<'py>) -> PyResult<Option<Bound<'py, PyBytes>>> {
        // The lease releases the mutex before block_on and restores the body
        // on all exits; only an owner switches the body into incremental mode.
        let mut lease =
            RequestBodyLease::take(&self.inner).map_err(request_body_slot_error_to_pyerr)?;
        self.incremental.store(true, Ordering::Release);
        let handle = self.handle.clone();
        let (result, mut lease) = py.detach(move || {
            let result = handle.block_on(async { lease.body_mut().next_chunk().await });
            (result, lease)
        });
        let received = lease.body_mut().bytes_received();
        self.final_bytes_received.store(received, Ordering::Release);
        drop(lease);
        match result {
            Ok(Some(chunk)) => {
                let bytes = PyBytes::new(py, &chunk);
                // Not terminal: return body for future reads/trailers.
                Ok(Some(bytes))
            }
            Ok(None) => {
                self.final_complete.store(true, Ordering::Release);
                // Terminal: keep body for `trailers()` (which needs `&mut`).
                Ok(None)
            }
            Err(e) => {
                // The lease has restored the failed body for trailer probing.
                let raw: RawBodyError = e.into();
                Err(raw_body_error_to_pyerr(raw))
            }
        }
    }

    /// Blocking terminal-trailer fetch (GIL released during wait).
    ///
    /// Returns `None` when no trailers were present, or a list of
    /// `(name, value)` text pairs when the peer sent terminal trailers.
    /// Opaque (non-UTF-8) trailer octets are omitted (text-only facade);
    /// the canonical Rust validator remains the authority (denylist +
    /// count/byte limits). Raises `RequestBodyError` on `InvalidTrailers`
    /// and when called before terminal state (`TrailersNotReady`). Use
    /// after `read_chunk()` returns `None`; `read()` drops the body and
    /// `iter_chunks()` moves it into a producer task, so `trailers()`
    /// after either always raises `RequestBodyConsumedError`.
    /// Intended for `asyncio.to_thread` in async handlers.
    fn trailers(&self, py: Python<'_>) -> PyResult<Option<Vec<(String, String)>>> {
        let mut lease =
            RequestBodyLease::take(&self.inner).map_err(request_body_slot_error_to_pyerr)?;
        let handle = self.handle.clone();
        let (result, lease) = py.detach(move || {
            let result = handle.block_on(async { lease.body_mut().trailers().await });
            (result, lease)
        });
        drop(lease);
        // Lease restoration is complete before translating trailers.
        match result {
            Ok(None) => Ok(None),
            Ok(Some(trailers)) => {
                let mut out = Vec::new();
                for field in trailers.iter() {
                    // Text-only: skip opaque values rather than coercing.
                    if let Ok(text) = field.value.to_str() {
                        out.push((field.name.to_string(), text.to_owned()));
                    }
                }
                Ok(Some(out))
            }
            Err(e) => {
                let raw: RawBodyError = e.into();
                Err(raw_body_error_to_pyerr(raw))
            }
        }
    }

    fn __repr__(&self) -> String {
        match self.inner.lock() {
            Ok(guard) => match guard.as_ref() {
                Some(body) => format!(
                    "<RequestBody declared_length={:?} bytes_received={}>",
                    body.declared_length(),
                    body.bytes_received()
                ),
                None => "<RequestBody consumed>".to_string(),
            },
            Err(_) => "<RequestBody lock error>".to_string(),
        }
    }
}

#[cfg(test)]
mod request_body_lease_tests {
    use super::*;
    use std::panic::AssertUnwindSafe;

    fn body_slot() -> Arc<std::sync::Mutex<Option<RequestBody>>> {
        Arc::new(std::sync::Mutex::new(Some(RequestBody::from_bytes(
            Bytes::from_static(b"body"),
            4,
        ))))
    }

    #[test]
    fn request_body_lease_preserves_consumed_error_then_restores_body() {
        let slot = body_slot();
        let lease = RequestBodyLease::take(&slot).expect("first caller takes body");
        let losing_slot = Arc::clone(&slot);
        let (attempt_tx, attempt_rx) = std::sync::mpsc::channel();
        let loser = std::thread::spawn(move || {
            attempt_tx.send(()).expect("main test is waiting");
            RequestBodyLease::take(&losing_slot).err()
        });
        attempt_rx
            .recv()
            .expect("loser attempts while first lease is held");
        assert_eq!(
            loser.join().expect("losing caller returns"),
            Some(RequestBodySlotError::Consumed)
        );
        drop(lease);
        let mut lease = RequestBodyLease::take(&slot).expect("lease restores body");
        assert_eq!(lease.body_mut().declared_length(), Some(4));
    }

    #[test]
    fn request_body_lease_restores_after_panic() {
        let slot = body_slot();
        let panic = std::panic::catch_unwind(AssertUnwindSafe(|| {
            let _lease = RequestBodyLease::take(&slot).expect("lease acquired");
            panic!("simulated body operation panic");
        }));
        assert!(panic.is_err());
        let mut lease = RequestBodyLease::take(&slot).expect("drop guard restores body");
        assert_eq!(lease.body_mut().declared_length(), Some(4));
    }

    #[test]
    fn request_body_poison_keeps_body_distinct_from_consumed() {
        let slot = body_slot();
        let lease = RequestBodyLease::take(&slot).expect("lease acquired");
        let poison_slot = Arc::clone(&slot);
        let panic = std::thread::spawn(move || {
            let _guard = poison_slot.lock().expect("slot lock acquired");
            panic!("poison request-body slot during detached operation");
        });
        assert!(panic.join().is_err());
        drop(lease);
        assert_eq!(
            RequestBodyLease::take(&slot).err(),
            Some(RequestBodySlotError::Poisoned)
        );
        let guard = slot
            .lock()
            .expect_err("poison remains observable")
            .into_inner();
        assert!(guard.is_some(), "poisoned slot retains the request body");
    }
}

// ---------------------------------------------------------------------------
// Python BodyChunkIterator — synchronous iterator over body chunks
// ---------------------------------------------------------------------------

/// Synchronous iterator over request-body chunks.
///
/// Not thread-safe: `__next__` takes `&mut self`, so a concurrent call from
/// another Python thread raises `Already borrowed` rather than corrupting the
/// channel. One consumer per iterator; on a free-threaded interpreter the
/// guard stays structural (the GIL is not involved).
#[pyclass(name = "BodyChunkIterator")]
#[allow(dead_code)]
pub struct PyBodyChunkIterator {
    pub(super) receiver: mpsc::Receiver<Result<Vec<u8>, RawBodyError>>,
    pub(super) final_bytes_received: Arc<AtomicU64>,
}

#[pymethods]
impl PyBodyChunkIterator {
    fn __iter__(slf: Py<Self>) -> Py<Self> {
        slf
    }

    fn __next__<'py>(&mut self, py: Python<'py>) -> PyResult<Py<PyAny>> {
        let result = py.detach(|| self.receiver.blocking_recv());
        match result {
            Some(Ok(data)) => Ok(PyBytes::new(py, &data).into_any().unbind()),
            Some(Err(e)) => Err(raw_body_error_to_pyerr(e)),
            None => Err(pyo3::exceptions::PyStopIteration::new_err(())),
        }
    }

    fn __repr__(&self) -> String {
        "<BodyChunkIterator>".to_string()
    }
}

// ---------------------------------------------------------------------------
// Python Request — request envelope for handler callbacks
// ---------------------------------------------------------------------------
