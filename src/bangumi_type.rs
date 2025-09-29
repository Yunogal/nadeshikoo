///!https://bangumi.github.io/api/

///!API endpoint: https://api.bgm.tv
use serde::{Deserialize, Serialize};

// GET /calendar 每日放送
#[derive(Debug, Serialize, Deserialize)]
pub struct Calendar;

// POST /v0/search/subjects 条目搜索
#[derive(Debug, Serialize, Deserialize)]
pub struct Search {
    pub total: u16,
    pub limit: u16,
    pub offset: u16,
    pub data: Box<[Subject]>, //Box<[Character]> //Box<[Person]>
}

// GET /v0/subjects 浏览条目
#[derive(Debug, Serialize, Deserialize)]
pub struct Error {
    pub title: Box<str>,
    pub details: Details,
    pub request_id: Box<str>,
    pub description: Box<str>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Details {
    pub path: Box<str>,
    pub method: Box<str>,
}

// GET /v0/subjects/{subject_id} 获取条目
#[derive(Debug, Serialize, Deserialize)]
pub struct Subject {
    pub date: Box<str>,
    pub platform: Box<str>,
    pub images: Images,
    //pub image
    pub summary: Box<str>,
    pub name: Box<str>,
    pub name_cn: Box<str>,
    pub tags: Box<[Tag]>,
    pub infobox: Box<[InfoBox]>,
    pub rating: Rating,
    #[serde(default)]
    pub total_episodes: u16,
    pub collection: Collection,
    pub id: u32,
    pub eps: u16,
    pub meta_tags: Box<[Box<str>]>,
    pub volumes: u16,
    pub series: bool,
    pub locked: bool,
    pub nsfw: bool,
    #[serde(rename = "type")]
    pub _type: u8, // 1为书籍 2为动画 3为音乐 4为游戏 6为三次元 没有5
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Images {
    pub small: Box<str>,
    pub grid: Box<str>,
    pub large: Box<str>,
    pub medium: Box<str>,
    pub common: Box<str>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Tag {
    pub name: Box<str>,
    pub count: u32,
    pub total_cont: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InfoBox {
    pub key: Box<str>,
    pub value: Value,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Str(Box<str>),
    Kv(Box<[KV]>),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KV {
    pub k: Option<Box<str>>,
    pub v: Box<str>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Rating {
    pub rank: u16,
    pub total: u16,
    pub score: f32,
    pub count: Count,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Count {
    #[serde(rename = "1")]
    pub one: u16,
    #[serde(rename = "2")]
    pub two: u16,
    #[serde(rename = "3")]
    pub three: u16,
    #[serde(rename = "4")]
    pub four: u16,
    #[serde(rename = "5")]
    pub five: u16,
    #[serde(rename = "6")]
    pub six: u16,
    #[serde(rename = "7")]
    pub seven: u16,
    #[serde(rename = "8")]
    pub eight: u16,
    #[serde(rename = "9")]
    pub nine: u16,
    #[serde(rename = "10")]
    pub ten: u16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Collection {
    pub on_hold: u16,
    pub dropped: u16,
    pub wish: u16,
    pub collect: u16,
    pub doing: u16,
}

// GET /v0/subjects/{subject_id}/image Get Subject Image
#[derive(Debug, Serialize, Deserialize)]
pub struct SubjectImage;

// GET /v0/subjects/{subject_id}/persons Get Subject Persons
#[derive(Debug, Serialize, Deserialize)]
pub struct SubjectPerson {
    #[serde(rename = "type")]
    pub _type: u8,
    pub id: u32,
    pub name: Box<str>,
    pub career: Box<[Box<str>]>,
    pub images: Images_,
    pub relation: Box<str>,
    pub eps: Box<str>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Images_ {
    pub small: Box<str>,
    pub grid: Box<str>,
    pub large: Box<str>,
    pub medium: Box<str>,
}

// GET /v0/subjects/{subject_id}/characters Get Subject Characters
#[derive(Debug, Serialize, Deserialize)]
pub struct SubjectCharacter {
    pub id: u32,
    pub name: Box<str>,
    #[serde(rename = "type")]
    pub _type: u8,
    pub images: Images_,
    pub relation: Box<str>,
    pub actors: Box<[Actor]>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Actor {
    images: Images_,
    name: Box<str>,
    short_summary: Box<str>,
    career: Box<[Box<str>]>,
    id: u32,
    #[serde(rename = "type")]
    _type: u8,
    locked: bool,
}

// GET /v0/subjects/{subject_id}/subjects Get Subject Relations
#[derive(Debug, Serialize, Deserialize)]
pub struct SubjectRelations {
    pub id: u32,
    #[serde(rename = "type")]
    pub _type: u8,
    pub name: Box<str>,
    pub name_cn: Box<str>,
    pub images: Images_,
    pub relation: Box<str>,
}

// GET /v0/episodes Get Episodes
// GET /v0/episodes/{spisode_id}  Get Episode

// /v0/search/characters POST   ---------------------

// /v0/characters/{character_id}
#[derive(Debug, Serialize, Deserialize)]
pub struct Character {
    pub id: u32,
    pub name: Box<str>,
    pub images: Images_,
    pub summary: Box<str>,
    pub infobox: Box<[InfoBox]>,
    pub gender: Box<str>,
    pub locked: bool,
    #[serde(rename = "type")]
    pub _type: u8,
    pub blood_type: u8,
    pub birth_mon: u8,
    pub birth_day: u8,
    pub nsfw: bool,
    pub birth_year: Option<u16>,
    pub stat: Stat,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Stat {
    pub comments: u16,
    pub collects: u16,
}

// /v0/characters/{character_id}/image

// /v0/characters/{character_id}/subjects
#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterSubject {
    staff: Box<str>,
    name: Box<str>,
    name_cn: Box<str>,
    image: Box<str>,
    id: u32,
    #[serde(rename = "type")]
    _type: u8,
}

// /v0/characters/{character_id}/persons
#[derive(Debug, Serialize, Deserialize)]
pub struct CharacterPenson {
    id: u32,
    #[serde(rename = "type")]
    _type: u8,
    subject_type: u8,
    subject_id: u32,
    staff: Box<str>,
    subject_name: Box<str>,
    subject_name_cn: Box<str>,
    name: Box<str>,
    images: Images_,
}
// /v0/characters/{character_id}/collect POST
// /v0/characters/{character_id}/collect DELETE

// /v0/search/persons POST

// /v0/persons/{person_id}
#[derive(Debug, Serialize, Deserialize)]
pub struct Person {
    id: u32,
    name: Box<str>,
    #[serde(rename = "type")]
    _type: u8,
    career: Box<[Box<str>]>,
    images: Images_,
    summary: Box<str>,
    locked: bool,
    last_modified: Box<str>,
    infobox: Box<[InfoBox]>,
    gender: Box<str>,
    blood_type: u8,
    birth_year: u16,
    birth_mon: u8,
    birth_day: u8,
    stat: Stat,
    img: Box<str>,
}

// /v0/persons/{person_id}/image
#[derive(Debug, Serialize, Deserialize)]
pub struct PersonImage;

// /v0/persons/{person_id}/subjects
#[derive(Debug, Serialize, Deserialize)]
pub struct PersonSubject {
    id: u32,
    #[serde(rename = "type")]
    _type: u8,
    staff: Box<str>,
    name: Box<str>,
    name_cn: Box<str>,
    image: Box<str>,
}

// /v0/persons/{person_id}/characters
#[derive(Debug, Serialize, Deserialize)]
pub struct PersonCharacter {
    id: u32,
    name: Box<str>,
    #[serde(rename = "type")]
    _type: u8,
    images: Images_,
    subject_id: u32,
    subject_type: u8,
    subject_name: Box<str>,
    subject_name_cn: Box<str>,
    staff: Box<str>,
}

// /v0/persons/{person_id}/collect POST
// /v0/persons/{person_id}/collect DELETE

// /v0/users/{username}
// /v0/users/{username}/avater
// /v0/me
