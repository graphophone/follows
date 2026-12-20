use std::sync::Arc;

use tonic::{Request, Response, Status, async_trait};

use crate::{
    database::FollowsDb,
    message_queue::{NotificationMessage, NotificationsPublisher},
    proto::{
        FollowData, FollowingsIds, FollowsCountData, FollowsPage, GetFollowingsIdsReq,
        GetFollowsCountReq, GetFollowsCountsReq, GetFollowsReq, GetTrendingUsersReq,
        RecentFollowData, RecentFollowsPage, ToggleFollowReq, TrendingUserData, TrendingUsersData,
        UserFollowData, UserFollowsCountData, UsersFollowsCountData, follows_server::Follows,
    },
};

pub struct FollowsService {
    follows_db: Arc<FollowsDb>,
    notifications_publisher: Arc<NotificationsPublisher>,
}

impl FollowsService {
    pub fn new(
        follows_db: Arc<FollowsDb>,
        notifications_publisher: Arc<NotificationsPublisher>,
    ) -> Self {
        FollowsService {
            follows_db,
            notifications_publisher,
        }
    }
}

#[async_trait]
impl Follows for FollowsService {
    async fn get_follows_count(
        &self,
        req: Request<GetFollowsCountReq>,
    ) -> Result<Response<FollowsCountData>, Status> {
        let req = req.into_inner();

        let follows_count = self
            .follows_db
            .get_follows_count(req.user_id, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get user follows count"))?;

        Ok(Response::new(FollowsCountData::from(follows_count)))
    }

    async fn get_follows_counts(
        &self,
        req: Request<GetFollowsCountsReq>,
    ) -> Result<Response<UsersFollowsCountData>, Status> {
        let req = req.into_inner();

        let users = self
            .follows_db
            .get_follows_counts(&req.user_ids, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get users follows counts"))?
            .into_iter()
            .map(UserFollowsCountData::from)
            .collect();

        Ok(Response::new(UsersFollowsCountData { users }))
    }

    async fn toggle_follow(
        &self,
        req: Request<ToggleFollowReq>,
    ) -> Result<Response<UserFollowData>, Status> {
        let req = req.into_inner();

        let is_followed = self
            .follows_db
            .toggle_follow(req.followee_id, req.follower_id)
            .await
            .map_err(|_| Status::internal("failed to toggle follow"))?;

        if is_followed {
            let res = self
                .notifications_publisher
                .send_notification(NotificationMessage {
                    recipient_id: req.followee_id,
                    actor_id: req.follower_id,
                    notification_type: "follow".to_string(),
                    entity_id: req.followee_id,
                })
                .await;
            if let Err(e) = res {
                tracing::error!("failed to send follow notification: {e}");
            }
        }

        Ok(Response::new(UserFollowData { is_followed }))
    }

    async fn get_followers(
        &self,
        req: Request<GetFollowsReq>,
    ) -> Result<Response<FollowsPage>, Status> {
        let req = req.into_inner();

        let follows = self
            .follows_db
            .get_followers(req.user_id, req.last_id, req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get followers"))?;
        let last_id = get_page_last_id(
            follows.len(),
            req.limit,
            follows.last().map(|v| v.follow_id),
        );

        Ok(Response::new(FollowsPage {
            last_id,
            follows: follows.into_iter().map(FollowData::from).collect(),
        }))
    }

    async fn get_followings(
        &self,
        req: Request<GetFollowsReq>,
    ) -> Result<Response<FollowsPage>, Status> {
        let req = req.into_inner();

        let follows = self
            .follows_db
            .get_followings(req.user_id, req.last_id, req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get followings"))?;
        let last_id = get_page_last_id(
            follows.len(),
            req.limit,
            follows.last().map(|v| v.follow_id),
        );

        Ok(Response::new(FollowsPage {
            last_id,
            follows: follows.into_iter().map(FollowData::from).collect(),
        }))
    }

    async fn get_recent_user_follows(
        &self,
        req: Request<GetFollowsReq>,
    ) -> Result<Response<FollowsPage>, Status> {
        let req = req.into_inner();

        let follows = self
            .follows_db
            .get_recent_user_follows(req.user_id, req.last_id, req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get recent user follows"))?;
        let last_id = get_page_last_id(
            follows.len(),
            req.limit,
            follows.last().map(|v| v.follow_id),
        );

        Ok(Response::new(FollowsPage {
            last_id,
            follows: follows.into_iter().map(FollowData::from).collect(),
        }))
    }

    async fn get_recent_followings_follows(
        &self,
        req: Request<GetFollowsReq>,
    ) -> Result<Response<RecentFollowsPage>, Status> {
        let req = req.into_inner();

        let follows = self
            .follows_db
            .get_recent_followings_follows(req.user_id, req.last_id, req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get recent followings follows"))?;
        let last_id = get_page_last_id(
            follows.len(),
            req.limit,
            follows.last().map(|v| v.follow.follow_id),
        );

        Ok(Response::new(RecentFollowsPage {
            last_id,
            follows: follows.into_iter().map(RecentFollowData::from).collect(),
        }))
    }

    async fn get_followings_ids(
        &self,
        req: Request<GetFollowingsIdsReq>,
    ) -> Result<Response<FollowingsIds>, Status> {
        let req = req.into_inner();

        let user_ids = self
            .follows_db
            .get_followings_ids(req.user_id)
            .await
            .map_err(|_| Status::internal("failed to get followings ids"))?;

        Ok(Response::new(FollowingsIds { user_ids }))
    }

    async fn get_trending_users(
        &self,
        req: Request<GetTrendingUsersReq>,
    ) -> Result<Response<TrendingUsersData>, Status> {
        let req = req.into_inner();

        let users = self
            .follows_db
            .get_trending_users(req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get trending users"))?
            .into_iter()
            .map(TrendingUserData::from)
            .collect();

        Ok(Response::new(TrendingUsersData { users }))
    }
}

fn get_page_last_id(items_count: usize, limit: i64, last_id: Option<i64>) -> Option<i64> {
    last_id.filter(|_| items_count as i64 >= limit)
}
