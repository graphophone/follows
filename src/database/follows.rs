use serde::Deserialize;

use crate::database::SocialDb;

pub trait FollowsDb {
    async fn get_follows_count(
        &self,
        user_id: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<FollowsCountData>;
    async fn toggle_follow(&self, followee_id: i64, follower_id: i64) -> sqlx::Result<bool>;
    async fn get_followers(
        &self,
        user_id: i64,
        page_number: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<(i64, Vec<FollowData>)>;
    async fn get_followings(
        &self,
        user_id: i64,
        page_number: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<(i64, Vec<FollowData>)>;
}

impl FollowsDb for SocialDb {
    async fn get_follows_count(
        &self,
        user_id: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<FollowsCountData> {
        let res = sqlx::query!(
            r"
            SELECT
                (SELECT COUNT(*) FROM follows WHERE follower_id = $1) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = $1) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $2 AND followee_id = $1)
                ) is_followed
            ",
            user_id,
            requester_id
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(FollowsCountData {
            following_count: res.followings_count.unwrap_or(0),
            follower_count: res.followers_count.unwrap_or(0),
            is_followed: res.is_followed.unwrap_or(false),
        })
    }

    async fn toggle_follow(&self, followee_id: i64, follower_id: i64) -> sqlx::Result<bool> {
        sqlx::query_scalar!(
            r#"
            WITH deleted AS (
                DELETE FROM follows
                WHERE followee_id = $1 AND follower_id = $2
                RETURNING 1
            ), inserted AS (
                INSERT INTO follows (followee_id, follower_id)
                SELECT $1, $2
                WHERE NOT EXISTS (SELECT 1 FROM deleted)
                ON CONFLICT (followee_id, follower_id) DO NOTHING
                RETURNING 1
            )
            SELECT EXISTS (SELECT 1 FROM inserted) AS "is_followed!";"#,
            followee_id,
            follower_id
        )
        .fetch_one(&self.pool)
        .await
    }

    async fn get_followers(
        &self,
        user_id: i64,
        page_number: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<(i64, Vec<FollowData>)> {
        let mut tx = self.pool.begin().await?;

        let follows = sqlx::query!(
            r"
            SELECT F1.follower_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.follower_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = F1.follower_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $3 AND followee_id = F1.follower_id)
                ) is_followed
            FROM follows F1
            WHERE F1.followee_id = $1
            ORDER BY F1.created_at
            LIMIT 32 OFFSET $2;",
            user_id,
            (page_number - 1) * 32,
            requester_id,
        )
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .map(|v| FollowData {
            user_id: v.follower_id,
            follows_count: FollowsCountData {
                following_count: v.followings_count.unwrap_or(0),
                follower_count: v.followers_count.unwrap_or(0),
                is_followed: v.is_followed.unwrap_or(false),
            },
        })
        .collect();

        let count = sqlx::query_scalar!(
            r"
            SELECT COUNT(*)
            FROM follows
            WHERE followee_id = $1;",
            user_id
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let count = (count.unwrap_or(0) as f64 / 32.0).ceil() as i64;

        Ok((count, follows))
    }

    async fn get_followings(
        &self,
        user_id: i64,
        page_number: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<(i64, Vec<FollowData>)> {
        let mut tx = self.pool.begin().await?;

        let follows = sqlx::query!(
            r"
            SELECT F1.followee_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.followee_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = F1.followee_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $3 AND followee_id = F1.followee_id)
                ) is_followed
            FROM follows F1
            WHERE F1.follower_id = $1
            ORDER BY F1.created_at
            LIMIT 32 OFFSET $2;",
            user_id,
            (page_number - 1) * 32,
            requester_id,
        )
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .map(|v| FollowData {
            user_id: v.followee_id,
            follows_count: FollowsCountData {
                following_count: v.followings_count.unwrap_or(0),
                follower_count: v.followers_count.unwrap_or(0),
                is_followed: v.is_followed.unwrap_or(false),
            },
        })
        .collect();

        let count = sqlx::query_scalar!(
            r"
            SELECT COUNT(*)
            FROM follows
            WHERE follower_id = $1;",
            user_id,
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;

        let count = (count.unwrap_or(0) as f64 / 32.0).ceil() as i64;

        Ok((count, follows))
    }
}

#[derive(Deserialize)]
pub struct FollowsCountData {
    pub following_count: i64,
    pub follower_count: i64,
    pub is_followed: bool,
}

#[derive(Deserialize)]
pub struct FollowData {
    pub user_id: i64,
    pub follows_count: FollowsCountData,
}
