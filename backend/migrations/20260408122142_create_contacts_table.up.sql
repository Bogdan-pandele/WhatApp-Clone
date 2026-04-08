-- Add up migration script here
CREATE TABLE contacts (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    contact_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    saved_name VARCHAR(50) NOT NULL,
    PRIMARY KEY (user_id, contact_id)
);