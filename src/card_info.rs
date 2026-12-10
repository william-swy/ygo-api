// https://ygoprodeck.com/api-guide/
// See "Get Card Information" section
// note num=<val>&offset=<val> parameters 
// can be specified in the request for pagination

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Clone)]
pub struct Request {
    name: Option<String>,
    fname: Option<String>,
    id: Option<u32>,
    konami_id: Option<u32>,
    #[serde(
        serialize_with = "bool_to_yes_no",
        skip_serializing_if = "std::ops::Not::not"
    )]
    misc: bool,
}

#[derive(Debug, Default)]
pub struct RequestBuilder {
    name: Option<String>,
    fname: Option<String>,
    id: Option<u32>,
    konami_id: Option<u32>,
    misc: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Response {
    pub data: Vec<Card>,
}

// Adding missing fields later
//  - card prices
//  - banlist info
// Also think of better way to define this as a strict type
// without the option
#[derive(Debug, Deserialize, Clone)]
pub struct Card {
    // All Cards
    pub id: i32,
    pub name: String,
    #[serde(rename = "type")]
    pub card_type: Type,
    #[serde(rename = "frameType")]
    pub frame_type: String,
    pub desc: String,
    pub ygoprodeck_url: String,

    // Monster Cards only
    pub atk: Option<i32>, // can be -1 for ? atk/def
    pub def: Option<i32>,
    pub level: Option<i32>,
    pub attribute: Option<Attribute>,

    // Monster or Spell or Trap
    pub race: Option<Race>,

    // Pendulum only
    pub scale: Option<i32>,

    // // Link Only
    pub linkval: Option<i32>,
    pub linkmarkers: Option<Vec<String>>,

    pub card_images: Vec<CardImage>,

    #[serde(default, deserialize_with = "deserialize_first_element_option")]
    pub misc_info: Option<MiscInfo>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CardImage {
    pub id: i32,
    #[serde(rename = "image_url")]
    pub url: String,
    #[serde(rename = "image_url_small")]
    pub url_small: String,
    #[serde(rename = "image_url_cropped")]
    pub url_cropped: String,
}

// Missing
//  - beta_name
//  - views
//  - viewsweek
//  - upvotes
//  - downvotes
//  - formats
//  - tcg date
//  - ocg date
//  - md_rarity
//  - genesys_points
//  - genesys_ocg_points
#[derive(Debug, Deserialize, Clone)]
pub struct MiscInfo {
    pub treated_as: Option<String>,
    pub konami_id: Option<u32>,
    #[serde(deserialize_with = "bool_from_int")]
    pub has_effect: bool, // actual response has 1 as yes, 0 as no
}

#[derive(Debug, Clone)]
pub enum ImageType {
    Default,
    Small,
    Cropped,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub enum Type {
    #[serde(rename = "Effect Monster")]
    EffectMonster,
    #[serde(rename = "Flip Effect Monster")]
    FlipEffectMonster,
    #[serde(rename = "Flip Tuner Effect Monster")]
    FlipTunerEffectMonster,
    #[serde(rename = "Gemini Monster")]
    GeminiMonster,
    #[serde(rename = "Normal Monster")]
    NormalMonster,
    #[serde(rename = "Normal Tuner Monster")]
    NormalTunerMonster,
    #[serde(rename = "Pendulum Effect Monster")]
    PendulumEffectMonster,
    #[serde(rename = "Pendulum Effect Ritual Monster")]
    PendulumEffectRitualMonster,
    #[serde(rename = "Pendulum Flip Effect Monster")]
    PendulumFlipEffectMonster,
    #[serde(rename = "Pendulum Normal Monster")]
    PendulumNormalMonster,
    #[serde(rename = "Pendulum Tuner Effect Monster")]
    PendulumTunerEffectMonster,
    #[serde(rename = "Ritual Effect Monster")]
    RitualEffectMonster,
    #[serde(rename = "Ritual Monster")]
    RitualMonster,
    #[serde(rename = "Spell Card")]
    SpellCard,
    #[serde(rename = "Spirit Monster")]
    SpiritMonster,
    #[serde(rename = "Toon Monster")]
    ToonMonster,
    #[serde(rename = "Trap Card")]
    TrapCard,
    #[serde(rename = "Tuner Monster")]
    TunerMonster,
    #[serde(rename = "Union Effect Monster")]
    UnionEffectMonster,
    #[serde(rename = "Fusion Monster")]
    FusionMonster,
    #[serde(rename = "Link Monster")]
    LinkMonster,
    #[serde(rename = "Pendulum Effect Fusion Monster")]
    PendulumEffectFusionMonster,
    #[serde(rename = "Synchro Monster")]
    SynchroMonster,
    #[serde(rename = "Synchro Pendulum Effect Monster")]
    SynchroPendulumEffectMonster,
    #[serde(rename = "Synchro Tuner Monster")]
    SynchroTunerMonster,
    #[serde(rename = "XYZ Monster")]
    XYZMonster,
    #[serde(rename = "XYZ Pendulum Effect Monster")]
    XYZPendulumEffectMonster,
    #[serde(rename = "Skill Card")]
    SkillCard,
    #[serde(rename = "Token")]
    Token,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub enum Race {
    // Monster Only
    Aqua,
    Beast,
    #[serde(rename = "Beast-Warrior")]
    BeastWarrior,
    #[serde(rename = "Creator-God")]
    CreatorGod,
    Cyberse,
    Dinosaur,
    #[serde(rename = "Divine-Beast")]
    DivineBeast,
    Dragon,
    Fairy,
    Fiend,
    Fish,
    Insect,
    Machine,
    Plant,
    Psychic,
    Pyro,
    Reptile,
    Rock,
    #[serde(rename = "Sea Serpent")]
    SeaSerpent,
    Spellcaster,
    Thunder,
    Warrior,
    #[serde(rename = "Winged Beast")]
    WingedBeast,
    Wyrm,
    Zombie,
    // Spells only
    Field,
    Equip,
    #[serde(rename = "Quick-Play")]
    QuickPlay,
    Ritual,
    // Traps only
    Counter,
    // Spell and traps
    Normal,
    Continuous,
}

#[derive(Debug, Deserialize, Clone, PartialEq)]
pub enum Attribute {
    DARK,
    EARTH,
    FIRE, 
    LIGHT, 
    WATER,
    WIND,
    DIVINE,
}

impl crate::Client {
    pub async fn get(&self, request: Request) -> Result<Response, crate::Error> {
        self.http
            .get(self.get_card_info_url.clone())
            .query(&request)
            .send()
            .await?
            .error_for_status()?
            .json::<Response>()
            .await
            .map_err(crate::Error::from)
    }

    pub async fn get_image(
        &self,
        card_image: &CardImage,
        img_type: ImageType,
    ) -> Result<bytes::Bytes, crate::Error> {
        self.http
            .get(match img_type {
                ImageType::Default => &card_image.url,
                ImageType::Small => &card_image.url_small,
                ImageType::Cropped => &card_image.url_cropped,
            })
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await
            .map_err(crate::Error::from)
    }
}

impl RequestBuilder {
    pub fn build(self) -> Request {
        Request {
            name: self.name,
            fname: self.fname,
            id: self.id,
            konami_id: self.konami_id,
            misc: self.misc,
        }
    }

    pub fn name<V>(mut self, value: V) -> Self
    where
        V: Into<String>,
    {
        self.name = Some(value.into());
        self
    }

    pub fn fname<V>(mut self, value: V) -> Self
    where
        V: Into<String>,
    {
        self.fname = Some(value.into());
        self
    }

    pub fn id(mut self, value: u32) -> Self {
        self.id = Some(value);
        self
    }

    pub fn konami_id(mut self, value: u32) -> Self {
        self.konami_id = Some(value);
        self
    }

    pub fn misc(mut self, value: bool) -> Self {
        self.misc = value;
        self
    }
}

impl Request {
    pub fn builder() -> RequestBuilder {
        RequestBuilder::default()
    }
}

fn bool_from_int<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match u8::deserialize(deserializer)? {
        0 => Ok(false),
        1 => Ok(true),
        value => Err(serde::de::Error::custom(format!(
            "expected 0 or 1, got {value}"
        ))),
    }
}

fn deserialize_first_element_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    let opt: Option<[T; 1]> = Option::deserialize(deserializer)?;
    Ok(opt.map(|[item]| item))
}

fn bool_to_yes_no<S>(val: &bool, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(if *val { "yes" } else { "no" })
}
