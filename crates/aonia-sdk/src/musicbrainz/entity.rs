use chrono::NaiveDateTime;
use musicbrainz_rs::entity::{self, *};
use serde::{Deserialize, Serialize};
use serde_json::{Value, from_value, to_value};
use specta::Type;
use std::{fmt::Debug, marker::PhantomData, ops::Deref, sync::OnceLock};

#[derive(Serialize, Deserialize, Clone, Debug, Type)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Alias,
    Annotation,
    Area,
    Artist,
    ArtistCredit,
    CDStub,
    Coverart,
    DateString,
    Discid,
    Event,
    Genre,
    Instrument,
    Label,
    LifeSpan,
    Place,
    Rating,
    Recording,
    Relation,
    Release,
    ReleaseGroup,
    Series,
    Tag,
    Url,
    Work,
}

#[derive(Serialize, Deserialize, Clone, Debug, Type)]
pub struct Entity<E> {
    pub(self) kind: EntityKind,
    pub(self) data: Value,
    phantom: PhantomData<E>,

    #[serde(skip)]
    #[specta(skip)]
    pub(self) contained: OnceLock<E>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Type)]
pub struct SearchResult<E> {
    pub created: NaiveDateTime,
    pub count: i32,
    pub offset: i32,

    #[serde(default)]
    pub entities: Vec<Entity<E>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Type)]
pub struct BrowseResult<E> {
    pub count: i32,
    pub offset: i32,

    #[serde(default)]
    pub entities: Vec<Entity<E>>,
}

pub trait DynamicEntity {
    fn kind() -> EntityKind;
    fn self_kind(&self) -> EntityKind {
        Self::kind()
    }
}

#[async_trait::async_trait]
pub trait ExecutableQuery {
    type Result;

    async fn run(self) -> crate::Result<Self::Result>;
}

macro_rules! entities {
    {$entity:path = $kind:ident} => {
        impl Entity<$entity> {
            pub fn new(entity: $entity) -> Self {
                Self::from(entity)
            }

            pub fn kind(&self) -> EntityKind {
                self.kind.clone()
            }

            pub fn data(&self) -> Value {
                self.data.clone()
            }

            pub fn inner(&self) -> &$entity {
                self.contained.get_or_init(|| from_value::<$entity>(self.data.clone()).unwrap())
            }
        }

        impl Deref for Entity<$entity> {
            type Target = $entity;
            fn deref(&self) -> &Self::Target {
                self.contained
                    .get_or_init(|| from_value::<$entity>(self.data.clone()).unwrap())
            }
        }

        impl From<$entity> for Entity<$entity> {
            fn from(value: $entity) -> Self {
                let cell = OnceLock::new();
                cell.set(value.clone()).unwrap();
                Self {
                    kind: EntityKind::$kind,
                    data: to_value(value.clone()).unwrap(),
                    phantom: PhantomData,
                    contained: cell,
                }
            }
        }

        impl From<Entity<$entity>> for $entity {
            fn from(value: Entity<$entity>) -> Self {
                value
                    .clone()
                    .contained
                    .take()
                    .unwrap_or(from_value::<$entity>(value.data.clone()).unwrap())
            }
        }

        impl DynamicEntity for $entity {
            fn kind() -> EntityKind {
                EntityKind::$kind
            }
        }
    };
    {$entity:path = $kind:ident, $($entities:path = $kinds:ident),+} => {
        entities!{$entity = $kind}
        entities!{$($entities = $kinds),+}
    }
}

macro_rules! searchable {
    {$entity:path} => {
        impl From<search::SearchResult<$entity>> for SearchResult<$entity> {
            fn from(value: search::SearchResult<$entity>) -> Self {
                let search::SearchResult::<$entity> {created, count, offset, entities} = value;
                Self {
                    created,
                    count,
                    offset,
                    entities: entities.into_iter().map(|e| e.into()).collect()
                }
            }
        }

        #[async_trait::async_trait]
        impl ExecutableQuery for musicbrainz_rs::SearchQuery<$entity> {
            type Result = SearchResult<$entity>;
            async fn run(mut self) -> crate::Result<Self::Result> {
                Ok(self.execute_with_client(&crate::MUSICBRAINZ_GLOBAL_CLIENT.inner()).await?.into())
            }
        }
    };
    {$entity:path, $($entities:path),+} => {
        searchable!{$entity}
        searchable!{$($entities),+}
    };
}

macro_rules! browsable {
    {$entity:path} => {
        impl From<entity::BrowseResult<$entity>> for BrowseResult<$entity> {
            fn from(value: entity::BrowseResult<$entity>) -> Self {
                let entity::BrowseResult::<$entity> {count, offset, entities} = value;
                Self {
                    count,
                    offset,
                    entities: entities.into_iter().map(|e| e.into()).collect()
                }
            }
        }

        #[async_trait::async_trait]
        impl ExecutableQuery for musicbrainz_rs::BrowseQuery<$entity> {
            type Result = BrowseResult<$entity>;
            async fn run(mut self) -> crate::Result<Self::Result> {
                Ok(self.execute_with_client(&crate::MUSICBRAINZ_GLOBAL_CLIENT.inner()).await?.into())
            }
        }
    };
    {$entity:path, $($entities:path),+} => {
        browsable!{$entity}
        browsable!{$($entities),+}
    };
}

macro_rules! fetchable {
    {$entity:path} => {
        #[async_trait::async_trait]
        impl ExecutableQuery for musicbrainz_rs::FetchQuery<$entity> {
            type Result = Entity<$entity>;
            async fn run(mut self) -> crate::Result<Self::Result> {
                Ok(self.execute_with_client(&crate::MUSICBRAINZ_GLOBAL_CLIENT.inner()).await?.into())
            }
        }
    };
    {$entity:path, $($entities:path),+} => {
        fetchable!{$entity}
        fetchable!{$($entities),+}
    };
}

entities! {
    alias::Alias = Alias,
    annotation::Annotation = Annotation,
    area::Area = Area,
    artist::Artist = Artist,
    artist_credit::ArtistCredit = ArtistCredit,
    cdstub::CDStub = CDStub,
    coverart::Coverart = Coverart,
    date_string::DateString = DateString,
    discid::Discid = Discid,
    event::Event = Event,
    genre::Genre = Genre,
    instrument::Instrument = Instrument,
    label::Label = Label,
    lifespan::LifeSpan = LifeSpan,
    place::Place = Place,
    rating::Rating = Rating,
    recording::Recording = Recording,
    relations::Relation = Relation,
    release::Release = Release,
    release_group::ReleaseGroup = ReleaseGroup,
    series::Series = Series,
    tag::Tag = Tag,
    url::Url = Url,
    work::Work = Work
}

browsable!{
    area::Area,
    artist::Artist,
    event::Event,
    instrument::Instrument,
    label::Label,
    place::Place,
    recording::Recording,
    release::Release,
    release_group::ReleaseGroup,
    series::Series,
    work::Work
}

searchable!{
    annotation::Annotation,
    area::Area,
    artist::Artist,
    cdstub::CDStub,
    event::Event,
    instrument::Instrument,
    label::Label,
    recording::Recording,
    release::Release,
    release_group::ReleaseGroup,
    series::Series,
    work::Work
}

fetchable! {
    area::Area,
    artist::Artist,
    discid::Discid,
    event::Event,
    instrument::Instrument,
    label::Label,
    place::Place,
    recording::Recording,
    release::Release,
    release_group::ReleaseGroup,
    series::Series,
    url::Url,
    work::Work
}
