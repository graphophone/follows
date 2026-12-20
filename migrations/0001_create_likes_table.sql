CREATE TABLE IF NOT EXISTS follows (
    id BIGSERIAL PRIMARY KEY,
    followee_id BIGINT NOT NULL,
    follower_id BIGINT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now(),
    UNIQUE (followee_id, follower_id)
);

CREATE INDEX idx_follows_follower_id
ON follows (follower_id, id);

CREATE INDEX idx_follows_followee_id
ON follows (followee_id, id);
