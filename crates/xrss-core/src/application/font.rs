use std::sync::Arc;

use crate::domain::error::DomainResult;
use crate::domain::font::CustomFont;
use crate::domain::repositories::FontRepository;

#[derive(Clone)]
pub struct FontService {
    repo: Arc<dyn FontRepository>,
}

impl FontService {
    pub fn with_repository(repo: Arc<dyn FontRepository>) -> Self {
        Self { repo }
    }

    pub fn new(repo: impl FontRepository + 'static) -> Self {
        Self::with_repository(Arc::new(repo))
    }

    pub async fn list(&self) -> DomainResult<Vec<CustomFont>> {
        self.repo.list_fonts().await
    }

    pub async fn add(
        &self,
        file_name: &str,
        custom_name: Option<&str>,
        bytes: &[u8],
    ) -> DomainResult<CustomFont> {
        CustomFont::validate_payload(bytes)?;
        self.repo.add_font(file_name, custom_name, bytes).await
    }

    pub async fn read_file(&self, id: &str) -> DomainResult<(CustomFont, Vec<u8>)> {
        self.repo.read_font_file(id).await
    }

    pub async fn delete(&self, id: &str) -> DomainResult<()> {
        self.repo.delete_font(id).await
    }
}
