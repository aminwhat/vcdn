pub type Uuid = uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: String,
}
