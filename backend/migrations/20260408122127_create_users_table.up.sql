-- Add up migration script here
CREATE TABLE users (
    id UUID PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    phone_number VARCHAR(20) NOT NULL UNIQUE,
    profile_picture TEXT,
    created_at TIMESTAMPZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_seen TIMESTAMPZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);