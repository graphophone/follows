use crate::database;

tonic::include_proto!("social");

impl From<database::comments::CommentData> for CommentData {
    fn from(comment: database::comments::CommentData) -> Self {
        CommentData {
            comment_id: comment.comment_id,
            commenter_id: comment.commenter_id,
            track_id: comment.track_id,
            content: comment.content,
            created_at: comment.created_at.unix_timestamp(),
            like_count: comment.like_count,
            is_liked: comment.is_liked,
        }
    }
}

impl From<database::follows::FollowsCountData> for FollowsCountData {
    fn from(follows_count: database::follows::FollowsCountData) -> Self {
        FollowsCountData {
            following_count: follows_count.following_count,
            follower_count: follows_count.follower_count,
            is_followed: follows_count.is_followed,
        }
    }
}

impl From<database::follows::UserFollowsCountData> for UserFollowsCountData {
    fn from(user: database::follows::UserFollowsCountData) -> Self {
        UserFollowsCountData {
            user_id: user.user_id,
            follows_count: Some(FollowsCountData::from(user.follows_count)),
        }
    }
}

impl From<database::follows::FollowData> for FollowData {
    fn from(follow: database::follows::FollowData) -> Self {
        FollowData {
            user_id: follow.user_id,
            follows_count: Some(FollowsCountData::from(follow.follows_count)),
            follow_id: follow.follow_id,
            created_at: follow.created_at.unix_timestamp(),
        }
    }
}

impl From<database::follows::RecentFollowData> for RecentFollowData {
    fn from(recent_follow: database::follows::RecentFollowData) -> Self {
        RecentFollowData {
            follower_id: recent_follow.follower_id,
            follow: Some(FollowData::from(recent_follow.follow)),
        }
    }
}

impl From<database::follows::TrendingUserData> for TrendingUserData {
    fn from(user: database::follows::TrendingUserData) -> Self {
        TrendingUserData {
            user_id: user.user_id,
            follows_count: Some(FollowsCountData::from(user.follows_count)),
        }
    }
}
