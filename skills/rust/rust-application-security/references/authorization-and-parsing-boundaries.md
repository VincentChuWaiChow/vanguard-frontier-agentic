# Authorization and parsing boundaries

## 1. Failure this addresses

A memory-safe Rust service leaks one tenant's data to another, lets a user read files outside
the intended directory, or runs commands an attacker chose. The compiler cannot see any of
these. Typed deserialization makes the request look validated, but `serde` proves that a body
has the right *shape*. It does not prove that the caller is *allowed* to act on the identifiers
inside it.

Decision supported: **for each request path, where does authority come from, which boundary
enforces it, and can any attacker-controlled value widen what the request may touch?**

## 2. Applicability

- HTTP and RPC handlers in any Rust web framework, plus file-serving and subprocess code they
  reach. Standard-library facts below are documented; framework routing, middleware, and
  extractor semantics are **design judgment** here and must be checked against the framework
  documentation for the locked version.
- Gateway, ingress, and IAM configuration that is not supplied stays **unknown**. Route it to
  the kubernetes or cloud provider board; do not assume it enforces anything.
- Dependency admission is owned by `rust-supply-chain-trust-agent`. Payload and CPU budgets
  are in `resource-exhaustion-and-secrets.md`.

## 3. Invariant

| Boundary | Must hold |
| --- | --- |
| Authority | Tenant and user scope derive from the authenticated principal, never from body, query, or path fields alone |
| Data access | Every query that touches tenant data is scoped by the principal's tenant in the query itself |
| Route coverage | Every route is covered by authentication, or is on an explicit public allow-list, shown by a negative test |
| File paths | A user-supplied name resolves inside the base directory after symlink resolution |
| Subprocess | Program path fixed; untrusted values passed as separate arguments; no shell; no `cmd.exe` or `.bat` with untrusted input |

## 4. Decision procedure

1. **List routes and their guards.** For each route, record which authentication and
   authorization step runs, and in which order relative to body parsing.
2. **Trace authority.** For each identifier used in a data access (`tenant_id`, `order_id`,
   `user_id`), find where its value comes from. A value read from the request is a *claim*; it
   must be checked against the principal or replaced by the principal's value.
3. **Check query scoping.** The scope check and the data access must be one operation, such as
   `WHERE tenant_id = $principal_tenant AND id = $1`. A separate "check then fetch" can race.
   Safe Rust does not prevent such race conditions [RS-SEC-E10].
4. **Check middleware coverage.** Whether a layer covers routes registered after it is a
   framework rule. Read it for the locked version (design judgment until then), and require a
   test that calls every route unauthenticated.
5. **Check file paths.** `Path::join` with an absolute path *replaces* the base [RS-SEC-E01].
   `..` components are not normalized away [RS-SEC-E02], and `starts_with` compares components
   only [RS-SEC-E03]. So a lexical prefix check on a joined path proves nothing.
6. **Check subprocesses.** `Command` does not invoke a shell, so arguments are literal
   [RS-SEC-E05]. Flag code that builds `sh -c` or `cmd /C` strings. On Windows, flag untrusted
   arguments to `cmd.exe` or batch files [RS-SEC-E06], and relative program names resolved
   through `PATH` [RS-SEC-E07].

## 5. Defective case

Adversarial scenario: **typed parsing is treated as authorization.**

```rust
#[derive(Deserialize)]
struct UpdateOrder { tenant_id: TenantId, order_id: OrderId, status: Status }

async fn update_order(user: AuthUser, Json(req): Json<UpdateOrder>) -> Result<StatusCode, ApiError> {
    // `user` is authenticated, but never consulted.
    db.execute("UPDATE orders SET status = $1 WHERE tenant_id = $2 AND id = $3",
               &[&req.status, &req.tenant_id, &req.order_id]).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn download(Path(name): Path<String>) -> Result<Vec<u8>, ApiError> {
    let p = std::path::Path::new("/srv/reports").join(&name);
    if !p.starts_with("/srv/reports") { return Err(ApiError::Forbidden); }
    Ok(tokio::fs::read(p).await?)
}

let app = Router::new()
    .route("/orders", post(update_order))
    .layer(require_auth())
    .route("/reports/{name}", get(download));   // added later, after the layer; current axum capture syntax
```

Findings:

- **Authority from the body.** `tenant_id` is attacker-chosen. Any authenticated user of
  tenant A can update tenant B's orders by sending B's id. The query is scoped, but by the
  wrong value.
- **Prefix check bypassed.** `name = "../../etc/passwd"` gives `/srv/reports/../../etc/passwd`.
  That passes `starts_with`, because `..` is not normalized and the comparison is by
  component [RS-SEC-E02] [RS-SEC-E03]. An absolute `name` replaces the base entirely, and the
  check then rejects it, which is luck rather than design [RS-SEC-E01].
- **Route coverage unknown.** Whether `/reports/{name}` sits behind `require_auth` depends on
  the framework's layer semantics. Record it as **unknown** until checked against the locked
  docs and a negative test.

## 6. Corrected approach

```rust
async fn update_order(user: AuthUser, Json(req): Json<UpdateOrderBody>) -> Result<StatusCode, ApiError> {
    // Body no longer carries tenant_id; authority comes from the principal.
    let n = db.execute("UPDATE orders SET status = $1 WHERE tenant_id = $2 AND id = $3",
                       &[&req.status, &user.tenant_id(), &req.order_id]).await?;
    if n == 0 { return Err(ApiError::NotFound); }   // same answer for "absent" and "not yours"
    Ok(StatusCode::NO_CONTENT)
}

fn resolve_report(base: &Path, name: &str) -> Result<PathBuf, ApiError> {
    let mut parts = Path::new(name).components();
    let single = matches!((parts.next(), parts.next()), (Some(Component::Normal(_)), None));
    if !single { return Err(ApiError::NotFound); }          // reject "..", roots, prefixes, nesting
    let full = std::fs::canonicalize(base.join(name)).map_err(|_| ApiError::NotFound)?;
    if !full.starts_with(std::fs::canonicalize(base)?) { return Err(ApiError::NotFound); }
    Ok(full)
}
```

Why the naive fixes fall short:

- **Checking `req.tenant_id == user.tenant_id()`** works, but leaves a field that the next
  handler will forget to check. Removing it from the body removes the temptation.
- **A string check for `".."`** misses absolute paths, which `join` lets replace the
  base [RS-SEC-E01], and Windows drive or UNC prefixes.
- **`canonicalize` then `starts_with`** is correct only on resolved paths [RS-SEC-E04]. A
  symlink swapped between the check and the open is still a race [RS-SEC-E10]. Where that
  matters, open relative to a directory handle. That is design judgment about OS APIs, not
  covered by this ledger.

## 7. Validation steps and expected behaviour

Nothing below was run by this agent. The change owner runs these as negative tests and reports
each as passed, failed, or not run.

| Property | Test/command | Expected |
| --- | --- | --- |
| No cross-tenant write | Token for tenant A; order id belonging to B | 404; B's row unchanged |
| Body cannot widen scope | Old client still sends `tenant_id` of B | Field ignored or request rejected; no write to B |
| Route coverage | Call every registered route with no credentials | 401 except routes on the explicit public list |
| Traversal rejected | `name` = `../x`, `a/../../x`, `/etc/passwd`, a symlink out of base | 404 for each; no read outside base |
| No shell | Argument containing `; rm -rf /` passed to the converter | Treated as one literal argument [RS-SEC-E05] |

## 8. Valid and ambiguous cases

- **Valid:** a support-console endpoint that takes `tenant_id` in the path because the principal
  holds a cross-tenant role. Accept it if the handler checks that role explicitly and writes an
  audit record. Do not reject every request-supplied tenant id.
- **Valid:** `Command::new("/usr/bin/convert").arg(user_name)` on Unix. No shell is involved,
  so shell metacharacters are inert [RS-SEC-E05]. Argument *meaning* to that program (for
  example a value starting with `-`) is still reviewed.
- **Ambiguous:** authorization is said to happen in an API gateway whose configuration was not
  supplied. Record it as **unknown** and route it to the cloud or kubernetes board. Neither
  pass nor fail the handler on that claim.

## 9. Recovery implications

A fix does not undo past cross-tenant writes or reads. The owner needs access logs keyed by
principal and target tenant to bound exposure. Whether that triggers customer notification is
a legal and business decision, not this agent's.

## 10. Sources and evidence limits

- `Path::join`, `components`, `starts_with`: [RS-SEC-E01] [RS-SEC-E02] [RS-SEC-E03].
  `canonicalize`: [RS-SEC-E04]. Race conditions are not prevented by safe Rust: [RS-SEC-E10].
- `Command` has no shell; Windows batch and `cmd.exe` caveats; `PATH` lookup: [RS-SEC-E05]
  [RS-SEC-E06] [RS-SEC-E07].
- No source here establishes framework layer ordering, extractor order, or serde behaviour.
  Those are design judgment until checked against the locked crate documentation.
