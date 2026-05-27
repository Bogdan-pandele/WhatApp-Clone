-- Add up migration script here
ALTER TABLE chat_members ADD CONSTRAINT unique_chat_user UNIQUE (chat_id, user_id);