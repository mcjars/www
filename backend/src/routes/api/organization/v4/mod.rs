use crate::routes::State;
use utoipa_axum::router::OpenApiRouter;

mod software;

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .nest("/software", software::router(state))
        .with_state(state.clone())
}
