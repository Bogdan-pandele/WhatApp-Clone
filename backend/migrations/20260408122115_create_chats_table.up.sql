-- Add up migration script here
CREATE TABLE chats (
    id UUID PRIMARY KEY,
    is_group BOOLEAN NOT NULL,
    group_name VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);