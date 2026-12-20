pub mod config;
use std::sync::Arc;

use anyhow::Result;
use tonic::transport::Server;

use crate::{
    message_queue::NotificationsPublisher, proto::follows_server::FollowsServer,
    service::FollowsService,
};

mod database;
mod message_queue;
mod proto;
mod service;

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

    let follows_db = Arc::new(database::FollowsDb::build(&conf.database).await?);

    let follows_service = FollowsService::new(
        Arc::clone(&follows_db),
        Arc::clone(&notifications_publisher),
    );

    println!("starting follows service");
    Server::builder()
        .add_service(FollowsServer::new(follows_service))
        .serve(addr)
        .await?;

    println!("stopping follows service");
    Ok(())
}
