use std::sync::Arc;

use crate::errors::{AppError, AppResult};
use crate::models::audit::{Principal, Role};
use crate::models::movie::{CreateMovieInput, Movie, UpdateMovieInput};
use crate::models::pagination::{Paginated, Pagination};
use crate::repositories::movie_repository::MovieRepository;
use crate::services::catalog_proxy::CatalogProxy;

// SRP: este servicio contiene reglas de negocio; el repositorio ejecuta SQL y el handler solo HTTP.
pub struct MovieService {
    // DIP: la dependencia es una abstracción inyectada como Arc<dyn ...>.
    repository: Arc<dyn MovieRepository>,
    proxy: Arc<CatalogProxy>,
}

impl MovieService {
    pub fn new(repository: Arc<dyn MovieRepository>, proxy: Arc<CatalogProxy>) -> Self {
        Self { repository, proxy }
    }

    pub async fn list(
        &self,
        title: Option<&str>,
        pagination: &Pagination,
    ) -> AppResult<Paginated<Movie>> {
        let context = self
            .proxy
            .intercept("movie.list", Role::Reader, &Principal::system())
            .await?;

        let pattern = title.map(|value| format!("%{}%", value.trim()));
        let (page, per_page) = pagination.normalized();

        let result: AppResult<Paginated<Movie>> = async {
            let items = self
                .repository
                .list(pattern.as_deref(), per_page, pagination.offset(per_page))
                .await?;
            let total = self.repository.count(pattern.as_deref()).await?;

            Ok(Paginated {
                items,
                page,
                per_page,
                total,
            })
        }
        .await;

        self.proxy.finish(&context, &result, 200, "movies listed").await;
        result
    }

    pub async fn get(&self, id: i64) -> AppResult<Movie> {
        let context = self
            .proxy
            .intercept("movie.get", Role::Reader, &Principal::system())
            .await?;

        let result: AppResult<Movie> = async {
            self.repository
                .find_by_id(id)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("Movie {} was not found", id)))
        }
        .await;

        self.proxy.finish(&context, &result, 200, "movie retrieved").await;
        result
    }

    pub async fn create(&self, input: CreateMovieInput) -> AppResult<Movie> {
        let context = self
            .proxy
            .intercept("movie.create", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<Movie> = async {
            input.validate()?;
            self.repository.create(&input).await
        }
        .await;

        self.proxy.finish(&context, &result, 201, "movie created").await;
        result
    }

    pub async fn update(&self, id: i64, input: UpdateMovieInput) -> AppResult<Movie> {
        let context = self
            .proxy
            .intercept("movie.update", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<Movie> = async {
            input.validate()?;
            self.repository
                .update(id, &input)
                .await?
                .ok_or_else(|| AppError::NotFound(format!("Movie {} was not found", id)))
        }
        .await;

        self.proxy.finish(&context, &result, 200, "movie updated").await;
        result
    }

    pub async fn delete(&self, id: i64) -> AppResult<()> {
        let context = self
            .proxy
            .intercept("movie.delete", Role::Admin, &Principal::system())
            .await?;

        let result: AppResult<()> = async {
            match self.repository.delete(id).await? {
                true => Ok(()),
                false => Err(AppError::NotFound(format!("Movie {} was not found", id))),
            }
        }
        .await;

        self.proxy.finish(&context, &result, 200, "movie deleted").await;
        result
    }
}
