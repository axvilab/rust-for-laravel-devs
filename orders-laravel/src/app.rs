use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
            auth.tokens();
        })
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
