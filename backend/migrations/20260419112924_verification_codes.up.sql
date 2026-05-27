-- Add up migration script here
CREATE TABLE verification_codes (
    phone_number TEXT PRIMARY KEY,
    code TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL
)