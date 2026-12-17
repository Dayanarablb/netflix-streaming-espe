pub mod movie_repository;
pub mod postgres_movie_repository;
pub mod postgres_season_repository;
pub mod postgres_tv_show_repository;
pub mod postgres_view_summary_repository;
pub mod season_repository;
pub mod tv_show_repository;
pub mod view_summary_repository;

pub use postgres_movie_repository::PostgresMovieRepository;
pub use postgres_season_repository::PostgresSeasonRepository;
pub use postgres_tv_show_repository::PostgresTvShowRepository;
pub use postgres_view_summary_repository::PostgresViewSummaryRepository;
