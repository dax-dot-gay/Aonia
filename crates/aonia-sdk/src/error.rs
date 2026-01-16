#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Musicbrainz(#[from] musicbrainz_rs::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
