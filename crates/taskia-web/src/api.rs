use gloo_net::http::Request;
use serde::Serialize;
use serde::de::DeserializeOwned;
use taskia_shared::dto::{
    AuthResponseDto, CoachProfileDto, HabitDto, HabitPatchRequestDto, HabitWriteRequestDto,
    LoginRequestDto, MetricsSummaryDto, ProgramDto, ProgramEnrollRequestDto,
    ProgramEnrollResponseDto, ProgramInjectRequestDto, RegisterRequestDto, ShareHabitRequestDto,
    ShareHabitResponseDto, SharePlanRequestDto, SharePlanResponseDto, ToggleTodayRequestDto,
    ToggleTodayResponseDto, UpdateMeRequestDto, UserDto,
};

#[derive(Debug, Clone)]
pub enum ApiError {
    Unauthorized,
    Http(String),
    Network(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unauthorized => f.write_str("Sesión expirada o credenciales inválidas"),
            Self::Http(msg) | Self::Network(msg) => f.write_str(msg),
        }
    }
}

/// Resolves the API base URL: compile-time `TASKIA_API_URL`, Render production URL when served from GitHub Pages, or same-origin `/api`.
#[must_use]
pub fn api_base() -> String {
    if let Some(configured) = option_env!("TASKIA_API_URL") {
        let trimmed = configured.trim().trim_end_matches('/');
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    if let Some(win) = web_sys::window() {
        if let Ok(hostname) = win.location().hostname()
            && hostname.ends_with(".github.io")
        {
            return "https://taskia-mt3l.onrender.com/api".to_owned();
        }
        if let Ok(origin) = win.location().origin() {
            return format!("{origin}/api");
        }
    }
    "/api".to_owned()
}

async fn handle_response<T: DeserializeOwned>(
    resp: gloo_net::http::Response,
) -> Result<T, ApiError> {
    let status = resp.status();
    if status == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !resp.ok() {
        let text = resp.text().await.unwrap_or_default();
        let msg = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|v| {
                v.get("error")
                    .and_then(|e| e.as_str())
                    .map(ToOwned::to_owned)
            })
            .unwrap_or_else(|| format!("Error HTTP {status}"));
        return Err(ApiError::Http(msg));
    }
    resp.json::<T>()
        .await
        .map_err(|e| ApiError::Network(format!("Error JSON: {e}")))
}

async fn get_json<T: DeserializeOwned>(path: &str, token: Option<&str>) -> Result<T, ApiError> {
    let url = format!("{}{path}", api_base());
    let mut req = Request::get(&url);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    let resp = req
        .send()
        .await
        .map_err(|e| ApiError::Network(format!("Sin conexión: {e}")))?;
    handle_response(resp).await
}

async fn post_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    token: Option<&str>,
    body: &B,
) -> Result<T, ApiError> {
    let url = format!("{}{path}", api_base());
    let mut req = Request::post(&url);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {t}"));
    }
    let resp = req
        .json(body)
        .map_err(|e| ApiError::Network(e.to_string()))?
        .send()
        .await
        .map_err(|e| ApiError::Network(format!("Sin conexión: {e}")))?;
    handle_response(resp).await
}

async fn patch_json<B: Serialize, T: DeserializeOwned>(
    path: &str,
    token: &str,
    body: &B,
) -> Result<T, ApiError> {
    let url = format!("{}{path}", api_base());
    let resp = Request::patch(&url)
        .header("Authorization", &format!("Bearer {token}"))
        .json(body)
        .map_err(|e| ApiError::Network(e.to_string()))?
        .send()
        .await
        .map_err(|e| ApiError::Network(format!("Sin conexión: {e}")))?;
    handle_response(resp).await
}

pub async fn login(username: &str, password: &str) -> Result<AuthResponseDto, ApiError> {
    post_json(
        "/auth/login/",
        None,
        &LoginRequestDto {
            username: username.to_owned(),
            password: password.to_owned(),
        },
    )
    .await
}

pub async fn register(
    username: &str,
    email: &str,
    password: &str,
) -> Result<AuthResponseDto, ApiError> {
    post_json(
        "/auth/register/",
        None,
        &RegisterRequestDto {
            username: username.to_owned(),
            email: email.to_owned(),
            password: password.to_owned(),
        },
    )
    .await
}

pub async fn update_me(token: &str, req: &UpdateMeRequestDto) -> Result<UserDto, ApiError> {
    post_json("/auth/me/", Some(token), req).await
}

pub async fn fetch_today_habits(token: &str) -> Result<Vec<HabitDto>, ApiError> {
    get_json("/habits/today/", Some(token)).await
}

pub async fn fetch_programs() -> Result<Vec<ProgramDto>, ApiError> {
    get_json("/programs/", None).await
}

pub async fn fetch_coaches() -> Result<Vec<CoachProfileDto>, ApiError> {
    get_json("/coaches/", None).await
}

pub async fn fetch_metrics(token: &str) -> Result<MetricsSummaryDto, ApiError> {
    get_json("/metrics/summary/", Some(token)).await
}

pub async fn create_habit(token: &str, req: &HabitWriteRequestDto) -> Result<HabitDto, ApiError> {
    post_json("/habits/", Some(token), req).await
}

pub async fn patch_habit(
    token: &str,
    id: i64,
    req: &HabitPatchRequestDto,
) -> Result<HabitDto, ApiError> {
    patch_json(&format!("/habits/{id}/"), token, req).await
}

pub async fn delete_habit(token: &str, id: i64) -> Result<(), ApiError> {
    let url = format!("{}/habits/{id}/", api_base());
    let resp = Request::delete(&url)
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| ApiError::Network(format!("Sin conexión: {e}")))?;
    if resp.status() == 401 {
        return Err(ApiError::Unauthorized);
    }
    if !resp.ok() {
        return Err(ApiError::Http("Error eliminando hábito".to_owned()));
    }
    Ok(())
}

pub async fn toggle_today(
    token: &str,
    id: i64,
    req: &ToggleTodayRequestDto,
) -> Result<ToggleTodayResponseDto, ApiError> {
    post_json(&format!("/habits/{id}/toggle_today/"), Some(token), req).await
}

pub async fn share_habit(
    token: &str,
    id: i64,
    req: &ShareHabitRequestDto,
) -> Result<ShareHabitResponseDto, ApiError> {
    post_json(&format!("/habits/{id}/share/"), Some(token), req).await
}

pub async fn share_plan(
    token: &str,
    req: &SharePlanRequestDto,
) -> Result<SharePlanResponseDto, ApiError> {
    post_json("/habits/share_plan/", Some(token), req).await
}

pub async fn enroll_program(
    token: &str,
    program_id: i64,
) -> Result<ProgramEnrollResponseDto, ApiError> {
    post_json(
        &format!("/programs/{program_id}/enroll/"),
        Some(token),
        &ProgramEnrollRequestDto::default(),
    )
    .await
}

pub async fn inject_program(
    token: &str,
    req: &ProgramInjectRequestDto,
) -> Result<ProgramDto, ApiError> {
    post_json("/programs/inject/", Some(token), req).await
}
