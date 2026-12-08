use pyo3::prelude::*;
use pyo3::types::{PyList, PyTuple};

use eggserve_primitives::body::{BodyKind as RustBodyKind, BodySource as RustBodySource};
use eggserve_primitives::header_block::HeaderBlock as RustHeaderBlock;
use eggserve_primitives::http::{self, ReadOnlyMethod};
use eggserve_primitives::method::Method as RustMethod;
use eggserve_primitives::policy::{
    DirectoryListingPolicy, DotfilePolicy, StaticPolicy as RustStaticPolicy, SymlinkPolicy,
};
// Plan 221: response planning lives once in `eggserve-static` (Plan 219).
use eggserve_primitives::response::BodyPlan;
use eggserve_primitives::version::HttpVersion as RustHttpVersion;
// Plan 221: static/path/filesystem authority lives once in `eggserve-static`
// (Plan 219). `StaticPolicy` et al. stay primitives-owned (see above).
use eggserve_static::{
    ConfinedPath, PathDotfilePolicy, PathPolicy, PathRejection,
    ResolvedResource as RustResolvedResource, ResourceDeniedReason, SecureRoot as RustSecureRoot,
};

mod registration;
mod server;

// ---------------------------------------------------------------------------
// Exceptions
// ---------------------------------------------------------------------------

pyo3::create_exception!(
    _native,
    EggserveError,
    pyo3::exceptions::PyException,
    "Base exception for eggserve native primitives."
);

pyo3::create_exception!(
    _native,
    PathPolicyError,
    EggserveError,
    "Path validation or confinement error."
);

pyo3::create_exception!(
    _native,
    RequestTargetError,
    EggserveError,
    "Malformed or unsupported request target."
);

pyo3::create_exception!(
    _native,
    SecureRootError,
    EggserveError,
    "Secure root initialization or resolution error."
);

pyo3::create_exception!(
    _native,
    RequestValidationError,
    EggserveError,
    "Request validation error."
);

pyo3::create_exception!(
    _native,
    BodySourceError,
    EggserveError,
    "Body source conversion error."
);

pyo3::create_exception!(
    _native,
    ResponseConstructionError,
    EggserveError,
    "Response construction or validation error."
);

pyo3::create_exception!(
    _native,
    LifecycleError,
    EggserveError,
    "Server lifecycle error (double start, stop before start, etc.)."
);

pyo3::create_exception!(
    _native,
    RequestBodyError,
    EggserveError,
    "Request body consumption error."
);

pyo3::create_exception!(
    _native,
    RequestBodyRejectedError,
    RequestBodyError,
    "Request body rejected by policy."
);

pyo3::create_exception!(
    _native,
    RequestBodyTooLargeError,
    RequestBodyError,
    "Request body too large."
);

pyo3::create_exception!(
    _native,
    RequestBodyTimeoutError,
    RequestBodyError,
    "Request body read timed out."
);

pyo3::create_exception!(
    _native,
    RequestBodyDisconnectedError,
    RequestBodyError,
    "Client disconnected during body read."
);

pyo3::create_exception!(
    _native,
    RequestBodyIncompleteError,
    RequestBodyError,
    "Request body incomplete."
);

pyo3::create_exception!(
    _native,
    RequestBodyConsumedError,
    RequestBodyError,
    "Request body already consumed."
);

pyo3::create_exception!(
    _native,
    RequestBodyCancelledError,
    RequestBodyError,
    "Request body consumption cancelled."
);

pyo3::create_exception!(_native, MethodError, EggserveError, "Invalid HTTP method.");

pyo3::create_exception!(
    _native,
    HttpVersionError,
    EggserveError,
    "Unsupported HTTP version."
);

pyo3::create_exception!(
    _native,
    HeaderError,
    EggserveError,
    "Invalid header name or value."
);

pyo3::create_exception!(
    _native,
    DuplicateHeaderError,
    EggserveError,
    "Duplicate header encountered on unique access."
);

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn path_rejection_code(rejection: &PathRejection) -> &'static str {
    match rejection {
        PathRejection::Empty => "empty_path",
        PathRejection::TooLong => "path_too_long",
        PathRejection::UnsupportedUriForm => "unsupported_uri_form",
        PathRejection::MalformedPercentEncoding => "malformed_percent_encoding",
        PathRejection::InvalidUtf8 => "invalid_utf8",
        PathRejection::NulByte => "nul_byte",
        PathRejection::ControlCharacter => "control_character",
        PathRejection::AbsolutePath => "absolute_path",
        PathRejection::ParentComponent => "traversal_denied",
        PathRejection::CurrentComponent => "current_component",
        PathRejection::SeparatorAmbiguity => "separator_ambiguity",
        PathRejection::DotfileDenied => "dotfile_denied",
        PathRejection::WindowsPrefixDenied => "windows_prefix_denied",
        PathRejection::WindowsReservedNameDenied => "windows_reserved_name_denied",
        PathRejection::WindowsAlternateStreamDenied => "windows_alternate_stream_denied",
        PathRejection::SymlinkDenied => "symlink_denied",
        PathRejection::RootEscapeDenied => "root_escape_denied",
    }
}

fn path_rejection_to_pyerr(rejection: PathRejection) -> PyErr {
    let code = path_rejection_code(&rejection);
    let msg = rejection.to_string();
    match code {
        "traversal_denied"
        | "dotfile_denied"
        | "separator_ambiguity"
        | "empty_path"
        | "unsupported_uri_form"
        | "nul_byte"
        | "control_character"
        | "malformed_percent_encoding" => PathPolicyError::new_err((msg, code)),
        _ => RequestTargetError::new_err((msg, code)),
    }
}

fn io_err_to_pyerr(err: std::io::Error) -> PyErr {
    SecureRootError::new_err((err.to_string(), "io_error"))
}

fn parse_method(method: &str) -> Result<ReadOnlyMethod, PyErr> {
    match method {
        "GET" => Ok(ReadOnlyMethod::Get),
        "HEAD" => Ok(ReadOnlyMethod::Head),
        _ => Err(RequestValidationError::new_err((
            format!("unsupported method: {method}"),
            "method_not_allowed",
        ))),
    }
}

fn headers_from_list(headers: Option<&Bound<'_, PyList>>) -> Result<Vec<(String, String)>, PyErr> {
    match headers {
        None => Ok(Vec::new()),
        Some(list) => {
            let mut result = Vec::with_capacity(list.len());
            for item in list.iter() {
                let pair: (String, String) = item.extract().map_err(|_| {
                    RequestValidationError::new_err((
                        "headers must be a list of (name, value) tuples",
                        "invalid_headers",
                    ))
                })?;
                result.push(pair);
            }
            Ok(result)
        }
    }
}

// ---------------------------------------------------------------------------
// BodySource (Rust wrapper for Python body source)
// ---------------------------------------------------------------------------

const BODY_SOURCE_BUSY_MESSAGE: &str = "body source is currently in use";
const BODY_SOURCE_BUSY_CODE: &str = "body_in_use";

#[derive(Debug, PartialEq, Eq)]
enum BodySlotError {
    Busy,
    Consumed,
    Poisoned,
}

impl BodySlotError {
    fn python_error_parts(self) -> (&'static str, &'static str) {
        match self {
            Self::Busy => (BODY_SOURCE_BUSY_MESSAGE, BODY_SOURCE_BUSY_CODE),
            Self::Consumed => ("body source already consumed", "already_consumed"),
            Self::Poisoned => ("failed to acquire body lock", "lock_error"),
        }
    }
}

fn body_slot_error_to_pyerr(error: BodySlotError) -> PyErr {
    let (message, code) = error.python_error_parts();
    if code == "lock_error" {
        EggserveError::new_err((message, code))
    } else {
        BodySourceError::new_err((message, code))
    }
}

enum BodySlotState {
    Ready(RustBodySource),
    Busy,
    Consumed,
}

#[derive(Clone, Copy)]
enum BodySlotView {
    Ready {
        kind: RustBodyKind,
        length: u64,
        range: Option<(u64, u64)>,
    },
    Busy,
    Consumed,
}

struct BodySlot {
    state: std::sync::Mutex<BodySlotState>,
}

impl BodySlot {
    fn new(body: RustBodySource) -> Self {
        Self {
            state: std::sync::Mutex::new(BodySlotState::Ready(body)),
        }
    }

    fn acquire(self: &std::sync::Arc<Self>) -> Result<BodySlotLease, BodySlotError> {
        let body = {
            let mut state = self.state.lock().map_err(|_| BodySlotError::Poisoned)?;
            match std::mem::replace(&mut *state, BodySlotState::Consumed) {
                BodySlotState::Ready(body) => {
                    *state = BodySlotState::Busy;
                    body
                }
                BodySlotState::Busy => {
                    *state = BodySlotState::Busy;
                    return Err(BodySlotError::Busy);
                }
                BodySlotState::Consumed => {
                    *state = BodySlotState::Consumed;
                    return Err(BodySlotError::Consumed);
                }
            }
        };
        Ok(BodySlotLease {
            slot: std::sync::Arc::clone(self),
            body: Some(body),
        })
    }

    fn view(&self) -> Result<BodySlotView, BodySlotError> {
        let state = self.state.lock().map_err(|_| BodySlotError::Poisoned)?;
        Ok(match &*state {
            BodySlotState::Ready(body) => BodySlotView::Ready {
                kind: body.kind(),
                length: body.len(),
                range: body.range().map(|r| (r.start(), r.end_inclusive())),
            },
            BodySlotState::Busy => BodySlotView::Busy,
            BodySlotState::Consumed => BodySlotView::Consumed,
        })
    }
}

struct BodySlotLease {
    slot: std::sync::Arc<BodySlot>,
    body: Option<RustBodySource>,
}

impl BodySlotLease {
    fn body_mut(&mut self) -> &mut RustBodySource {
        self.body
            .as_mut()
            .expect("body slot lease always owns its body")
    }
}

impl Drop for BodySlotLease {
    fn drop(&mut self) {
        let Some(body) = self.body.take() else {
            return;
        };
        let mut state = match self.slot.state.lock() {
            Ok(state) => state,
            Err(poisoned) => {
                let state = poisoned.into_inner();
                self.slot.state.clear_poison();
                state
            }
        };
        *state = BodySlotState::Ready(body);
    }
}

#[pyclass(name = "BodySource", frozen)]
struct PyBodySource {
    inner: std::sync::Arc<BodySlot>,
}

#[pymethods]
impl PyBodySource {
    /// Returns `busy` while a detached read owns the body; length/range then return `None`.
    #[getter]
    fn kind(&self) -> PyResult<String> {
        let view = self.inner.view().map_err(body_slot_error_to_pyerr)?;
        Ok(match view {
            BodySlotView::Ready { kind, .. } => match kind {
                RustBodyKind::Empty => "empty",
                RustBodyKind::Bytes => "bytes",
                RustBodyKind::FileFull => "file_full",
                RustBodyKind::FileRange => "file_range",
            },
            // Metadata access during a read is nonblocking and consistently
            // reports the slot state instead of waiting or inspecting a moved body.
            BodySlotView::Busy => "busy",
            BodySlotView::Consumed => "consumed",
        }
        .to_string())
    }

    #[getter]
    fn length(&self) -> PyResult<Option<u64>> {
        let view = self.inner.view().map_err(body_slot_error_to_pyerr)?;
        Ok(match view {
            BodySlotView::Ready { length, .. } => Some(length),
            BodySlotView::Busy | BodySlotView::Consumed => None,
        })
    }

    #[getter]
    fn range(&self) -> PyResult<Option<(u64, u64)>> {
        let view = self.inner.view().map_err(body_slot_error_to_pyerr)?;
        Ok(match view {
            BodySlotView::Ready { range, .. } => range,
            BodySlotView::Busy | BodySlotView::Consumed => None,
        })
    }

    fn read_all(&self, py: Python<'_>) -> PyResult<Vec<u8>> {
        let mut lease = self.inner.acquire().map_err(body_slot_error_to_pyerr)?;
        let (result, lease) = py.detach(move || {
            let result = lease.body_mut().read_all();
            (result, lease)
        });
        drop(lease);
        result.map_err(|e| BodySourceError::new_err((e.to_string(), "body_source_error")))
    }

    fn read_range(&self, py: Python<'_>, start: u64, end_inclusive: u64) -> PyResult<Vec<u8>> {
        let mut lease = self.inner.acquire().map_err(body_slot_error_to_pyerr)?;
        let (result, lease) = py.detach(move || {
            let result = lease.body_mut().read_range(start, end_inclusive);
            (result, lease)
        });
        drop(lease);
        result.map_err(|e| BodySourceError::new_err((e.to_string(), "body_source_error")))
    }

    fn __repr__(&self) -> String {
        let Ok(view) = self.inner.view() else {
            return "BodySource(locked)".to_string();
        };
        match view {
            BodySlotView::Ready {
                kind,
                length: _,
                range: Some((start, end_inclusive)),
            } => format!("BodySource(kind={kind:?}, range=({start}..={end_inclusive}))"),
            BodySlotView::Ready {
                kind,
                length,
                range: None,
            } => format!("BodySource(kind={kind:?}, length={length:?})"),
            BodySlotView::Busy => "BodySource(busy)".to_string(),
            BodySlotView::Consumed => "BodySource(consumed)".to_string(),
        }
    }
}

#[cfg(test)]
mod body_slot_tests {
    use super::*;
    use std::panic::AssertUnwindSafe;
    use std::sync::{mpsc, Arc};
    use std::thread;

    fn byte_slot() -> Arc<BodySlot> {
        Arc::new(BodySlot::new(RustBodySource::Bytes(
            b"repeatable body".to_vec(),
        )))
    }

    #[test]
    fn body_slot_concurrent_reader_fails_fast_without_empty_read() {
        let slot = byte_slot();
        let worker_slot = Arc::clone(&slot);
        let (acquired_tx, acquired_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let winner = thread::spawn(move || {
            let mut lease = worker_slot
                .acquire()
                .expect("initial owner acquires ready slot");
            acquired_tx.send(()).expect("main test is waiting");
            release_rx.recv().expect("main test releases owner");
            lease
                .body_mut()
                .read_all()
                .expect("byte body read succeeds")
        });

        acquired_rx.recv().expect("worker owns body slot");
        assert!(matches!(slot.acquire(), Err(BodySlotError::Busy)));
        release_tx.send(()).expect("worker is waiting");
        assert_eq!(winner.join().expect("owner completes"), b"repeatable body");
    }

    #[test]
    fn body_source_busy_error_is_typed_and_has_stable_code() {
        Python::initialize();
        Python::attach(|py| {
            let source = PyBodySource { inner: byte_slot() };
            let lease = source.inner.acquire().expect("test holds the body slot");
            let error = source
                .read_all(py)
                .expect_err("concurrent body read must fail fast");
            assert!(error.is_instance_of::<BodySourceError>(py));
            let args: (String, String) = error
                .value(py)
                .getattr("args")
                .expect("exception args exist")
                .extract()
                .expect("exception carries message and code");
            assert_eq!(args.0, BODY_SOURCE_BUSY_MESSAGE);
            assert_eq!(args.1, "body_in_use");
            assert_eq!(source.kind().expect("busy kind is reported"), "busy");
            assert_eq!(source.length().expect("busy length is nonblocking"), None);
            assert_eq!(source.range().expect("busy range is nonblocking"), None);
            assert_eq!(source.__repr__(), "BodySource(busy)");
            drop(lease);
        });
    }

    #[test]
    fn body_slot_sequential_reads_return_same_bytes() {
        let slot = byte_slot();
        let mut first = slot.acquire().expect("first read acquires slot");
        assert_eq!(first.body_mut().read_all().unwrap(), b"repeatable body");
        drop(first);
        let mut second = slot.acquire().expect("second read reacquires slot");
        assert_eq!(second.body_mut().read_all().unwrap(), b"repeatable body");
    }

    #[test]
    fn body_slot_restores_ready_after_panic() {
        let slot = byte_slot();
        let panic = std::panic::catch_unwind(AssertUnwindSafe(|| {
            let _lease = slot
                .acquire()
                .expect("lease acquired before simulated panic");
            panic!("simulated detached operation panic");
        }));
        assert!(panic.is_err());
        let mut lease = slot.acquire().expect("drop guard restores ready state");
        assert_eq!(lease.body_mut().read_all().unwrap(), b"repeatable body");
    }
}

fn confined_from_components(components: &[String]) -> PyResult<ConfinedPath> {
    if components.is_empty() {
        return ConfinedPath::parse("/", &PathPolicy::default()).map_err(path_rejection_to_pyerr);
    }
    let decoded = format!("/{}", components.join("/"));
    ConfinedPath::parse(&decoded, &PathPolicy::default()).map_err(path_rejection_to_pyerr)
}

// ---------------------------------------------------------------------------
// PathPolicy
// ---------------------------------------------------------------------------

#[pyclass(name = "PathPolicy", frozen)]
struct PyPathPolicy {
    inner: PathPolicy,
}

#[pymethods]
impl PyPathPolicy {
    #[new]
    #[pyo3(signature = (allow_dotfiles=false, reject_backslash=true))]
    fn py_new(allow_dotfiles: bool, reject_backslash: bool) -> Self {
        Self {
            inner: PathPolicy {
                dotfiles: if allow_dotfiles {
                    PathDotfilePolicy::Allow
                } else {
                    PathDotfilePolicy::Denied
                },
                reject_backslash,
            },
        }
    }

    #[getter]
    fn allow_dotfiles(&self) -> bool {
        self.inner.dotfiles == PathDotfilePolicy::Allow
    }

    #[getter]
    fn reject_backslash(&self) -> bool {
        self.inner.reject_backslash
    }

    fn __repr__(&self) -> String {
        format!(
            "PathPolicy(allow_dotfiles={}, reject_backslash={})",
            self.allow_dotfiles(),
            self.reject_backslash()
        )
    }
}

// ---------------------------------------------------------------------------
// StaticPolicy
// ---------------------------------------------------------------------------

#[pyclass(name = "StaticPolicy", frozen)]
struct PyStaticPolicy {
    inner: RustStaticPolicy,
}

#[pymethods]
impl PyStaticPolicy {
    #[new]
    #[pyo3(signature = (directory_listing=false, follow_symlinks=false, allow_dotfiles=false))]
    fn py_new(directory_listing: bool, follow_symlinks: bool, allow_dotfiles: bool) -> Self {
        Self {
            inner: RustStaticPolicy {
                directory_listing: if directory_listing {
                    DirectoryListingPolicy::Enabled
                } else {
                    DirectoryListingPolicy::Disabled
                },
                symlinks: if follow_symlinks {
                    SymlinkPolicy::Follow
                } else {
                    SymlinkPolicy::Denied
                },
                dotfiles: if allow_dotfiles {
                    DotfilePolicy::Serve
                } else {
                    DotfilePolicy::Denied
                },
                // Python stdlib facade keeps standards-compliant defaults:
                // emit both validators. Advanced privacy is Rust-only so the
                // facade does not silently diverge from `http.server` semantics.
                static_metadata: eggserve_primitives::policy::StaticMetadataPolicy::standard(),
            },
        }
    }

    #[getter]
    fn directory_listing(&self) -> bool {
        self.inner.directory_listing == DirectoryListingPolicy::Enabled
    }

    #[getter]
    fn follow_symlinks(&self) -> bool {
        self.inner.symlinks == SymlinkPolicy::Follow
    }

    #[getter]
    fn allow_dotfiles(&self) -> bool {
        self.inner.dotfiles == DotfilePolicy::Serve
    }

    fn __repr__(&self) -> String {
        format!(
            "StaticPolicy(directory_listing={}, follow_symlinks={}, allow_dotfiles={})",
            self.directory_listing(),
            self.follow_symlinks(),
            self.allow_dotfiles()
        )
    }
}

// ---------------------------------------------------------------------------
// RequestTarget
// ---------------------------------------------------------------------------

#[pyclass(name = "RequestTarget", frozen)]
struct PyRequestTarget {
    decoded: String,
    components: Vec<String>,
    confined: ConfinedPath,
}

#[pymethods]
impl PyRequestTarget {
    #[staticmethod]
    #[pyo3(signature = (raw, policy=None))]
    fn parse(raw: &str, policy: Option<&PyPathPolicy>) -> PyResult<Self> {
        let pp = match policy {
            Some(p) => p.inner.clone(),
            None => PathPolicy::default(),
        };
        let confined = ConfinedPath::parse(raw, &pp).map_err(path_rejection_to_pyerr)?;
        Ok(Self {
            decoded: confined.as_str().to_owned(),
            components: confined.components().to_vec(),
            confined,
        })
    }

    #[getter]
    fn decoded_path(&self) -> &str {
        &self.decoded
    }

    #[getter]
    fn components(&self) -> Vec<String> {
        self.components.clone()
    }

    fn __repr__(&self) -> String {
        format!("RequestTarget({:?})", self.decoded)
    }

    fn __str__(&self) -> &str {
        &self.decoded
    }
}

// ---------------------------------------------------------------------------
// SecureRoot
// ---------------------------------------------------------------------------

#[pyclass(name = "SecureRoot", frozen)]
struct PySecureRoot {
    root_path: std::path::PathBuf,
    inner: RustSecureRoot,
}

#[pymethods]
impl PySecureRoot {
    #[new]
    #[pyo3(signature = (path, policy=None))]
    fn py_new(path: &Bound<'_, pyo3::PyAny>, policy: Option<&PyStaticPolicy>) -> PyResult<Self> {
        let path_buf: std::path::PathBuf = path.extract()?;
        let static_policy = policy
            .map(|p| p.inner.clone())
            .unwrap_or_else(RustStaticPolicy::safe_default);
        let root = RustSecureRoot::new(&path_buf, static_policy).map_err(io_err_to_pyerr)?;
        let root_path = root.root_path().to_path_buf();
        Ok(Self {
            root_path,
            inner: root,
        })
    }

    #[getter]
    fn policy(&self) -> PyStaticPolicy {
        PyStaticPolicy {
            inner: self.inner.policy().clone(),
        }
    }

    fn resolve(&self, target: &PyRequestTarget) -> PyResult<PyResolvedResource> {
        let result = self.inner.resolve(&target.confined);
        Ok(PyResolvedResource::from_rust(result, &self.inner))
    }

    #[pyo3(signature = (raw_path, path_policy=None))]
    fn resolve_path(
        &self,
        raw_path: &str,
        path_policy: Option<&PyPathPolicy>,
    ) -> PyResult<PyResolvedResource> {
        let result = match path_policy {
            Some(pp) => {
                let confined =
                    ConfinedPath::parse(raw_path, &pp.inner).map_err(path_rejection_to_pyerr)?;
                self.inner.resolve(&confined)
            }
            None => self
                .inner
                .resolve_uri(raw_path)
                .map_err(path_rejection_to_pyerr)?,
        };
        Ok(PyResolvedResource::from_rust(result, &self.inner))
    }

    fn __repr__(&self) -> String {
        format!("SecureRoot({:?})", self.root_path)
    }
}

// ---------------------------------------------------------------------------
// ResolvedResource
// ---------------------------------------------------------------------------

#[pyclass(name = "ResolvedResource", frozen)]
struct PyResolvedResource {
    kind: String,
    file_data: Option<PyResolvedFileData>,
    dir_components: Option<Vec<String>>,
    denied_reason_msg: Option<String>,
    denied_code: Option<String>,
    error_msg: Option<String>,
    secure_root: Option<std::sync::Arc<RustSecureRoot>>,
}

struct PyResolvedFileData {
    file: std::sync::Mutex<Option<std::fs::File>>,
    metadata: std::fs::Metadata,
    components: Vec<String>,
    content_type: String,
}

#[pymethods]
impl PyResolvedResource {
    #[getter]
    fn kind(&self) -> &str {
        &self.kind
    }

    #[getter]
    fn is_file(&self) -> bool {
        self.kind == "file"
    }

    #[getter]
    fn is_directory(&self) -> bool {
        self.kind == "directory"
    }

    #[getter]
    fn is_not_found(&self) -> bool {
        self.kind == "not_found"
    }

    #[getter]
    fn is_denied(&self) -> bool {
        self.kind == "denied"
    }

    #[getter]
    fn is_error(&self) -> bool {
        self.kind == "error"
    }

    #[getter]
    fn file(&self) -> PyResult<PyResolvedFile> {
        match &self.file_data {
            Some(fd) => {
                let file_handle = fd
                    .file
                    .lock()
                    .map_err(|_| {
                        EggserveError::new_err(("failed to acquire file lock", "lock_error"))
                    })?
                    .take();
                Ok(PyResolvedFile {
                    file: std::sync::Mutex::new(file_handle),
                    metadata: fd.metadata.clone(),
                    components: fd.components.clone(),
                    content_type: fd.content_type.clone(),
                })
            }
            None => Err(EggserveError::new_err((
                "resource is not a file",
                "not_a_file",
            ))),
        }
    }

    #[getter]
    fn directory(&self) -> PyResult<PyResolvedDirectory> {
        match (&self.dir_components, &self.secure_root) {
            (Some(comps), Some(root)) => Ok(PyResolvedDirectory {
                components: comps.clone(),
                root: std::sync::Arc::clone(root),
            }),
            _ => Err(EggserveError::new_err((
                "resource is not a directory",
                "not_a_directory",
            ))),
        }
    }

    #[getter]
    fn denied_reason(&self) -> PyResult<(&str, &str)> {
        match (&self.denied_reason_msg, &self.denied_code) {
            (Some(reason), Some(code)) => Ok((reason.as_str(), code.as_str())),
            _ => Err(EggserveError::new_err((
                "resource is not denied",
                "not_denied",
            ))),
        }
    }

    fn __repr__(&self) -> String {
        match self.kind.as_str() {
            "file" => "ResolvedResource(kind='file')".to_string(),
            "directory" => "ResolvedResource(kind='directory')".to_string(),
            "not_found" => "ResolvedResource(kind='not_found')".to_string(),
            "denied" => format!(
                "ResolvedResource(kind='denied', reason={:?})",
                self.denied_reason_msg.as_deref().unwrap_or("")
            ),
            "error" => format!(
                "ResolvedResource(kind='error', error={:?})",
                self.error_msg.as_deref().unwrap_or("")
            ),
            _ => "ResolvedResource(kind='?')".to_string(),
        }
    }
}

impl PyResolvedResource {
    fn from_rust(resource: RustResolvedResource, root: &RustSecureRoot) -> Self {
        match resource {
            RustResolvedResource::File(f) => {
                let ct = f.content_type().to_string();
                let comps = f.safe_relative_components().to_vec();
                let (file_handle, metadata) = f.into_parts();
                Self {
                    kind: "file".to_string(),
                    file_data: Some(PyResolvedFileData {
                        file: std::sync::Mutex::new(Some(file_handle)),
                        metadata,
                        components: comps,
                        content_type: ct,
                    }),
                    dir_components: None,
                    denied_reason_msg: None,
                    denied_code: None,
                    error_msg: None,
                    secure_root: None,
                }
            }
            RustResolvedResource::Directory(d) => Self {
                kind: "directory".to_string(),
                file_data: None,
                dir_components: Some(d.components().to_vec()),
                denied_reason_msg: None,
                denied_code: None,
                error_msg: None,
                secure_root: Some(std::sync::Arc::new(root.clone())),
            },
            RustResolvedResource::NotFound => Self {
                kind: "not_found".to_string(),
                file_data: None,
                dir_components: None,
                denied_reason_msg: None,
                denied_code: None,
                error_msg: None,
                secure_root: None,
            },
            RustResolvedResource::Denied(reason) => {
                let (msg, code) = match &reason {
                    ResourceDeniedReason::SymlinkDenied => {
                        ("symlink denied".to_string(), "symlink_denied".to_string())
                    }
                    ResourceDeniedReason::DotfileDenied => {
                        ("dotfile denied".to_string(), "dotfile_denied".to_string())
                    }
                    ResourceDeniedReason::RootEscapeDenied => (
                        "root escape denied".to_string(),
                        "root_escape_denied".to_string(),
                    ),
                    ResourceDeniedReason::PolicyDenied(inner) => {
                        (inner.to_string(), path_rejection_code(inner).to_string())
                    }
                };
                Self {
                    kind: "denied".to_string(),
                    file_data: None,
                    dir_components: None,
                    denied_reason_msg: Some(msg),
                    denied_code: Some(code),
                    error_msg: None,
                    secure_root: None,
                }
            }
            RustResolvedResource::IoError(error) => Self {
                kind: "error".to_string(),
                file_data: None,
                dir_components: None,
                denied_reason_msg: None,
                denied_code: None,
                error_msg: Some(error.to_string()),
                secure_root: None,
            },
        }
    }
}

// ---------------------------------------------------------------------------
// ResolvedFile
// ---------------------------------------------------------------------------

#[pyclass(name = "ResolvedFile", frozen)]
struct PyResolvedFile {
    file: std::sync::Mutex<Option<std::fs::File>>,
    metadata: std::fs::Metadata,
    components: Vec<String>,
    content_type: String,
}

#[pymethods]
impl PyResolvedFile {
    #[getter]
    fn length(&self) -> u64 {
        self.metadata.len()
    }

    #[getter]
    fn modified(&self) -> Option<f64> {
        self.metadata
            .modified()
            .ok()
            .map(|t| match t.duration_since(std::time::UNIX_EPOCH) {
                Ok(elapsed) => elapsed.as_secs_f64(),
                Err(err) => -err.duration().as_secs_f64(),
            })
    }

    #[getter]
    fn content_type(&self) -> &str {
        &self.content_type
    }

    #[getter]
    fn safe_relative_components(&self) -> Vec<String> {
        self.components.clone()
    }

    #[pyo3(signature = (method="GET", headers=None))]
    fn plan_response(
        &self,
        _py: Python<'_>,
        method: &str,
        headers: Option<&Bound<'_, PyList>>,
    ) -> PyResult<PyResponsePlan> {
        let hdrs = headers_from_list(headers)?;
        let ro = parse_method(method)?;

        let mut if_match: Option<String> = None;
        let mut if_unmodified_since: Option<String> = None;
        let mut if_none_match: Option<String> = None;
        let mut if_modified_since: Option<String> = None;
        let mut range_header: Option<String> = None;
        let mut if_range: Option<String> = None;

        for (name, value) in &hdrs {
            match name.to_lowercase().as_str() {
                "if-match" => if_match = Some(value.clone()),
                "if-unmodified-since" => if_unmodified_since = Some(value.clone()),
                "if-none-match" => if_none_match = Some(value.clone()),
                "if-modified-since" => if_modified_since = Some(value.clone()),
                "range" => range_header = Some(value.clone()),
                "if-range" => if_range = Some(value.clone()),
                _ => {}
            }
        }

        let plan = eggserve_static::plan_file_response_with_preconditions(
            ro,
            &self.metadata,
            &self.content_type,
            if_match.as_deref(),
            if_unmodified_since.as_deref(),
            if_none_match.as_deref(),
            if_modified_since.as_deref(),
            range_header.as_deref(),
            if_range.as_deref(),
        );
        Ok(PyResponsePlan { inner: plan })
    }

    #[pyo3(signature = (method="GET", headers=None))]
    fn plan_conditional_response(
        &self,
        _py: Python<'_>,
        method: &str,
        headers: Option<&Bound<'_, PyList>>,
    ) -> PyResult<PyResponsePlan> {
        let hdrs = headers_from_list(headers)?;
        let ro = parse_method(method)?;

        let mut if_match: Option<String> = None;
        let mut if_unmodified_since: Option<String> = None;
        let mut if_none_match: Option<String> = None;
        let mut if_modified_since: Option<String> = None;
        let mut range_header: Option<String> = None;
        let mut if_range: Option<String> = None;

        for (name, value) in &hdrs {
            match name.to_lowercase().as_str() {
                "if-match" => if_match = Some(value.clone()),
                "if-unmodified-since" => if_unmodified_since = Some(value.clone()),
                "if-none-match" => if_none_match = Some(value.clone()),
                "if-modified-since" => if_modified_since = Some(value.clone()),
                "range" => range_header = Some(value.clone()),
                "if-range" => if_range = Some(value.clone()),
                _ => {}
            }
        }

        let plan = eggserve_static::plan_file_response_with_preconditions(
            ro,
            &self.metadata,
            &self.content_type,
            if_match.as_deref(),
            if_unmodified_since.as_deref(),
            if_none_match.as_deref(),
            if_modified_since.as_deref(),
            range_header.as_deref(),
            if_range.as_deref(),
        );
        Ok(PyResponsePlan { inner: plan })
    }

    fn __repr__(&self) -> String {
        format!(
            "ResolvedFile(length={}, content_type={:?})",
            self.metadata.len(),
            self.content_type
        )
    }

    #[pyo3(signature = (plan,))]
    fn body_for_plan(&self, _py: Python<'_>, plan: &PyResponsePlan) -> PyResult<PyBodySource> {
        let mut file_guard = self
            .file
            .lock()
            .map_err(|_| EggserveError::new_err(("failed to acquire file lock", "lock_error")))?;
        let file = file_guard.take().ok_or_else(|| {
            BodySourceError::new_err(("resolved file already consumed", "already_consumed"))
        })?;
        drop(file_guard);

        let resolved_file = eggserve_static::ResolvedFile::from_parts(
            file,
            self.metadata.clone(),
            self.components.clone(),
        );
        let body_source = resolved_file
            .into_body(&plan.inner)
            .map_err(|e| BodySourceError::new_err((e.to_string(), "body_source_error")))?;
        Ok(PyBodySource {
            inner: std::sync::Arc::new(BodySlot::new(body_source)),
        })
    }
}

// ---------------------------------------------------------------------------
// ResolvedDirectory
// ---------------------------------------------------------------------------

#[pyclass(name = "ResolvedDirectory", frozen)]
struct PyResolvedDirectory {
    components: Vec<String>,
    root: std::sync::Arc<RustSecureRoot>,
}

#[pymethods]
impl PyResolvedDirectory {
    #[getter]
    fn safe_relative_components(&self) -> Vec<String> {
        self.components.clone()
    }

    fn list(&self) -> PyResult<Py<PyAny>> {
        Python::attach(|py| {
            let confined = confined_from_components(&self.components)?;
            let result = self.root.resolve(&confined);
            match result {
                RustResolvedResource::Directory(dir) => {
                    let entries = dir
                        .list(
                            self.root.as_ref(),
                            eggserve_static::DEFAULT_MAX_LISTING_ENTRIES,
                        )
                        .map_err(io_err_to_pyerr)?;
                    let py_list = PyList::empty(py);
                    for entry in &entries {
                        let name_obj: Py<PyAny> =
                            entry.name.as_str().into_pyobject(py)?.into_any().unbind();
                        let flag_obj: Py<PyAny> = entry
                            .is_dir
                            .into_pyobject(py)?
                            .to_owned()
                            .into_any()
                            .unbind();
                        let tup = PyTuple::new(py, [name_obj, flag_obj])?;
                        py_list.append(tup)?;
                    }
                    Ok(py_list.into_any().unbind())
                }
                _ => Err(SecureRootError::new_err((
                    "path does not resolve to a directory",
                    "not_a_directory",
                ))),
            }
        })
    }

    fn resolve_child(&self, child: &str) -> PyResult<PyResolvedResource> {
        Python::attach(|_py| {
            let confined = confined_from_components(&self.components)?;
            let result = self.root.resolve(&confined);
            match result {
                RustResolvedResource::Directory(dir) => {
                    let child_result = dir.resolve_child(child, self.root.as_ref());
                    Ok(PyResolvedResource::from_rust(
                        child_result,
                        self.root.as_ref(),
                    ))
                }
                _ => Err(SecureRootError::new_err((
                    "path does not resolve to a directory",
                    "not_a_directory",
                ))),
            }
        })
    }

    fn __repr__(&self) -> String {
        format!("ResolvedDirectory(components={:?})", self.components)
    }
}

// ---------------------------------------------------------------------------
// Standalone functions
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(name = "validate_method")]
#[pyo3(signature = (method,))]
fn validate_method_fn(method: &str) -> PyResult<String> {
    let ro = parse_method(method)?;
    Ok(ro.as_str().to_string())
}

#[pyfunction]
#[pyo3(name = "validate_request_body")]
#[pyo3(signature = (content_length=None, transfer_encoding=None, max_body_bytes=0))]
fn validate_request_body_fn(
    content_length: Option<&str>,
    transfer_encoding: Option<&str>,
    max_body_bytes: u64,
) -> PyResult<()> {
    http::validate_request_body(content_length, transfer_encoding, max_body_bytes)
        .map_err(|e| RequestValidationError::new_err((e.to_string(), "body_validation_error")))
}

#[pyfunction]
#[pyo3(name = "validate_request_target")]
#[pyo3(signature = (target,))]
fn validate_request_target_fn(target: &str) -> PyResult<()> {
    http::validate_request_target(target)
        .map_err(|e| RequestValidationError::new_err((e.to_string(), "invalid_request_target")))
}

#[pyfunction]
#[pyo3(name = "generate_etag")]
fn generate_etag_fn(py: Python<'_>, file: &PyResolvedFile) -> PyResult<Py<PyAny>> {
    match eggserve_static::generate_etag(&file.metadata) {
        Some(etag) => Ok(etag.into_pyobject(py)?.into_any().unbind()),
        None => Ok(py.None()),
    }
}

/// Validate trailer fields without changing the synchronous facade.
///
/// Text-only, bounded projection for `eggserve.lowlevel` (Plan 198 Track H):
/// takes a list of `(name, value)` string tuples, validates via the single
/// canonical `Trailers` validator (denylist + count/byte limits, default
/// limits), and raises `HeaderError`/`ValueError` on failure. Opaque
/// (non-UTF-8) trailer octets remain Rust-only; Python conversion never coerces
/// them. Async event naming belongs to Plan 204/downstream mapping.
#[pyfunction]
#[pyo3(name = "validate_trailers")]
#[pyo3(signature = (fields,))]
fn validate_trailers_fn(fields: Vec<(String, String)>) -> PyResult<()> {
    use eggserve_primitives::header_block::HeaderBlock;
    use eggserve_primitives::trailers::{TrailerLimits, Trailers};
    let mut block = HeaderBlock::new();
    for (name, value) in fields {
        block
            .push_str(name, value)
            .map_err(|e| HeaderError::new_err((e.to_string(), "invalid_header")))?;
    }
    Trailers::with_limits(block, &TrailerLimits::default()).map_err(|e| {
        // Forbidden/oversized trailers map to ValueError with sanitized text;
        // header-syntax failures already mapped above.
        pyo3::exceptions::PyValueError::new_err((e.to_string(), "invalid_trailers"))
    })?;
    Ok(())
}

/// Validate an interim (1xx) status + headers without emitting.
///
/// Bounded, text-only projection for `eggserve.lowlevel`: validates `status`
/// is 1xx (no 101), strips hop-by-hop, rejects framing, enforces count/byte
/// bounds via a one-shot `InterimSender` with default limits. Raises
/// `ValueError` on failure. Wire emission stays runtime-owned; this helper
/// only proves the capability projects without changing the synchronous
/// `http.server` compatibility surface.
#[pyfunction]
#[pyo3(name = "validate_interim")]
#[pyo3(signature = (status, fields=None))]
fn validate_interim_fn(status: u16, fields: Option<Vec<(String, String)>>) -> PyResult<()> {
    use eggserve_primitives::canonical::StatusCode;
    use eggserve_primitives::header_block::HeaderBlock;
    use eggserve_primitives::interim::InterimSender;
    use eggserve_primitives::version::HttpVersion;
    let code = StatusCode::new(status)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let mut block = HeaderBlock::new();
    for (name, value) in fields.unwrap_or_default() {
        block
            .push_str(name, value)
            .map_err(|e| HeaderError::new_err((e.to_string(), "invalid_header")))?;
    }
    let sender = InterimSender::new(HttpVersion::Http11);
    sender
        .send(code, block)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err((e.to_string(), "invalid_interim")))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Module
// ---------------------------------------------------------------------------

use eggserve_primitives::response::StaticResponsePlan;

// ---------------------------------------------------------------------------
// ResponsePlan (Rust wrapper for Python ResponsePlan)
// ---------------------------------------------------------------------------

#[pyclass(name = "ResponsePlan", frozen)]
#[allow(dead_code)]
struct PyResponsePlan {
    inner: StaticResponsePlan,
}

#[pymethods]
#[allow(dead_code)]
impl PyResponsePlan {
    #[getter]
    fn status(&self) -> u16 {
        self.inner.status_code()
    }

    #[getter]
    fn headers(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let list = pyo3::types::PyList::empty(py);
        for h in self.inner.headers.iter() {
            let tup = pyo3::types::PyTuple::new(py, [h.name.as_str(), h.value.as_str()])?;
            list.append(tup)?;
        }
        Ok(list.into_any().unbind())
    }

    #[getter]
    fn body_kind(&self) -> &str {
        match &self.inner.body {
            BodyPlan::Empty => "empty",
            BodyPlan::FullBytes(_) => "bytes",
            BodyPlan::FileFull => "file_full",
            BodyPlan::FileRange { .. } => "file_range",
        }
    }

    #[getter]
    fn range(&self) -> Option<(u64, u64)> {
        match &self.inner.body {
            BodyPlan::FileRange {
                start,
                end_inclusive,
            } => Some((*start, *end_inclusive)),
            _ => None,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "ResponsePlan(status={}, body_kind={:?})",
            self.inner.status_code(),
            self.body_kind()
        )
    }
}

// ---------------------------------------------------------------------------
// Method (canonical HTTP method)
// ---------------------------------------------------------------------------

#[pyclass(name = "Method", frozen, from_py_object)]
#[derive(Debug, Clone)]
struct PyMethod {
    inner: RustMethod,
}

#[pymethods]
impl PyMethod {
    #[new]
    fn py_new(value: &str) -> PyResult<Self> {
        let inner = RustMethod::new(value)
            .map_err(|e| MethodError::new_err((e.to_string(), "invalid_method")))?;
        Ok(Self { inner })
    }

    #[staticmethod]
    fn get() -> Self {
        Self {
            inner: RustMethod::get(),
        }
    }

    #[staticmethod]
    fn head() -> Self {
        Self {
            inner: RustMethod::head(),
        }
    }

    #[staticmethod]
    fn post() -> Self {
        Self {
            inner: RustMethod::post(),
        }
    }

    #[staticmethod]
    fn put() -> Self {
        Self {
            inner: RustMethod::put(),
        }
    }

    #[staticmethod]
    fn delete() -> Self {
        Self {
            inner: RustMethod::delete(),
        }
    }

    #[staticmethod]
    fn patch() -> Self {
        Self {
            inner: RustMethod::patch(),
        }
    }

    #[getter]
    fn as_str(&self) -> &str {
        self.inner.as_str()
    }

    #[getter]
    fn is_safe(&self) -> bool {
        self.inner.is_safe()
    }

    #[getter]
    fn is_idempotent(&self) -> bool {
        self.inner.is_idempotent()
    }

    #[getter]
    fn permits_static_resolution(&self) -> bool {
        self.inner.permits_static_resolution()
    }

    fn __str__(&self) -> &str {
        self.inner.as_str()
    }

    fn __repr__(&self) -> String {
        format!("Method({:?})", self.inner.as_str())
    }

    fn __eq__(&self, other: &PyMethod) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.inner.hash(&mut hasher);
        hasher.finish()
    }
}

// ---------------------------------------------------------------------------
// HttpVersion (canonical HTTP version)
// ---------------------------------------------------------------------------

// `PyHttpVersion` is deliberately `Clone` but not `Copy`: the
// `from_py_object` derive generates a `.clone()` call on the extracted value,
// and clippy's `clone_on_copy` rejects that generated call on a `Copy` type.
// The trait is not needed by any caller, and dropping it keeps the derive's
// expansion lint-clean without a blanket allow.
#[pyclass(name = "HttpVersion", frozen, from_py_object)]
#[derive(Debug, Clone)]
struct PyHttpVersion {
    inner: RustHttpVersion,
}

#[pymethods]
impl PyHttpVersion {
    #[new]
    fn py_new(value: &str) -> PyResult<Self> {
        let inner = RustHttpVersion::parse(value)
            .map_err(|e| HttpVersionError::new_err((e.to_string(), "unsupported_version")))?;
        Ok(Self { inner })
    }

    #[staticmethod]
    fn http10() -> Self {
        Self {
            inner: RustHttpVersion::Http10,
        }
    }

    #[staticmethod]
    fn http11() -> Self {
        Self {
            inner: RustHttpVersion::Http11,
        }
    }

    #[getter]
    fn major(&self) -> u8 {
        self.inner.major()
    }

    #[getter]
    fn minor(&self) -> u8 {
        self.inner.minor()
    }

    fn __str__(&self) -> &str {
        self.inner.as_str()
    }

    fn __repr__(&self) -> String {
        format!("HttpVersion({:?})", self.inner.as_str())
    }

    fn __eq__(&self, other: &PyHttpVersion) -> bool {
        self.inner == other.inner
    }

    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.inner.hash(&mut hasher);
        hasher.finish()
    }
}

// ---------------------------------------------------------------------------
// HeaderBlock (duplicate-preserving headers)
// ---------------------------------------------------------------------------

#[pyclass(name = "HeaderBlock", frozen, from_py_object)]
#[derive(Debug, Clone)]
struct PyHeaderBlock {
    inner: RustHeaderBlock,
}

#[pymethods]
impl PyHeaderBlock {
    #[new]
    #[pyo3(signature = (fields=None))]
    fn py_new(fields: Option<Vec<(String, String)>>) -> PyResult<Self> {
        let mut inner = RustHeaderBlock::new();
        if let Some(fields) = fields {
            for (name, value) in fields {
                inner
                    .push_str(name, value)
                    .map_err(|e| HeaderError::new_err((e.to_string(), "invalid_header")))?;
            }
        }
        Ok(Self { inner })
    }

    #[getter]
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    #[getter]
    fn len(&self) -> usize {
        self.inner.len()
    }

    fn get_first(&self, name: &str) -> Option<String> {
        // Text-only facade: opaque (non-UTF-8) values are not representable
        // as Python `str` and are treated as absent rather than coerced.
        self.inner
            .get_first(name)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_owned())
    }

    fn get_all(&self, name: &str) -> Vec<String> {
        self.inner
            .get_all(name)
            .into_iter()
            .filter_map(|v| v.to_str().ok())
            .map(|s| s.to_owned())
            .collect()
    }

    fn get_unique(&self, name: &str) -> PyResult<Option<String>> {
        match self.inner.get_unique(name) {
            Ok(opt) => Ok(opt.and_then(|v| v.to_str().ok()).map(|s| s.to_owned())),
            Err(e) => Err(DuplicateHeaderError::new_err((
                e.to_string(),
                e.name().to_string(),
                e.count(),
            ))),
        }
    }

    fn contains(&self, name: &str) -> bool {
        self.inner.contains(name)
    }

    fn iter(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let list = pyo3::types::PyList::empty(py);
        for field in self.inner.iter() {
            // Skip opaque values: this stdlib-shaped surface is text-only.
            let Ok(value) = field.value.to_str() else {
                continue;
            };
            let tup = pyo3::types::PyTuple::new(py, [field.name.as_str(), value])?;
            list.append(tup)?;
        }
        Ok(list.into_any().unbind())
    }

    fn __len__(&self) -> usize {
        self.inner.len()
    }

    fn __iter__<'py>(slf: Py<Self>, py: Python<'py>) -> PyResult<Py<PyAny>> {
        let list = pyo3::types::PyList::empty(py);
        let borrowed = slf.borrow(py);
        for field in borrowed.inner.iter() {
            let Ok(value) = field.value.to_str() else {
                continue;
            };
            let tup = pyo3::types::PyTuple::new(py, [field.name.as_str(), value])?;
            list.append(tup)?;
        }
        Ok(list.into_any().unbind())
    }

    fn __repr__(&self) -> String {
        format!("HeaderBlock(len={})", self.inner.len())
    }
}

// ---------------------------------------------------------------------------
// ConnectionInfo (connection metadata)
// ---------------------------------------------------------------------------

#[pyclass(name = "ConnectionInfo", frozen, from_py_object)]
#[derive(Debug, Clone)]
struct PyConnectionInfo {
    local_addr: Option<String>,
    remote_addr: Option<String>,
    scheme: String,
    tls_protocol_version: Option<String>,
    tls_server_name: Option<String>,
}

#[pymethods]
impl PyConnectionInfo {
    #[new]
    #[pyo3(signature = (local_addr=None, remote_addr=None, scheme="http", tls_protocol_version=None, tls_server_name=None))]
    fn py_new(
        local_addr: Option<&str>,
        remote_addr: Option<&str>,
        scheme: &str,
        tls_protocol_version: Option<String>,
        tls_server_name: Option<String>,
    ) -> PyResult<Self> {
        if scheme != "http" && scheme != "https" {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "scheme must be 'http' or 'https'",
            ));
        }
        Ok(Self {
            local_addr: local_addr.map(|s| s.to_string()),
            remote_addr: remote_addr.map(|s| s.to_string()),
            scheme: scheme.to_string(),
            tls_protocol_version,
            tls_server_name,
        })
    }

    #[getter]
    fn local_addr(&self) -> Option<&str> {
        self.local_addr.as_deref()
    }

    #[getter]
    fn remote_addr(&self) -> Option<&str> {
        self.remote_addr.as_deref()
    }

    #[getter]
    fn scheme(&self) -> &str {
        &self.scheme
    }

    #[getter]
    fn is_tls(&self) -> bool {
        self.tls_protocol_version.is_some() || self.tls_server_name.is_some()
    }

    #[getter]
    fn tls_protocol_version(&self) -> Option<&str> {
        self.tls_protocol_version.as_deref()
    }

    #[getter]
    fn tls_server_name(&self) -> Option<&str> {
        self.tls_server_name.as_deref()
    }

    fn __repr__(&self) -> String {
        format!(
            "ConnectionInfo(local_addr={:?}, remote_addr={:?}, scheme={:?}, is_tls={})",
            self.local_addr,
            self.remote_addr,
            self.scheme,
            self.is_tls()
        )
    }
}

// ---------------------------------------------------------------------------
// CanonicalRequest (canonical HTTP request head for Python)
// ---------------------------------------------------------------------------

#[pyclass(name = "CanonicalRequest", frozen, from_py_object)]
#[derive(Debug, Clone)]
struct PyCanonicalRequest {
    method: String,
    path: String,
    query: Option<String>,
    version: String,
    headers: Vec<(String, String)>,
    remote_addr: Option<String>,
    local_addr: Option<String>,
    scheme: String,
}

#[pymethods]
impl PyCanonicalRequest {
    #[new]
    #[pyo3(signature = (method, path, version="HTTP/1.1", headers=None, query=None, remote_addr=None, local_addr=None, scheme="http"))]
    // The parameter list is the Python-visible constructor signature. Grouping
    // the optional arguments into an options object would change that public
    // API, so the arity is fixed and the lint is silenced at this one site.
    #[allow(clippy::too_many_arguments)]
    fn py_new(
        method: &str,
        path: &str,
        version: &str,
        headers: Option<Vec<(String, String)>>,
        query: Option<String>,
        remote_addr: Option<String>,
        local_addr: Option<String>,
        scheme: &str,
    ) -> PyResult<Self> {
        // Validate method
        let _ = RustMethod::new(method)
            .map_err(|e| MethodError::new_err((e.to_string(), "invalid_method")))?;
        // Validate version
        let _ = RustHttpVersion::parse(version)
            .map_err(|e| HttpVersionError::new_err((e.to_string(), "unsupported_version")))?;
        // Validate path starts with /
        if !path.starts_with('/') {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "path must start with '/'",
            ));
        }

        Ok(Self {
            method: method.to_string(),
            path: path.to_string(),
            query,
            version: version.to_string(),
            headers: headers.unwrap_or_default(),
            remote_addr,
            local_addr,
            scheme: scheme.to_string(),
        })
    }

    #[getter]
    fn method(&self) -> &str {
        &self.method
    }

    #[getter]
    fn path(&self) -> &str {
        &self.path
    }

    #[getter]
    fn query(&self) -> Option<&str> {
        self.query.as_deref()
    }

    #[getter]
    fn version(&self) -> &str {
        &self.version
    }

    #[getter]
    fn headers(&self) -> Vec<(String, String)> {
        self.headers.clone()
    }

    #[getter]
    fn remote_addr(&self) -> Option<&str> {
        self.remote_addr.as_deref()
    }

    #[getter]
    fn local_addr(&self) -> Option<&str> {
        self.local_addr.as_deref()
    }

    #[getter]
    fn scheme(&self) -> &str {
        &self.scheme
    }

    #[getter]
    fn is_head(&self) -> bool {
        self.method == "HEAD"
    }

    #[getter]
    fn is_get(&self) -> bool {
        self.method == "GET"
    }

    fn header_block(&self) -> PyResult<PyHeaderBlock> {
        let mut inner = RustHeaderBlock::new();
        for (name, value) in &self.headers {
            inner
                .push_str(name.as_str(), value.as_str())
                .map_err(|e| HeaderError::new_err((e.to_string(), "invalid_header")))?;
        }
        Ok(PyHeaderBlock { inner })
    }

    fn __repr__(&self) -> String {
        format!(
            "CanonicalRequest(method={:?}, path={:?}, version={:?})",
            self.method, self.path, self.version
        )
    }
}

// ---------------------------------------------------------------------------
// Standalone functions (continued)
// ---------------------------------------------------------------------------

#[pyfunction]
#[pyo3(name = "parse_method")]
fn parse_method_fn(value: &str) -> PyResult<PyMethod> {
    PyMethod::py_new(value)
}

#[pyfunction]
#[pyo3(name = "parse_http_version")]
fn parse_http_version_fn(value: &str) -> PyResult<PyHttpVersion> {
    PyHttpVersion::py_new(value)
}

#[pyfunction]
#[pyo3(name = "_run_cli")]
#[pyo3(signature = (argv,))]
fn run_cli_fn(py: Python<'_>, argv: Vec<String>) -> i32 {
    py.detach(|| eggserve_bin::run_cli(argv))
}

/// Native extension module (`eggserve._native`).
///
/// The free-threading declaration is explicit. PyO3 >= 0.28 emits
/// `Py_MOD_GIL_NOT_USED` for a `#[pymodule]` without `gil_used`, and Plan 333
/// qualifies that promise for CPython 3.14t on Linux x86_64 (glibc), macOS
/// arm64, and Windows x86_64 only. On a GIL-enabled interpreter the attribute
/// is a no-op; it never re-enables a disabled GIL.
#[pymodule(gil_used = false)]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    registration::register(m)
}
