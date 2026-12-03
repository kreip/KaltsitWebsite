//! An admin uploads a new textmap on the Admin tab: the file (~250 MB) comes in
//! parts of at most [`MAX_PART`] (every request ends well inside the site's
//! 30-second limit), written to `upload-<id>.part` in the textmap folder; the
//! last call puts it in place of the current one (kept as the previous) and
//! starts the import.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;
use ts_rs::TS;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::app::error::ApiError;
use crate::app::extractors::auth::MaybeAuthUser;
use crate::app::state::AppState;
use crate::translators::admin::require_admin;
use crate::translators::dto::ImportStatus;

/// The largest part of an upload, in bytes.
pub const MAX_PART: usize = 8 * 1024 * 1024;
/// The largest textmap accepted.
const MAX_FILE: u64 = 1024 * 1024 * 1024;

/// An upload under way.
struct Upload {
    path: PathBuf,
    name: String,
    size: u64,
    received: u64,
    by: Uuid,
}

static UPLOADS: Mutex<Option<HashMap<String, Upload>>> = Mutex::new(None);

fn with_uploads<R>(f: impl FnOnce(&mut HashMap<String, Upload>) -> R) -> R {
    let mut guard = UPLOADS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(guard.get_or_insert_with(HashMap::new))
}

/// The textmap the import reads now, and whether uploads can be taken.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TextmapInfo {
    /// The server has a folder for the textmap (`TRANSLATORS_TEXTMAP_DIR`).
    pub configured: bool,
    /// The file is in place.
    pub present: bool,
    /// The last upload: its file name, size, who and when.
    pub name: Option<String>,
    #[ts(type = "number | null")]
    pub size: Option<i64>,
    pub uploaded_by: Option<String>,
    #[ts(type = "number | null")]
    pub uploaded_at: Option<i64>,
    /// The largest part of an upload, in bytes.
    #[ts(type = "number")]
    pub max_part: usize,
}

/// The textmap's state (an admin).
#[utoipa::path(
    get,
    path = "/translators/admin/textmap",
    tag = "translators",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "The textmap in place and the last upload.", body = TextmapInfo),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn textmap_info(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
) -> Result<Json<TextmapInfo>, ApiError> {
    require_admin(&state, &auth).await?;
    #[allow(clippy::type_complexity)]
    let last: Option<(String, i64, Option<String>, chrono::DateTime<chrono::Utc>)> = sqlx::query_as(
        "SELECT f.name, f.size, COALESCE(NULLIF(u.nickname, ''), u.uid), f.uploaded_at
         FROM translators.textmap_files f LEFT JOIN users u ON u.id = f.uploaded_by
         ORDER BY f.id DESC LIMIT 1",
    )
    .fetch_optional(&state.db)
    .await?;
    Ok(Json(TextmapInfo {
        configured: super::dir().is_some(),
        present: super::current().is_some(),
        name: last.as_ref().map(|l| l.0.clone()),
        size: last.as_ref().map(|l| l.1),
        uploaded_by: last.as_ref().and_then(|l| l.2.clone()),
        uploaded_at: last.map(|l| l.3.timestamp()),
        max_part: MAX_PART,
    }))
}

/// A new upload: the file's name and size.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UploadStart {
    pub name: String,
    pub size: u64,
}

/// An upload's id and how many bytes the server has of it.
#[derive(Debug, Serialize, TS, ToSchema)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UploadState {
    pub id: String,
    #[ts(type = "number")]
    pub received: u64,
}

/// Start an upload of a textmap (an admin): an empty file on the server.
#[utoipa::path(
    post,
    path = "/translators/admin/textmap/uploads",
    tag = "translators",
    security(("bearer_auth" = [])),
    request_body = UploadStart,
    responses(
        (status = 200, description = "The upload's id.", body = UploadState),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn start_upload(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Json(input): Json<UploadStart>,
) -> Result<Json<UploadState>, ApiError> {
    let me = require_admin(&state, &auth).await?;
    let dir = super::dir().ok_or_else(|| {
        ApiError::BadRequest("the server has no textmap folder (TRANSLATORS_TEXTMAP_DIR)".into())
    })?;
    if input.size == 0 || input.size > MAX_FILE {
        return Err(ApiError::BadRequest("size: 1 byte to 1 GiB".into()));
    }
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| ApiError::Internal(e.into()))?;
    // A part file nobody finished: an earlier upload's, gone with the process that took it.
    let live: Vec<PathBuf> = with_uploads(|u| u.values().map(|x| x.path.clone()).collect());
    if let Ok(mut rd) = tokio::fs::read_dir(&dir).await {
        while let Ok(Some(f)) = rd.next_entry().await {
            let p = f.path();
            let stale = p
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("upload-") && n.ends_with(".part"));
            if stale && !live.contains(&p) {
                let _ = tokio::fs::remove_file(&p).await;
            }
        }
    }
    let id = Uuid::new_v4().simple().to_string();
    let path = dir.join(format!("upload-{id}.part"));
    tokio::fs::File::create(&path)
        .await
        .map_err(|e| ApiError::Internal(e.into()))?;
    let name: String = input.name.chars().take(200).collect();
    with_uploads(|u| {
        u.insert(
            id.clone(),
            Upload {
                path,
                name,
                size: input.size,
                received: 0,
                by: me.id,
            },
        );
    });
    Ok(Json(UploadState { id, received: 0 }))
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PartQuery {
    /// Where the part starts in the file.
    pub offset: u64,
}

/// One part of an upload (an admin): the bytes from `offset`. A part sent
/// again after a lost answer is taken as already written.
#[utoipa::path(
    put,
    path = "/translators/admin/textmap/uploads/{id}",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "The upload's id."), PartQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses(
        (status = 200, description = "How many bytes the server has.", body = UploadState),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 409, response = crate::app::openapi::responses::Conflict),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn upload_part(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<String>,
    Query(query): Query<PartQuery>,
    body: Bytes,
) -> Result<Json<UploadState>, ApiError> {
    let me = require_admin(&state, &auth).await?;
    let (path, received, size) = with_uploads(|u| {
        u.get(&id)
            .filter(|x| x.by == me.id)
            .map(|x| (x.path.clone(), x.received, x.size))
    })
    .ok_or(ApiError::NotFound)?;
    let len = body.len() as u64;
    if query.offset + len == received && query.offset < received {
        return Ok(Json(UploadState { id, received }));
    }
    if query.offset != received {
        return Err(ApiError::Conflict(format!(
            "the server has {received} bytes of the file"
        )));
    }
    if received + len > size {
        return Err(ApiError::BadRequest("more bytes than the file's size".into()));
    }
    let mut file = tokio::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .await
        .map_err(|e| ApiError::Internal(e.into()))?;
    file.write_all(&body)
        .await
        .map_err(|e| ApiError::Internal(e.into()))?;
    file.flush().await.map_err(|e| ApiError::Internal(e.into()))?;
    let received = with_uploads(|u| {
        u.get_mut(&id).map(|x| {
            x.received += len;
            x.received
        })
    })
    .ok_or(ApiError::NotFound)?;
    Ok(Json(UploadState { id, received }))
}

/// Finish an upload (an admin): the whole file came — it takes the current
/// one's place (that one kept as the previous) and the import starts.
#[utoipa::path(
    post,
    path = "/translators/admin/textmap/uploads/{id}/finish",
    tag = "translators",
    security(("bearer_auth" = [])),
    params(("id" = String, Path, description = "The upload's id.")),
    responses(
        (status = 200, description = "The import's state right after: running.", body = ImportStatus),
        (status = 400, response = crate::app::openapi::responses::BadRequest),
        (status = 401, response = crate::app::openapi::responses::Unauthorized),
        (status = 403, response = crate::app::openapi::responses::Forbidden),
        (status = 404, response = crate::app::openapi::responses::NotFound),
        (status = 409, response = crate::app::openapi::responses::Conflict),
        (status = 500, response = crate::app::openapi::responses::InternalError)
    )
)]
pub async fn finish_upload(
    State(state): State<AppState>,
    auth: MaybeAuthUser,
    Path(id): Path<String>,
) -> Result<Json<ImportStatus>, ApiError> {
    let me = require_admin(&state, &auth).await?;
    let upload = with_uploads(|u| {
        if u.get(&id).is_some_and(|x| x.by == me.id) {
            u.remove(&id)
        } else {
            None
        }
    })
    .ok_or(ApiError::NotFound)?;
    if upload.received != upload.size {
        let _ = tokio::fs::remove_file(&upload.path).await;
        return Err(ApiError::BadRequest(format!(
            "the file came short: {} of {} bytes",
            upload.received, upload.size
        )));
    }
    if !looks_like_list(&upload.path).await {
        let _ = tokio::fs::remove_file(&upload.path).await;
        return Err(ApiError::BadRequest(
            "not a textmap: the file is not a JSON list".into(),
        ));
    }
    if super::super::routes::import_running() {
        let _ = tokio::fs::remove_file(&upload.path).await;
        return Err(ApiError::Conflict("an import is running".into()));
    }
    let dir = super::dir().ok_or(ApiError::NotFound)?;
    let current = dir.join(super::CURRENT);
    if current.is_file() {
        tokio::fs::rename(&current, dir.join(super::PREVIOUS))
            .await
            .map_err(|e| ApiError::Internal(e.into()))?;
    }
    tokio::fs::rename(&upload.path, &current)
        .await
        .map_err(|e| ApiError::Internal(e.into()))?;
    sqlx::query(
        "INSERT INTO translators.textmap_files (name, size, uploaded_by) VALUES ($1, $2, $3)",
    )
    .bind(&upload.name)
    .bind(i64::try_from(upload.size).unwrap_or(i64::MAX))
    .bind(upload.by)
    .execute(&state.db)
    .await?;
    super::super::routes::start_import(&state)?;
    super::super::routes::import_status_body(&state)
        .await
        .map(Json)
}

/// The first byte that is not a blank is `[`: a JSON list (the import reads the rest).
async fn looks_like_list(path: &std::path::Path) -> bool {
    use tokio::io::AsyncReadExt;
    let Ok(mut f) = tokio::fs::File::open(path).await else {
        return false;
    };
    let mut buf = [0u8; 64];
    let Ok(n) = f.read(&mut buf).await else {
        return false;
    };
    // A BOM, then blanks.
    let start = if buf[..n].starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    buf[start..n]
        .iter()
        .find(|b| !b.is_ascii_whitespace())
        .is_some_and(|b| *b == b'[')
}
