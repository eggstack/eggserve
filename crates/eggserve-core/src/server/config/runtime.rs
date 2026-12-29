//! Shared runtime configuration authority (Plan 206 Track E).
//!
//! Owns [`RuntimeConfig`] (single validation authority delegating shared
//! checks to `crate::runtime_limits` plus protocol-owned validators) and
//! the `from_shared_runtime` projection. Protocol modules own only their
//! fields/defaults/validation; no new knobs are added by the split.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

#[cfg(feature = "http2")]
use super::http2::Http2Config;
#[cfg(feature = "http3")]
use super::http3::Http3Config;
use super::RuntimeConfigBuilder;

/// Transport-level runtime configuration.
///
/// All fields have safe defaults that match or strengthen the CLI defaults.
/// Configuration validation occurs at construction time via the builder.
///
/// # Examples
///
/// ```no_run
/// use eggserve_core::server::RuntimeConfig;
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
///
/// let config = RuntimeConfig::builder()
///     .bind("127.0.0.1:8000".parse().unwrap())
///     .max_connections(128)
///     .build()?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct RuntimeConfig {
    /// Address to bind the listener to.
    pub bind: SocketAddr,
    /// Maximum concurrent connections. Default: 64.
    pub max_connections: usize,
    /// Maximum concurrent file-stream responses. Default: 32.
    pub max_file_streams: usize,
    /// File streaming read chunk size. Default: 128 KiB.
    pub stream_chunk_size: usize,
    /// Timeout for reading request headers. Default: 10s.
    pub header_read_timeout: Duration,
    /// Timeout for a TLS handshake. Default: 10s.
    pub tls_handshake_timeout: Duration,
    /// Timeout wrapping the entire Hyper connection future. Default: 60s.
    ///
    /// This is a maximum connection lifetime: the budget is shared across
    /// all requests on a keep-alive connection, not reset per request. A
    /// connection idle for most of the budget has only the remainder left
    /// for its next request/response cycle.
    pub connection_total_timeout: Duration,
    /// Timeout for a single handler invocation. Default: 30s.
    ///
    /// `connection_total_timeout` is the hard ceiling: when the total
    /// connection lifetime expires first, the request is killed
    /// mid-flight regardless of this budget.
    pub handler_timeout: Duration,
    /// Timeout for reading the request body. Default: 30s.
    /// This is a total deadline for body consumption, not an idle timeout.
    ///
    /// `connection_total_timeout` is the hard ceiling: when the total
    /// connection lifetime expires first, body consumption is killed
    /// regardless of this budget.
    pub body_read_timeout: Duration,
    /// Graceful shutdown grace period. Default: 10s.
    pub graceful_shutdown_timeout: Duration,
    /// Final-boundary response privacy policy (Plan 165).
    ///
    /// Controls `Server` identification (suppressed by default), `Date`
    /// generation (system clock by default, EggServe is the sole authority;
    /// Hyper automatic `Date` is disabled), outbound header denylisting, and
    /// canonical error representation. See
    /// [`crate::server::response_policy::ResponsePolicy`].
    ///
    /// Migration from `server_header`: `None` (suppressed) is
    /// `response_policy.server_identification = None`; a fixed value is
    /// `Some(..)`. Use `RuntimeConfigBuilder::server_header(..)` or
    /// `RuntimeConfig::server_header_value()` for the common cases.
    pub response_policy: crate::server::response_policy::ResponsePolicy,
    /// TLS server configuration. If `Some`, connections are upgraded to TLS.
    /// Only available with the `tls` feature. Default: `None`.
    ///
    /// Plan 203: when `tls_reload_handle` is also `Some`, the reload handle
    /// snapshot wins for new handshakes (atomic reload); `tls_config` is the
    /// fallback/initial value. Single-identity compatibility callers keep
    /// using this field alone.
    #[cfg(feature = "tls")]
    pub tls_config: Option<Arc<rustls::ServerConfig>>,
    /// Atomic reload handle for TLS identity/trust state (Plan 203 Track F).
    ///
    /// When `Some`, new handshakes read the current snapshot atomically;
    /// established connections keep their session. Replace via
    /// [`crate::server::ServerHandle::replace_tls_config`] or
    /// [`crate::tls::TlsReloadHandle::replace`]. Failed builds never touch
    /// live state. Only available with the `tls` feature. Default: `None`.
    #[cfg(feature = "tls")]
    pub tls_reload_handle: Option<crate::tls::TlsReloadHandle>,
    /// Expose the verified peer DER chain in `TlsInfo` (Plan 203 Track D).
    ///
    /// Default `false` (opt-in, size-bounded to 8 certs × 64 KiB). When
    /// disabled, `peer_certificates_present`/`client_authenticated`/ALPN/SNI
    /// are still populated but `peer_certificate_chain` stays `None`.
    /// Only available with the `tls` feature.
    #[cfg(feature = "tls")]
    pub tls_expose_peer_chain: bool,
    /// Maximum allowed request body size in bytes. This is the hard ceiling
    /// that no service can exceed. Default: 0 (bodies rejected).
    pub max_request_body_bytes: u64,
    /// Maximum HTTP/1 parser/read buffer size in bytes. Set explicitly on
    /// Hyper so upgrades cannot silently widen parser memory. Minimum 8192
    /// (Hyper panics below). Default: 64 KiB.
    pub max_buf_size: usize,
    /// Maximum request header field count. Set explicitly on Hyper (which
    /// answers excess with 431). Default: 100.
    ///
    /// Note Hyper allocates header storage on the heap once a custom count
    /// is set, costing roughly 5% header-parse performance.
    pub max_headers: usize,
    /// Maximum aggregate post-parse request-header name+value bytes.
    /// Enforced before service invocation; excess fails with 431 without
    /// invoking the service. Default: 32 KiB.
    pub max_header_bytes: usize,
    /// Maximum request-target length in bytes. Enforced before service
    /// invocation; excess fails with 414. Default: 8192.
    pub max_request_target_bytes: usize,
    /// Maximum concurrent in-flight `Service::call()` executions,
    /// independent of idle keep-alive connections. Exhaustion produces a
    /// deterministic generic 503 without queuing unbounded work.
    /// Default: 64.
    pub max_in_flight_requests: usize,
    /// Keep-alive idle timeout. A connection with no in-flight request and
    /// no outstanding response body is gracefully closed after this much
    /// inactivity; the deadline resets on request/transport activity.
    /// Independent of `connection_total_timeout`, which remains the hard
    /// maximum connection lifetime. Default: 60s.
    pub keep_alive_idle_timeout: Duration,
    /// Maximum completed requests per connection. `None` disables the
    /// limit. When reached, the current response completes correctly with
    /// `Connection: close`. Every response counts, including HEAD and
    /// error responses and requests rejected before service invocation.
    /// Default: `None` (unlimited).
    pub max_requests_per_connection: Option<u64>,
    /// Response write no-progress timeout. A connection with an
    /// outstanding response body is closed after this much time with no
    /// forward socket-write progress; steady progress — however slow —
    /// never triggers it. Covers files, buffered bodies, and streams, on
    /// TCP, TLS, and caller-owned transports. Default: 30s.
    pub response_write_timeout: Duration,
    /// Maximum concurrent active tunnels (generic upgrade / CONNECT /
    /// Extended CONNECT duplex sessions). H1 tunnels hold the owning
    /// connection's lifetime as outer bound; H2/H3 tunnels are stream-scoped
    /// (siblings survive). Exhaustion fails new handshakes with 503.
    /// Default: 64.
    pub max_active_tunnels: usize,
    /// Trusted proxy policy (Plan 202).
    ///
    /// Defaults trust nothing: no peer is trusted (loopback included),
    /// Unix requires explicit `trust_unix`, PROXY parsing is disabled, and
    /// header-derived forwarding is disabled. When enabled, PROXY preambles
    /// are read before TLS/HTTP only from trusted peers, and `Forwarded` /
    /// `X-Forwarded-*` populate provenance-tagged effective fields without
    /// rewriting the canonical Host/target. H3 ignores this policy.
    pub trusted_proxy: crate::primitives::proxy::TrustedProxyConfig,
    /// Accepted HTTP/1 request-target forms for the compatibility H1 path.
    ///
    /// Carried verbatim from the direct runtime configuration
    /// ([`eggserve_server::Http1RequestTargetMode`]). Default:
    /// `OriginOnly`, which rejects absolute-form request targets before
    /// service dispatch. `OriginOrAbsolute` is an explicit embedding opt-in
    /// and never changes `eggserve-static`, which stays origin-form-only.
    pub http1_request_target_mode: eggserve_server::Http1RequestTargetMode,
    /// Ownership of the optional H1 deadlines and semantic ceilings.
    ///
    /// Carried verbatim from the direct runtime configuration
    /// ([`eggserve_server::H1PolicyOwnership`]). Default: every selected
    /// policy stays EggServe-owned.
    pub policy_ownership: eggserve_server::H1PolicyOwnership,
    /// Ownership of service-call and tunnel admission.
    ///
    /// Carried verbatim from the direct runtime configuration
    /// ([`eggserve_server::AdmissionOwnership`]). Default: admission stays
    /// EggServe-owned.
    pub admission_ownership: eggserve_server::AdmissionOwnership,
    /// Optional body/application-header presenter for runtime-generated
    /// rejections.
    ///
    /// Carried verbatim from the direct runtime configuration. Default:
    /// `None` (the runtime renders its own rejection representation).
    /// Framing, status selection, and the stripped-header denylist stay
    /// runtime-owned under every presenter.
    pub runtime_rejection_presenter:
        Option<Arc<dyn eggserve_server::rejection::RuntimeRejectionPresenter>>,
    /// HTTP/2 transport policy and resource limits. Present only in builds
    /// compiled with the `http2` feature.
    #[cfg(feature = "http2")]
    pub http2: Http2Config,
    /// HTTP/3/QUIC transport policy and resource limits.
    #[cfg(feature = "http3")]
    pub http3: Http3Config,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        use crate::runtime_limits as rl;
        Self {
            bind: "127.0.0.1:8000".parse().unwrap(),
            max_connections: rl::DEFAULT_MAX_CONNECTIONS,
            max_file_streams: rl::DEFAULT_MAX_FILE_STREAMS,
            stream_chunk_size: rl::DEFAULT_STREAM_CHUNK_SIZE,
            header_read_timeout: rl::DEFAULT_HEADER_READ_TIMEOUT,
            tls_handshake_timeout: rl::DEFAULT_TLS_HANDSHAKE_TIMEOUT,
            connection_total_timeout: rl::DEFAULT_CONNECTION_TOTAL_TIMEOUT,
            handler_timeout: rl::DEFAULT_HANDLER_TIMEOUT,
            body_read_timeout: rl::DEFAULT_BODY_READ_TIMEOUT,
            graceful_shutdown_timeout: rl::DEFAULT_GRACEFUL_SHUTDOWN_TIMEOUT,
            response_policy: crate::server::response_policy::ResponsePolicy::default(),
            #[cfg(feature = "tls")]
            tls_config: None,
            #[cfg(feature = "tls")]
            tls_reload_handle: None,
            #[cfg(feature = "tls")]
            tls_expose_peer_chain: false,
            max_request_body_bytes: rl::DEFAULT_MAX_REQUEST_BODY_BYTES,
            max_buf_size: rl::DEFAULT_MAX_BUF_SIZE,
            max_headers: rl::DEFAULT_MAX_HEADERS,
            max_header_bytes: rl::DEFAULT_MAX_HEADER_BYTES,
            max_request_target_bytes: rl::DEFAULT_MAX_REQUEST_TARGET_BYTES,
            max_in_flight_requests: rl::DEFAULT_MAX_IN_FLIGHT_REQUESTS,
            keep_alive_idle_timeout: rl::DEFAULT_KEEP_ALIVE_IDLE_TIMEOUT,
            max_requests_per_connection: None,
            response_write_timeout: rl::DEFAULT_RESPONSE_WRITE_TIMEOUT,
            max_active_tunnels: rl::DEFAULT_MAX_ACTIVE_TUNNELS,
            trusted_proxy: crate::primitives::proxy::TrustedProxyConfig::default(),
            http1_request_target_mode: eggserve_server::Http1RequestTargetMode::OriginOnly,
            policy_ownership: eggserve_server::H1PolicyOwnership::default(),
            admission_ownership: eggserve_server::AdmissionOwnership::default(),
            runtime_rejection_presenter: None,
            #[cfg(feature = "http2")]
            http2: Http2Config::default(),
            #[cfg(feature = "http3")]
            http3: Http3Config::default(),
        }
    }
}

impl From<&RuntimeConfig> for eggserve_server::runtime_limits::SharedRuntimeValues {
    /// Project a compatibility [`RuntimeConfig`] into the shared kernel values.
    fn from(config: &RuntimeConfig) -> Self {
        Self {
            max_connections: config.max_connections,
            max_file_streams: config.max_file_streams,
            max_request_body_bytes: config.max_request_body_bytes,
            header_read_timeout: config.header_read_timeout,
            tls_handshake_timeout: config.tls_handshake_timeout,
            connection_total_timeout: config.connection_total_timeout,
            handler_timeout: config.handler_timeout,
            body_read_timeout: config.body_read_timeout,
            graceful_shutdown_timeout: config.graceful_shutdown_timeout,
            stream_chunk_size: config.stream_chunk_size,
            max_buf_size: config.max_buf_size,
            max_headers: config.max_headers,
            max_header_bytes: config.max_header_bytes,
            max_request_target_bytes: config.max_request_target_bytes,
            max_in_flight_requests: config.max_in_flight_requests,
            keep_alive_idle_timeout: config.keep_alive_idle_timeout,
            max_requests_per_connection: config.max_requests_per_connection,
            response_write_timeout: config.response_write_timeout,
            max_active_tunnels: config.max_active_tunnels,
        }
    }
}

impl RuntimeConfig {
    /// Project the compatibility configuration onto the direct H1 runtime.
    ///
    /// TLS/H2/H3 and listener/proxy orchestration remain compatibility-owned;
    /// this projection carries only the generic H1 fields into the one direct
    /// connection implementation. The four direct-H1 ownership knobs
    /// (`http1_request_target_mode`, `policy_ownership`,
    /// `admission_ownership`, `runtime_rejection_presenter`) are carried
    /// verbatim instead of being hardcoded, so a compatibility consumer can
    /// reach the same opt-ins a direct embedder can.
    pub(crate) fn direct_h1_config(&self) -> eggserve_server::RuntimeConfig {
        eggserve_server::RuntimeConfig {
            http1_request_target_mode: self.http1_request_target_mode,
            policy_ownership: self.policy_ownership,
            admission_ownership: self.admission_ownership,
            bind: self.bind,
            max_connections: self.max_connections,
            max_file_streams: self.max_file_streams,
            stream_chunk_size: self.stream_chunk_size,
            header_read_timeout: self.header_read_timeout,
            tls_handshake_timeout: self.tls_handshake_timeout,
            connection_total_timeout: self.connection_total_timeout,
            handler_timeout: self.handler_timeout,
            body_read_timeout: self.body_read_timeout,
            graceful_shutdown_timeout: self.graceful_shutdown_timeout,
            response_policy: self.response_policy.clone(),
            runtime_rejection_presenter: self.runtime_rejection_presenter.clone(),
            max_request_body_bytes: self.max_request_body_bytes,
            max_buf_size: self.max_buf_size,
            max_headers: self.max_headers,
            max_header_bytes: self.max_header_bytes,
            max_request_target_bytes: self.max_request_target_bytes,
            max_in_flight_requests: self.max_in_flight_requests,
            keep_alive_idle_timeout: self.keep_alive_idle_timeout,
            max_requests_per_connection: self.max_requests_per_connection,
            response_write_timeout: self.response_write_timeout,
            max_active_tunnels: self.max_active_tunnels,
            trusted_proxy: self.trusted_proxy.clone(),
        }
    }

    /// Project a direct runtime configuration back into the compatibility
    /// configuration.
    ///
    /// Used by the compatibility builder, which delegates the shared H1
    /// kernel to the direct builder and keeps TLS/H2/H3 orchestration local.
    /// The compatibility-only fields are supplied by the caller.
    pub(crate) fn from_direct_config(
        direct: eggserve_server::RuntimeConfig,
        #[cfg(feature = "tls")] tls_config: Option<Arc<rustls::ServerConfig>>,
        #[cfg(feature = "tls")] tls_reload_handle: Option<crate::tls::TlsReloadHandle>,
        #[cfg(feature = "tls")] tls_expose_peer_chain: bool,
        #[cfg(feature = "http2")] http2: Http2Config,
        #[cfg(feature = "http3")] http3: Http3Config,
    ) -> Self {
        Self {
            bind: direct.bind,
            max_connections: direct.max_connections,
            max_file_streams: direct.max_file_streams,
            stream_chunk_size: direct.stream_chunk_size,
            header_read_timeout: direct.header_read_timeout,
            tls_handshake_timeout: direct.tls_handshake_timeout,
            connection_total_timeout: direct.connection_total_timeout,
            handler_timeout: direct.handler_timeout,
            body_read_timeout: direct.body_read_timeout,
            graceful_shutdown_timeout: direct.graceful_shutdown_timeout,
            response_policy: direct.response_policy,
            #[cfg(feature = "tls")]
            tls_config,
            #[cfg(feature = "tls")]
            tls_reload_handle,
            #[cfg(feature = "tls")]
            tls_expose_peer_chain,
            max_request_body_bytes: direct.max_request_body_bytes,
            max_buf_size: direct.max_buf_size,
            max_headers: direct.max_headers,
            max_header_bytes: direct.max_header_bytes,
            max_request_target_bytes: direct.max_request_target_bytes,
            max_in_flight_requests: direct.max_in_flight_requests,
            keep_alive_idle_timeout: direct.keep_alive_idle_timeout,
            max_requests_per_connection: direct.max_requests_per_connection,
            response_write_timeout: direct.response_write_timeout,
            max_active_tunnels: direct.max_active_tunnels,
            trusted_proxy: direct.trusted_proxy,
            http1_request_target_mode: direct.http1_request_target_mode,
            policy_ownership: direct.policy_ownership,
            admission_ownership: direct.admission_ownership,
            runtime_rejection_presenter: direct.runtime_rejection_presenter,
            #[cfg(feature = "http2")]
            http2,
            #[cfg(feature = "http3")]
            http3,
        }
    }

    /// Create a new builder with default values.
    pub fn builder() -> RuntimeConfigBuilder {
        RuntimeConfigBuilder::default()
    }

    /// Returns the configured `Server` identification value, if any.
    ///
    /// `None` means suppressed (secure default). This is a convenience
    /// accessor for `response_policy.server_identification`.
    pub fn server_header_value(&self) -> Option<&str> {
        self.response_policy.server_identification.as_deref()
    }

    /// Validate a complete hand-constructed [`RuntimeConfig`] (Plan 179 Track C).
    ///
    /// Builder validation alone cannot protect `RuntimeConfig` because its
    /// fields are public: callers can hand-construct values that bypass the
    /// builder. Call this before semaphore/Hyper/runtime operations, or use
    /// [`RuntimeConfigBuilder::build`] / [`crate::server::try_from_serve_config`] /
    /// [`crate::server::RuntimeState::try_new`] / [`crate::server::ServerBuilder::build`],
    /// which all enforce it.
    ///
    /// Checks the shared runtime kernel, `ResponsePolicy`, the HTTP/2 and
    /// HTTP/3 policies, and TLS ALPN coherence. A TLS configuration (static
    /// or the current reload snapshot) that advertises `h2` requires HTTP/2
    /// to be enabled in a build that supports it.
    ///
    /// Services may lower request-body ceilings but cannot raise this runtime
    /// hard ceiling.
    pub fn validate(&self) -> Result<(), crate::server::errors::ServerError> {
        let shared = eggserve_server::runtime_limits::SharedRuntimeValues::from(self);
        let violations = shared.validate();
        if !violations.is_empty() {
            let msg = violations
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join("; ");
            return Err(crate::server::errors::ServerError::Config(msg));
        }
        self.response_policy.validate().map_err(|e| {
            crate::server::errors::ServerError::Config(format!("invalid response_policy: {e}"))
        })?;
        self.trusted_proxy.validate().map_err(|e| {
            crate::server::errors::ServerError::Config(format!("invalid trusted_proxy: {e}"))
        })?;
        #[cfg(feature = "http2")]
        if self.http2.enabled {
            self.http2.validate()?;
        }
        #[cfg(feature = "http3")]
        if self.http3.enabled {
            self.http3.validate()?;
        }
        // A TLS configuration must not advertise h2 to a runtime that cannot
        // serve it; otherwise the handshake succeeds and the connection is
        // dropped afterwards (accept.rs rejects the negotiated protocol).
        #[cfg(all(feature = "tls", feature = "http2"))]
        if !self.http2.enabled
            && self
                .effective_tls_config()
                .is_some_and(|tls| Self::tls_advertises_h2(&tls))
        {
            return Err(crate::server::errors::ServerError::Config(
                "TLS ALPN advertises h2 but http2.enabled is false".into(),
            ));
        }
        #[cfg(all(feature = "tls", not(feature = "http2")))]
        if self
            .effective_tls_config()
            .is_some_and(|tls| Self::tls_advertises_h2(&tls))
        {
            return Err(crate::server::errors::ServerError::Config(
                "TLS ALPN advertises h2 but this build has no http2 feature".into(),
            ));
        }
        Ok(())
    }

    /// The TLS configuration new handshakes will read: the reload snapshot
    /// when configured, otherwise the static compatibility configuration.
    #[cfg(feature = "tls")]
    fn effective_tls_config(&self) -> Option<Arc<rustls::ServerConfig>> {
        if let Some(handle) = &self.tls_reload_handle {
            Some(handle.current())
        } else {
            self.tls_config.clone()
        }
    }

    /// Whether a TLS configuration advertises the H2 ALPN protocol.
    ///
    /// Shared with the server handle's reload coherence check so build/start
    /// validation and swap-time validation use the same advertisement test.
    #[cfg(feature = "tls")]
    pub(crate) fn tls_advertises_h2(config: &rustls::ServerConfig) -> bool {
        config
            .alpn_protocols
            .iter()
            .any(|protocol| protocol.as_slice() == b"h2".as_slice())
    }

    /// Project shared runtime values into a [`RuntimeConfig`] (Plan 179 Track D).
    ///
    /// Single helper for the `ServeConfig` bridge so field-by-field
    /// correctness assumptions live in exactly one place. Static policy, root
    /// ownership, directory listing, MIME, and static response limits stay
    /// outside this type; response policy remains explicit so CLI/Python
    /// compatibility profiles do not silently inherit Rust-only privacy.
    pub(crate) fn from_shared_runtime(
        bind: SocketAddr,
        shared: &crate::runtime_limits::SharedRuntimeValues,
        response_policy: crate::server::response_policy::ResponsePolicy,
    ) -> Self {
        Self {
            bind,
            max_connections: shared.max_connections,
            max_file_streams: shared.max_file_streams,
            stream_chunk_size: shared.stream_chunk_size,
            header_read_timeout: shared.header_read_timeout,
            tls_handshake_timeout: shared.tls_handshake_timeout,
            connection_total_timeout: shared.connection_total_timeout,
            handler_timeout: shared.handler_timeout,
            body_read_timeout: shared.body_read_timeout,
            graceful_shutdown_timeout: shared.graceful_shutdown_timeout,
            response_policy,
            #[cfg(feature = "tls")]
            tls_config: None,
            #[cfg(feature = "tls")]
            tls_reload_handle: None,
            #[cfg(feature = "tls")]
            tls_expose_peer_chain: false,
            max_request_body_bytes: shared.max_request_body_bytes,
            max_buf_size: shared.max_buf_size,
            max_headers: shared.max_headers,
            max_header_bytes: shared.max_header_bytes,
            max_request_target_bytes: shared.max_request_target_bytes,
            max_in_flight_requests: shared.max_in_flight_requests,
            keep_alive_idle_timeout: shared.keep_alive_idle_timeout,
            max_requests_per_connection: shared.max_requests_per_connection,
            response_write_timeout: shared.response_write_timeout,
            max_active_tunnels: shared.max_active_tunnels,
            trusted_proxy: crate::primitives::proxy::TrustedProxyConfig::default(),
            http1_request_target_mode: eggserve_server::Http1RequestTargetMode::OriginOnly,
            policy_ownership: eggserve_server::H1PolicyOwnership::default(),
            admission_ownership: eggserve_server::AdmissionOwnership::default(),
            runtime_rejection_presenter: None,
            #[cfg(feature = "http2")]
            http2: Http2Config::default(),
            #[cfg(feature = "http3")]
            http3: Http3Config::default(),
        }
    }
}
