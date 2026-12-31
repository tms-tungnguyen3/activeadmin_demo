//! Sign-in only: a public demo takes no registrations or password changes.

use loco_rs::prelude::*;

use crate::models::users::{self, LoginParams};

async fn login(State(ctx): State<AppContext>, Json(params): Json<LoginParams>) -> Result<Response> {
    let Ok(user) = users::Model::find_by_email(&ctx.db, &params.email).await else {
        return unauthorized("Wrong email or password");
    };
    if !user.verify_password(&params.password) {
        return unauthorized("Wrong email or password");
    }
    let jwt = ctx.config.get_jwt_config()?;
    // A server fault, not a wrong password: `JWT_SECRET` has to be base64.
    let token = user
        .generate_jwt(&jwt.secret, jwt.expiration)
        .map_err(|error| {
            tracing::error!(%error, "couldn't sign a token; is JWT_SECRET base64?");
            Error::InternalServerError
        })?;
    format::json(serde_json::json!({ "token": token, "pid": user.pid, "name": user.name }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/api/auth").add("/login", post(login))
}
