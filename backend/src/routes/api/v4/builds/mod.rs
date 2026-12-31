use super::State;
use utoipa_axum::router::OpenApiRouter;

mod _build_;
mod software;

pub fn router(state: &State) -> OpenApiRouter<State> {
    OpenApiRouter::new()
        .nest("/{build}", _build_::router(state))
        .nest("/software", software::router(state))
        .with_state(state.clone())
}
