use axum::{Extension, Json};
use serde::Serialize;
use crate::middleware::auth::AuthenticatedUser;

#[derive(Serialize)]
pub struct MeResponse { pub user: String, pub role: String }

pub async fn me(Extension(user): Extension<AuthenticatedUser>) -> Json<MeResponse> {
    Json(MeResponse { user: user.0.user, role: user.0.role.as_str().to_string() })
}
