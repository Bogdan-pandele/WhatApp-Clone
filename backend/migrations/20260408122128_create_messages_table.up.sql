-- Add up migration script here
CREATE TABLE messages (
    id UUID PRIMARY KEY,

    chat_id UUID NOT NULL REFERENCES chats(id) ON DELETE CASCADE,
    sender_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,

    content TEXT NOT NULL,
    media_url VARCHAR,
    message_type VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP

    CONSTRAINT content_or_media_required
    CHECK (TRIM(content) <> '' OR media_url IS NOT NULL)
);