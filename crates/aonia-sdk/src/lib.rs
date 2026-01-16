pub mod musicbrainz;
mod error;

use std::sync::LazyLock;

pub use error::*;
pub use musicbrainz::*;

pub const MUSICBRAINZ_GLOBAL_CLIENT: LazyLock<Musicbrainz> = LazyLock::new(|| {
    Musicbrainz::new(format!("Aonia Music Manager/{} (https://github.com/dax-dot-gay/Aonia)", clap::crate_version!()))
});