use axum::{
    http::StatusCode,
    Json
};
use crate::core::domain::dto::{network::{NetworkDTO}, variable::{Response}};

struct NetworkHandler{

}

impl NetworkHandler {
    pub fn new() -> Self {
        NetworkHandler{}
    }
}

async fn handle_ip<T: Default>(Json(payload): Json<NetworkDTO>) -> (StatusCode, Json<Response<T>>){
    let mut response = Response::default();
    response.http_code = 200;
    (StatusCode::CREATED, Json(response))
}