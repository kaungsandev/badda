# ADR 0011 — Ding notifications for primary actions

- **Status:** superseded by ADR-0012
- **Date:** 2026-11-15
- **Iteration:** IT-___ (pending — commit-gated)
- **Supersedes:** —

## Context

Primary actions that call asynchronous operations need a consistent indication
that work started and whether it succeeded or failed. Inline messages and
browser alerts do not provide the requested shared notification surface.
Notifications also need one mounted host so action handlers can update the same
toast as an operation progresses.

## Decision

1. Use `@yusufceng1z/ding-react` as the application's primary notification
   source.
2. Mount one Ding `Toaster` in the application composition root, outside the
   routed screen content.
3. Use a loading, success, and failure toast for each asynchronous primary
   action. For the current auth UI, this includes Continue (sign-in or account
   creation) and confirmed account deletion.
4. Do not show operation toasts for selecting an account, cancelling a dialog,
   or toggling password visibility.
5. Use Ding to report command outcomes instead of duplicating those outcomes
   in inline command-failure messages. Keep local form validation messages
   inline.
6. Configure Ding with system theme, top-center placement and sound enabled for
   every toast.
7. Keep toast copy at the action call site and pass errors through the existing
   auth failure formatter.

## Consequences

**Positive**
- Async primary actions use one shared, accessible notification surface.
- Loading and completion states are announced without duplicating command
  failures in the form or confirmation dialog.

**Negative**
- The UI gains a runtime dependency and a host in the application composition
  root.
- Toasts replace persistent inline command errors, so a short-lived result may
  disappear after its display duration.
- Toast sounds play for all notifications and cannot be disabled per action.

## Rules enforced

1. `package.json` lists `@yusufceng1z/ding-react`; package-manager metadata is
   maintained by pnpm.
2. Exactly one Ding `Toaster` is mounted in `src/app/App.tsx`.
3. Current auth primary asynchronous actions each provide loading, success,
   and failure messages through Ding.
4. No duplicate inline command-outcome message is rendered for those actions.
5. Form validation messages remain inline.
6. Account selection, dialog cancellation and password visibility changes do
   not invoke Ding.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| Browser `alert()` | Blocks interaction and does not provide the shared progress and result presentation. |
| Inline command errors as the primary feedback | Does not provide a consistent application notification surface or progress indication. |
| A separate notification implementation per feature | Duplicates the notification surface and behavior. |
