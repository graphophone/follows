use std::sync::Arc;

use tonic::{Request, Response, Status, async_trait};

use crate::{
    database::{SocialDb, comments::CommentsDb},
    message_queue::{NotificationMessage, NotificationsPublisher},
    proto::{
        CheckCommentOwnerReq, CommentData, CommentId, CommentLikeData, CommentsPage,
        CreateCommentReq, Empty, GetTrackCommentsReq, GetUserCommentsReq, ToggleCommentLikeReq,
        UpdateCommentReq, comments_server::Comments,
    },
    services::get_page_last_id,
};

pub struct CommentsService {
    social_db: Arc<SocialDb>,
    notifications_publisher: Arc<NotificationsPublisher>,
}

impl CommentsService {
    pub fn new(
        social_db: Arc<SocialDb>,
        notifications_publisher: Arc<NotificationsPublisher>,
    ) -> Self {
        CommentsService {
            social_db,
            notifications_publisher,
        }
    }
}

#[async_trait]
impl Comments for CommentsService {
    async fn create_comment(
        &self,
        req: Request<CreateCommentReq>,
    ) -> Result<Response<Empty>, Status> {
        let req = req.into_inner();

        self.social_db
            .create_comment(req.user_id, req.track_id, req.content)
            .await
            .map_err(|_| Status::internal("failed to create comment"))?;

        let res = self
            .notifications_publisher
            .send_notification(NotificationMessage {
                recipient_id: req.track_uploader_id,
                actor_id: req.user_id,
                notification_type: "comment".to_string(),
                entity_id: req.track_id,
            })
            .await;
        if let Err(e) = res {
            tracing::error!("failed to send comment notification: {e}");
        }

        Ok(Response::new(Empty {}))
    }

    async fn delete_comment(&self, req: Request<CommentId>) -> Result<Response<Empty>, Status> {
        let req = req.into_inner();

        self.social_db
            .delete_comment(req.comment_id)
            .await
            .map_err(|_| Status::internal("failed to delete comment"))?;

        Ok(Response::new(Empty {}))
    }

    async fn update_comment(
        &self,
        req: Request<UpdateCommentReq>,
    ) -> Result<Response<Empty>, Status> {
        let req = req.into_inner();

        self.social_db
            .update_comment(req.comment_id, req.new_content)
            .await
            .map_err(|_| Status::internal("failed to update comment"))?;

        Ok(Response::new(Empty {}))
    }

    async fn check_owner(
        &self,
        req: Request<CheckCommentOwnerReq>,
    ) -> Result<Response<Empty>, Status> {
        let req = req.into_inner();

        let res = self
            .social_db
            .check_owner(req.comment_id, req.user_id)
            .await
            .map_err(|_| Status::internal("failed to check owner"))?;

        if res == false {
            return Err(Status::unauthenticated("not owner"));
        }

        Ok(Response::new(Empty {}))
    }

    async fn toggle_comment_like(
        &self,
        req: Request<ToggleCommentLikeReq>,
    ) -> Result<Response<CommentLikeData>, Status> {
        let req = req.into_inner();

        let is_liked = self
            .social_db
            .toggle_comment_like(req.comment_id, req.user_id)
            .await
            .map_err(|_| Status::internal("failed to toggle comment like"))?;

        Ok(Response::new(CommentLikeData { is_liked }))
    }

    async fn get_track_comments(
        &self,
        req: Request<GetTrackCommentsReq>,
    ) -> Result<Response<CommentsPage>, Status> {
        let req = req.into_inner();

        let comments = self
            .social_db
            .get_track_comments(req.track_id, req.last_id, req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get comments"))?;
        let last_id = get_page_last_id(
            comments.len(),
            req.limit,
            comments.last().map(|v| v.comment_id),
        );

        Ok(Response::new(CommentsPage {
            last_id,
            comments: comments.into_iter().map(CommentData::from).collect(),
        }))
    }

    async fn get_user_comments(
        &self,
        req: Request<GetUserCommentsReq>,
    ) -> Result<Response<CommentsPage>, Status> {
        let req = req.into_inner();

        let comments = self
            .social_db
            .get_user_comments(req.user_id, req.last_id, req.limit, req.requester_id)
            .await
            .map_err(|_| Status::internal("failed to get comments"))?;
        let last_id = get_page_last_id(
            comments.len(),
            req.limit,
            comments.last().map(|v| v.comment_id),
        );

        Ok(Response::new(CommentsPage {
            last_id,
            comments: comments.into_iter().map(CommentData::from).collect(),
        }))
    }
}
