//! Event ids and payload envelopes (D14).
//!
//! A contract is an **event** only when it is streamed, pushed or consumed by
//! more than one listener; otherwise it is a command. Ids follow
//! `<feature>:<event>` and payloads are typed here, then mirrored in
//! `src/lib/events`.
//!
//! No event is registered yet: `auth` is request/response only.
