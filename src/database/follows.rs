use serde::Deserialize;
use sqlx::types::time::OffsetDateTime;

use crate::database::SocialDb;

pub trait FollowsDb {
    async fn get_follows_count(
        &self,
        user_id: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<FollowsCountData>;
    async fn get_follows_counts(
        &self,
        user_ids: &[i64],
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<UserFollowsCountData>>;
    async fn toggle_follow(&self, followee_id: i64, follower_id: i64) -> sqlx::Result<bool>;
    async fn get_followers(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<FollowData>>;
    async fn get_followings(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<FollowData>>;
    async fn get_recent_user_follows(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<FollowData>>;
    async fn get_recent_followings_follows(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<RecentFollowData>>;
    async fn get_followings_ids(&self, user_id: i64) -> sqlx::Result<Vec<i64>>;
    async fn get_trending_users(
        &self,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<TrendingUserData>>;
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

    async fn get_follows_counts(
        &self,
        user_ids: &[i64],
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<UserFollowsCountData>> {
        let records = sqlx::query!(
            r#"
            SELECT
                U.user_id AS "user_id!",
                (SELECT COUNT(*) FROM follows WHERE follower_id = U.user_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = U.user_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $2 AND followee_id = U.user_id)
                ) is_followed
            FROM UNNEST($1::bigint[]) U(user_id);"#,
            user_ids,
            requester_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|v| UserFollowsCountData {
                user_id: v.user_id,
                follows_count: FollowsCountData {
                    following_count: v.followings_count.unwrap_or(0),
                    follower_count: v.followers_count.unwrap_or(0),
                    is_followed: v.is_followed.unwrap_or(false),
                },
            })
            .collect())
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
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<FollowData>> {
        let records = sqlx::query!(
            r"
            SELECT
                F1.id,
                F1.created_at,
                F1.follower_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.follower_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = F1.follower_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $3 AND followee_id = F1.follower_id)
                ) is_followed
            FROM follows F1
            WHERE F1.followee_id = $1
                  AND F1.id > $2
            ORDER BY F1.id
            LIMIT $4;",
            user_id,
            last_id.unwrap_or(i64::MIN),
            requester_id,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|v| FollowData {
                follow_id: v.id,
                created_at: v.created_at,
                user_id: v.follower_id,
                follows_count: FollowsCountData {
                    following_count: v.followings_count.unwrap_or(0),
                    follower_count: v.followers_count.unwrap_or(0),
                    is_followed: v.is_followed.unwrap_or(false),
                },
            })
            .collect())
    }

    async fn get_followings(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<FollowData>> {
        let records = sqlx::query!(
            r"
            SELECT
                F1.id,
                F1.created_at,
                F1.followee_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.followee_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = F1.followee_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $3 AND followee_id = F1.followee_id)
                ) is_followed
            FROM follows F1
            WHERE F1.follower_id = $1
                  AND F1.id > $2
            ORDER BY F1.id
            LIMIT $4;",
            user_id,
            last_id.unwrap_or(i64::MIN),
            requester_id,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|v| FollowData {
                follow_id: v.id,
                created_at: v.created_at,
                user_id: v.followee_id,
                follows_count: FollowsCountData {
                    following_count: v.followings_count.unwrap_or(0),
                    follower_count: v.followers_count.unwrap_or(0),
                    is_followed: v.is_followed.unwrap_or(false),
                },
            })
            .collect())
    }

    async fn get_recent_user_follows(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<FollowData>> {
        let records = sqlx::query!(
            r"
            SELECT
                F1.id,
                F1.created_at,
                F1.followee_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.followee_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = F1.followee_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $3 AND followee_id = F1.followee_id)
                ) is_followed
            FROM follows F1
            WHERE F1.follower_id = $1
                  AND F1.id < $2
            ORDER BY F1.id DESC
            LIMIT $4;",
            user_id,
            last_id.unwrap_or(i64::MAX),
            requester_id,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|v| FollowData {
                follow_id: v.id,
                created_at: v.created_at,
                user_id: v.followee_id,
                follows_count: FollowsCountData {
                    following_count: v.followings_count.unwrap_or(0),
                    follower_count: v.followers_count.unwrap_or(0),
                    is_followed: v.is_followed.unwrap_or(false),
                },
            })
            .collect())
    }

    async fn get_recent_followings_follows(
        &self,
        user_id: i64,
        last_id: Option<i64>,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<RecentFollowData>> {
        let records = sqlx::query!(
            r"
            SELECT
                F1.id,
                F1.created_at,
                F1.follower_id,
                F1.followee_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.followee_id) followings_count,
                (SELECT COUNT(*) FROM follows WHERE followee_id = F1.followee_id) followers_count,
                (SELECT EXISTS (
                    SELECT 1 FROM follows
                    WHERE follower_id = $3 AND followee_id = F1.followee_id)
                ) is_followed
            FROM follows F1
            JOIN follows F2
            ON F2.followee_id = F1.follower_id
            WHERE F2.follower_id = $1
                  AND F1.id < $2
            ORDER BY F1.id DESC
            LIMIT $4;",
            user_id,
            last_id.unwrap_or(i64::MAX),
            requester_id,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|v| RecentFollowData {
                follower_id: v.follower_id,
                follow: FollowData {
                    follow_id: v.id,
                    created_at: v.created_at,
                    user_id: v.followee_id,
                    follows_count: FollowsCountData {
                        following_count: v.followings_count.unwrap_or(0),
                        follower_count: v.followers_count.unwrap_or(0),
                        is_followed: v.is_followed.unwrap_or(false),
                    },
                },
            })
            .collect())
    }

    async fn get_followings_ids(&self, user_id: i64) -> sqlx::Result<Vec<i64>> {
        sqlx::query_scalar!(
            r"
            SELECT followee_id
            FROM follows
            WHERE follower_id = $1;",
            user_id
        )
        .fetch_all(&self.pool)
        .await
    }

    async fn get_trending_users(
        &self,
        limit: i64,
        requester_id: Option<i64>,
    ) -> sqlx::Result<Vec<TrendingUserData>> {
        let records = sqlx::query!(
            r"
            SELECT
                F1.followee_id,
                (SELECT COUNT(*) FROM follows WHERE follower_id = F1.followee_id) followings_count,
                COUNT(*) followers_count,
                BOOL_OR(F1.follower_id = $1) is_followed
            FROM follows F1
            GROUP BY F1.followee_id
            ORDER BY
                COUNT(*) FILTER (
                    WHERE F1.created_at > NOW() - INTERVAL '7 days'
                ) DESC,
                COUNT(*) DESC,
                F1.followee_id DESC
            LIMIT $2;",
            requester_id,
            limit,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(records
            .into_iter()
            .map(|v| TrendingUserData {
                user_id: v.followee_id,
                follows_count: FollowsCountData {
                    following_count: v.followings_count.unwrap_or(0),
                    follower_count: v.followers_count.unwrap_or(0),
                    is_followed: v.is_followed.unwrap_or(false),
                },
            })
            .collect())
    }
}

#[derive(Deserialize)]
pub struct FollowsCountData {
    pub following_count: i64,
    pub follower_count: i64,
    pub is_followed: bool,
}

pub struct UserFollowsCountData {
    pub user_id: i64,
    pub follows_count: FollowsCountData,
}

pub struct FollowData {
    pub follow_id: i64,
    pub created_at: OffsetDateTime,
    pub user_id: i64,
    pub follows_count: FollowsCountData,
}

pub struct RecentFollowData {
    pub follower_id: i64,
    pub follow: FollowData,
}

pub struct TrendingUserData {
    pub user_id: i64,
    pub follows_count: FollowsCountData,
}
