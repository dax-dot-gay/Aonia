mod entity;
pub use entity::{BrowseResult, Entity, EntityKind, SearchResult, DynamicEntity, ExecutableQuery};
use std::{ops::Deref, sync::OnceLock};
use musicbrainz_rs::MusicBrainzClient;

#[derive(Clone, Debug)]
pub struct Musicbrainz(OnceLock<MusicBrainzClient>);

impl Musicbrainz {
    pub fn new(user_agent: impl Into<String>) -> Self {
        let mut client = MusicBrainzClient::default();
        client.set_user_agent(user_agent.into().as_str()).expect("Expected valid user agent!");
        let lock = OnceLock::new();
        lock.set(client).unwrap();
        Self(lock)
    }

    pub fn inner(&self) -> MusicBrainzClient {
        self.0.get().unwrap().clone()
    }
}

impl Deref for Musicbrainz {
    type Target = MusicBrainzClient;
    fn deref(&self) -> &Self::Target {
        self.0.get().unwrap()
    }
}
