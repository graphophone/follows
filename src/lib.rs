pub mod config;
use std::sync::Arc;

use anyhow::Result;
use tonic::transport::Server;

use crate::{
    message_queue::NotificationsPublisher,
    proto::{comments_server::CommentsServer, follows_server::FollowsServer},
    services::{comments::CommentsService, follows::FollowsService},
};

mod database;
mod message_queue;
mod proto;
mod services;

pub async fn run(conf: config::Config) -> Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(if cfg!(debug_assertions) {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .init();

    let addr = "0.0.0.0:8080".parse()?;

    let rabbitmq_conn = lapin::Connection::connect(
        &conf.rabbitmq.addr,
        lapin::ConnectionProperties::default().enable_auto_recover(),
    )
    .await?;
    let notifications_publisher = Arc::new(
        NotificationsPublisher::build(
            &rabbitmq_conn,
            conf.rabbitmq.notifications_queue.clone().into(),
        )
        .await?,
    );

    let social_db = Arc::new(database::SocialDb::build(&conf.database).await?);

    let follows_service =
        FollowsService::new(Arc::clone(&social_db), Arc::clone(&notifications_publisher));
    let comments_service =
        CommentsService::new(Arc::clone(&social_db), Arc::clone(&notifications_publisher));

    println!("starting social service");
    Server::builder()
        .add_service(FollowsServer::new(follows_service))
        .add_service(CommentsServer::new(comments_service))
        .serve(addr)
        .await?;

    println!("stopping social service");
    Ok(())
}
