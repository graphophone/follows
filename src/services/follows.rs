use std::sync::Arc;

use tonic::{Request, Response, Status, async_trait};

use crate::{
    database::{SocialDb, follows::FollowsDb},
    proto::{
        FollowData, FollowsCountData, FollowsPage, GetFollowsCountReq, GetFollowsReq,
        ToggleFollowReq, UserFollowData, follows_server::Follows,
    },
};

pub struct FollowsService {
    social_db: Arc<SocialDb>,
}

impl FollowsService {
    pub fn new(social_db: Arc<SocialDb>) -> Self {
        FollowsService { social_db }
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
            .social_db
            .get_follows_count(req.user_id, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get user follows count"))?;

        Ok(Response::new(FollowsCountData::from(follows_count)))
    }

    async fn toggle_follow(
        &self,
        req: Request<ToggleFollowReq>,
    ) -> Result<Response<UserFollowData>, Status> {
        let req = req.into_inner();

        let is_followed = self
            .social_db
            .toggle_follow(req.followee_id, req.follower_id)
            .await
            .map_err(|_| Status::internal("failed to toggle follow"))?;

        Ok(Response::new(UserFollowData { is_followed }))
    }

    async fn get_followers(
        &self,
        req: Request<GetFollowsReq>,
    ) -> Result<Response<FollowsPage>, Status> {
        let req = req.into_inner();

        let (total_pages, follows) = self
            .social_db
            .get_followers(req.user_id, req.page_number, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get followers"))?;

        Ok(Response::new(FollowsPage {
            total_pages,
            follows: follows.into_iter().map(FollowData::from).collect(),
        }))
    }

    async fn get_followings(
        &self,
        req: Request<GetFollowsReq>,
    ) -> Result<Response<FollowsPage>, Status> {
        let req = req.into_inner();

        let (total_pages, follows) = self
            .social_db
            .get_followings(req.user_id, req.page_number, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get followings"))?;

        Ok(Response::new(FollowsPage {
            total_pages,
            follows: follows.into_iter().map(FollowData::from).collect(),
        }))
    }
}
