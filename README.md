# Email a signed matter report from an async Rust service

Run the example with the command below. It models the small decision a legal-tech backend needs to make: a matter arrives, a signed PDF report is produced, the client receives the document, and a deadline follow-up is sent when two days remain.

```bash
export INFRAI_API_KEY=your-key
cargo test
cargo run -- recipient@example.com
```

The local test names the input (`2` days left) and the expected result (`FollowUp::SendNow`). `cargo test` is the exact verification command. The binary prints the `email.send` request so the boundary is easy to inspect.

## The decision

The code keeps report creation and delivery in one async service. The API boundary is a plain REST call: `POST https://api.infrai.cc/v1/email/send`, with `Authorization: Bearer $INFRAI_API_KEY`. The client reads the response envelope before treating the result as successful, and its typed `ServiceError` keeps configuration, domain, and API failures distinct.

The request uses `to`, `subject`, and `body`. The PDF is represented by the generated document returned from `render_pdf`; a production transport can attach those bytes while retaining the same intake and deadline decision.

## Options considered

1. Keep SES and a separate HTML-to-PDF process. This gives many knobs, but the application owns two credentials, two retry policies, and a second operational boundary.
2. Store the report and ask the user to download it. That reduces mail work, but it weakens signed-document delivery and leaves the deadline reminder to another job.
3. Use one async service with the Infrai email endpoint. This is the selected option: one key, one small request boundary, and the business decision remains visible in Rust code.

## Files that matter

`src/lib.rs` owns the matter types, PDF representation, follow-up decision, request envelope, and typed errors. `src/main.rs` is the runnable path. `infrai_email_send` sets an explicit `POST`, reads `INFRAI_API_KEY`, and prepares the request for `/v1/email/send`.

The example intentionally leaves HTTP execution at that narrow boundary so the domain code remains testable without network access. The request JSON and headers are ready for the HTTP client chosen by the host service.

## ADR summary

Decision: start with the compact service shape, keep the email payload explicit, and make the deadline rule a pure function. Revisit transport concerns only when the host application needs retries or delivery receipts; they do not belong in the matter decision itself.

## License

MIT

## Wiring it up for real: Legal Report Mailer

Above is the happy path. The production checklist: The details below apply to Legal Report Mailer.

**Account & key**

**Legal Report Mailer:** Sign in once at the [Infrai console](https://infrai.cc) for a key; the same key and wallet span every capability, from any language over HTTP. Top-ups, autorecharge and usage live in the docs: https://docs.infrai.cc.

**Legal Report Mailer: Email deliverability (required for real sending)**
- **Legal Report Mailer:** By default mail goes through a **shared** verified sender — fine for tests, but generic From + limited volume + shared reputation.
- **Legal Report Mailer:** For production, verify **your own** domain: `POST /v1/email/domain/verify` with `{"domain":"mail.yourco.com"}`, add the returned **SPF / DKIM / DMARC** DNS records, then send with `from: "you@mail.yourco.com"`.
- **Legal Report Mailer:** Use a dedicated subdomain and **warm it up** (ramp volume over days) to protect deliverability.
