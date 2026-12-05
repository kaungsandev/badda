-- 0002_add_user_timezone.sql — the account's IANA timezone (ADR 0025).
--
-- timezone  Zone name the bank uses to decide the local calendar day.
--           Existing accounts keep UTC until the player chooses another zone.

ALTER TABLE users ADD COLUMN timezone TEXT NOT NULL DEFAULT 'UTC';
