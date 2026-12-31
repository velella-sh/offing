//! Scaffold for `src/mcp-http.ts`.

const SOURCE: &str = "src/mcp-http.ts";

/// ```typescript
/// resolveLimits(options: LookupGuardOptions): LookupLimits
/// ```
pub fn resolve_limits(_options_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "resolveLimits")
}

/// ```typescript
/// pruneBuckets(buckets: Map<string, Bucket>, maxClients: number, now: number): void
/// ```
pub fn prune_buckets(
    _buckets_1: &serde_json::Value,
    _max_clients_2: f64,
    _now_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "pruneBuckets")
}

/// ```typescript
/// consumeToken(buckets: Map<string, Bucket>, limits: LookupLimits, clientKey: string, now: number): { allowed: true } | { allowed: false; retryAfterMs: number }
/// ```
pub fn consume_token(
    _buckets_1: &serde_json::Value,
    _limits_2: &serde_json::Value,
    _client_key_3: &str,
    _now_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "consumeToken")
}

/// ```typescript
/// readBoundedBody(request: Request, maxBodyBytes: number): Promise<Uint8Array<ArrayBuffer> | "too_large" | undefined>
/// ```
pub fn read_bounded_body(
    _request_1: &serde_json::Value,
    _max_body_bytes_2: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "readBoundedBody")
}

/// ```typescript
/// withBody(request: Request, body: Uint8Array<ArrayBuffer> | undefined, signal: AbortSignal): Request
/// ```
pub fn with_body(
    _request_1: &serde_json::Value,
    _body_2: Option<&serde_json::Value>,
    _signal_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "withBody")
}

/// ```typescript
/// requestId(body: Uint8Array<ArrayBuffer> | undefined): RequestId
/// ```
pub fn request_id(_body_1: Option<&serde_json::Value>) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "requestId")
}

/// ```typescript
/// rejection(reason: LookupRejectionReason, message: string, id: RequestId, data: Record<string, unknown> = {}, headers: Record<string, string> = {}): Response
/// ```
pub fn rejection(
    _reason_1: &serde_json::Value,
    _message_2: &str,
    _id_3: &serde_json::Value,
    _data_4: Option<&serde_json::Value>,
    _headers_5: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "rejection")
}

/// ```typescript
/// runWithDeadline(handler: LookupFetchHandler, request: Request, body: Uint8Array<ArrayBuffer> | undefined, timeoutMs: number): Promise<Response>
/// ```
pub fn run_with_deadline(
    _handler_1: &serde_json::Value,
    _request_2: &serde_json::Value,
    _body_3: Option<&serde_json::Value>,
    _timeout_ms_4: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runWithDeadline")
}

/// ```typescript
/// abort()
/// ```
pub fn run_with_deadline_abort() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "abort")
}

/// ```typescript
/// callback_201_39(_resolve, rejectDeadline)
/// ```
pub fn run_with_deadline_callback_201_39(
    _resolve_1: &serde_json::Value,
    _reject_deadline_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_201_39")
}

/// ```typescript
/// callback_202_24()
/// ```
pub fn run_with_deadline_callback_201_39_callback_202_24() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_202_24")
}

/// ```typescript
/// callback_207_42()
/// ```
pub fn run_with_deadline_callback_207_42() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_207_42")
}

/// ```typescript
/// callback_208_17()
/// ```
pub fn run_with_deadline_callback_208_17() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_208_17")
}

/// ```typescript
/// createLookupGuard(handler: LookupFetchHandler, options: LookupGuardOptions = {}): LookupGuard
/// ```
pub fn create_lookup_guard(
    _handler_1: &serde_json::Value,
    _options_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createLookupGuard")
}

/// ```typescript
/// handle(request, clientKey = "anonymous")
/// ```
pub fn create_lookup_guard_handle(
    _request_1: &serde_json::Value,
    _client_key_2: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "handle")
}

/// ```typescript
/// clientCount()
/// ```
pub fn create_lookup_guard_client_count() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "clientCount")
}
